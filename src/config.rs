use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// Device-flow credentials of a TIDAL client with streaming entitlements.
// Same publicly known pair shipped by python-tidal; override via env or config.
const DEFAULT_CLIENT_ID: &str = "fX2JxdmntZWK0ixT";
const DEFAULT_CLIENT_SECRET: &str = "1Nn9AfDAjxrgJFJbKNWLeAyKGVGmINuXPPLHVXAvxAg=";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub quality: Option<String>,
    pub mpv_path: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
}

pub fn config_dir() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("could not determine the OS config directory")?
        .join("tidal-cli");
    Ok(dir)
}

pub fn tokens_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("tokens.json"))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.json"))
}

/// Directory for runtime state (mpv socket, queue file).
pub fn runtime_dir() -> Result<PathBuf> {
    let dir = dirs::runtime_dir()
        .or_else(|| dirs::cache_dir().map(|d| d.join("run")))
        .context("could not determine a runtime directory")?
        .join("tidal-cli");
    Ok(dir)
}

pub fn queue_path() -> Result<PathBuf> {
    Ok(runtime_dir()?.join("queue.json"))
}

#[cfg(unix)]
pub fn mpv_socket_path() -> Result<PathBuf> {
    Ok(runtime_dir()?.join("mpv.sock"))
}

#[cfg(windows)]
pub fn mpv_socket_path() -> Result<PathBuf> {
    Ok(PathBuf::from(r"\\.\pipe\tidal-cli-mpv"))
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = config_path()?;
        match std::fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw)
                .with_context(|| format!("invalid config file at {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    pub fn client_id(&self) -> String {
        std::env::var("TIDAL_CLIENT_ID")
            .ok()
            .or_else(|| self.client_id.clone())
            .unwrap_or_else(|| DEFAULT_CLIENT_ID.to_string())
    }

    pub fn client_secret(&self) -> String {
        std::env::var("TIDAL_CLIENT_SECRET")
            .ok()
            .or_else(|| self.client_secret.clone())
            .unwrap_or_else(|| DEFAULT_CLIENT_SECRET.to_string())
    }

    pub fn quality(&self, cli_override: Option<crate::cli::Quality>) -> tidalrs::AudioQuality {
        if let Some(q) = cli_override {
            return q.into();
        }
        match self.quality.as_deref() {
            Some("low") => tidalrs::AudioQuality::Low,
            Some("high") => tidalrs::AudioQuality::High,
            Some("max") => tidalrs::AudioQuality::HiResLossless,
            _ => tidalrs::AudioQuality::Lossless,
        }
    }

    pub fn mpv_path(&self) -> String {
        std::env::var("TIDAL_MPV_PATH")
            .ok()
            .or_else(|| self.mpv_path.clone())
            .unwrap_or_else(|| "mpv".to_string())
    }
}
