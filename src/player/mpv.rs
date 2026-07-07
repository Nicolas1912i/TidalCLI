use crate::{config, error::CliError};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

#[cfg(unix)]
type RawStream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type RawStream = std::fs::File;

pub struct MpvClient {
    reader: BufReader<RawStream>,
    writer: RawStream,
    next_request_id: u64,
}

fn open_stream() -> Result<RawStream> {
    let path = config::mpv_socket_path()?;
    #[cfg(unix)]
    {
        Ok(RawStream::connect(path)?)
    }
    #[cfg(windows)]
    {
        Ok(std::fs::OpenOptions::new().read(true).write(true).open(path)?)
    }
}

impl MpvClient {
    fn from_stream(stream: RawStream) -> Result<Self> {
        let writer = stream.try_clone()?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
            next_request_id: 1,
        })
    }

    /// Connect to a running player, or fail with `PlayerNotRunning`.
    pub fn connect() -> Result<Self> {
        match open_stream() {
            Ok(stream) => Self::from_stream(stream),
            Err(_) => {
                cleanup_runtime_files();
                bail!(CliError::PlayerNotRunning)
            }
        }
    }

    /// Connect to a running player, or spawn mpv and wait for its socket.
    pub fn connect_or_spawn(mpv_path: &str) -> Result<Self> {
        if let Ok(stream) = open_stream() {
            return Self::from_stream(stream);
        }
        cleanup_runtime_files();
        spawn_mpv(mpv_path)?;

        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match open_stream() {
                Ok(stream) => return Self::from_stream(stream),
                Err(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => {
                    return Err(e).context("mpv started but its IPC socket never became ready");
                }
            }
        }
    }

    pub fn command(&mut self, args: Vec<Value>) -> Result<Value> {
        let request_id = self.next_request_id;
        self.next_request_id += 1;

        let msg = json!({ "command": args, "request_id": request_id });
        self.writer
            .write_all(format!("{msg}\n").as_bytes())
            .map_err(|_| CliError::PlayerNotRunning)?;

        // Responses are interleaved with events; skip until our request_id.
        let mut line = String::new();
        loop {
            line.clear();
            let n = self.reader.read_line(&mut line).map_err(|_| CliError::PlayerNotRunning)?;
            if n == 0 {
                bail!(CliError::PlayerNotRunning);
            }
            let Ok(reply) = serde_json::from_str::<Value>(&line) else { continue };
            if reply.get("request_id").and_then(Value::as_u64) != Some(request_id) {
                continue;
            }
            let error = reply.get("error").and_then(Value::as_str).unwrap_or("unknown");
            if error != "success" {
                bail!("mpv rejected the command {args:?}: {error}",
                    args = msg.get("command").unwrap());
            }
            return Ok(reply.get("data").cloned().unwrap_or(Value::Null));
        }
    }

    pub fn get_property(&mut self, name: &str) -> Result<Value> {
        self.command(vec![json!("get_property"), json!(name)])
    }

    pub fn set_property(&mut self, name: &str, value: Value) -> Result<()> {
        self.command(vec![json!("set_property"), json!(name), value])?;
        Ok(())
    }

    pub fn loadfile(&mut self, url: &str, mode: &str) -> Result<()> {
        self.command(vec![json!("loadfile"), json!(url), json!(mode)])?;
        Ok(())
    }

    pub fn quit(&mut self) {
        let _ = self.command(vec![json!("quit")]);
        cleanup_runtime_files();
    }
}

fn spawn_mpv(mpv_path: &str) -> Result<()> {
    let socket = config::mpv_socket_path()?;
    if let Some(dir) = socket.parent() {
        #[cfg(unix)]
        std::fs::create_dir_all(dir)?;
        #[cfg(windows)]
        let _ = dir; // named pipes need no directory
    }

    let mut cmd = std::process::Command::new(mpv_path);
    cmd.arg("--idle=yes")
        .arg("--no-video")
        .arg("--really-quiet")
        .arg(format!("--input-ipc-server={}", socket.display()))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    // Detach from our session so the player outlives the CLI and its terminal.
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }

    match cmd.spawn() {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!(CliError::MpvMissing),
        Err(e) => Err(e).context("failed to launch mpv"),
    }
}

pub fn cleanup_runtime_files() {
    if let Ok(queue) = config::queue_path() {
        let _ = std::fs::remove_file(queue);
    }
    #[cfg(unix)]
    if let Ok(socket) = config::mpv_socket_path() {
        let _ = std::fs::remove_file(socket);
    }
}
