use crate::cli::PlayArgs;
use crate::config::Config;
use crate::output::fmt_duration;
use crate::player::{collect_tracks, mpv::MpvClient, queue, resolve_streams};
use anyhow::Result;
use serde_json::{json, Value};
use tidalrs::{AudioQuality, TidalClient};

pub async fn play(
    client: &TidalClient,
    config: &Config,
    args: &PlayArgs,
    quality: AudioQuality,
) -> Result<()> {
    let tracks = collect_tracks(client, args).await?;
    let resolved = resolve_streams(client, tracks, quality).await?;

    let mut mpv = MpvClient::connect_or_spawn(&config.mpv_path())?;

    let mut metas = Vec::with_capacity(resolved.len());
    for (i, track) in resolved.iter().enumerate() {
        let mode = if i == 0 { "replace" } else { "append" };
        mpv.loadfile(&track.url, mode)?;
        metas.push(track.meta.clone());
    }
    mpv.set_property("pause", json!(false))?;
    queue::save(&metas)?;

    let first = &metas[0];
    println!("Playing: {} — {}", first.title, first.artist);
    if metas.len() > 1 {
        println!("Queued {} tracks.", metas.len());
    }
    Ok(())
}

pub async fn queue_add(
    client: &TidalClient,
    config: &Config,
    args: &PlayArgs,
    quality: AudioQuality,
) -> Result<()> {
    let tracks = collect_tracks(client, args).await?;
    let resolved = resolve_streams(client, tracks, quality).await?;

    let mut mpv = MpvClient::connect_or_spawn(&config.mpv_path())?;
    let mut metas = Vec::with_capacity(resolved.len());
    for track in &resolved {
        mpv.loadfile(&track.url, "append-play")?;
        metas.push(track.meta.clone());
    }
    queue::append(&metas)?;
    println!("Queued {} track(s).", metas.len());
    Ok(())
}

pub fn pause() -> Result<()> {
    MpvClient::connect()?.set_property("pause", json!(true))?;
    println!("Paused.");
    Ok(())
}

pub fn resume() -> Result<()> {
    MpvClient::connect()?.set_property("pause", json!(false))?;
    println!("Resumed.");
    Ok(())
}

pub fn toggle() -> Result<()> {
    let mut mpv = MpvClient::connect()?;
    mpv.command(vec![json!("cycle"), json!("pause")])?;
    let paused = mpv.get_property("pause")?.as_bool().unwrap_or(false);
    println!("{}", if paused { "Paused." } else { "Resumed." });
    Ok(())
}

pub fn next() -> Result<()> {
    MpvClient::connect()?.command(vec![json!("playlist-next"), json!("weak")])?;
    println!("Skipped to next track.");
    Ok(())
}

pub fn prev() -> Result<()> {
    MpvClient::connect()?.command(vec![json!("playlist-prev"), json!("weak")])?;
    println!("Went back to previous track.");
    Ok(())
}

pub fn stop() -> Result<()> {
    MpvClient::connect()?.quit();
    println!("Player stopped.");
    Ok(())
}

pub fn volume(level: u8) -> Result<()> {
    let level = level.min(100);
    MpvClient::connect()?.set_property("volume", json!(level))?;
    println!("Volume set to {level}.");
    Ok(())
}

pub fn status(json_output: bool) -> Result<()> {
    let mut mpv = MpvClient::connect()?;
    let pos = mpv.get_property("playlist-pos").ok().and_then(|v| v.as_i64()).unwrap_or(-1);
    let paused = mpv.get_property("pause")?.as_bool().unwrap_or(false);
    let time_pos = mpv.get_property("time-pos").ok().and_then(|v| v.as_f64());
    let volume = mpv.get_property("volume").ok().and_then(|v| v.as_f64());

    let items = queue::load();
    let current = usize::try_from(pos).ok().and_then(|i| items.get(i));

    if json_output {
        return crate::output::print_json(&json!({
            "paused": paused,
            "position_seconds": time_pos,
            "volume": volume,
            "queue_index": if pos >= 0 { Value::from(pos) } else { Value::Null },
            "queue_length": items.len(),
            "track": current,
        }));
    }

    match current {
        Some(track) => {
            let elapsed = time_pos.map(|t| fmt_duration(t as u32)).unwrap_or_else(|| "?".into());
            println!(
                "{} {} — {} [{elapsed}/{}] ({}/{} in queue)",
                if paused { "⏸" } else { "▶" },
                track.title,
                track.artist,
                fmt_duration(track.duration),
                pos + 1,
                items.len(),
            );
        }
        None => println!("Player is idle (nothing loaded)."),
    }
    Ok(())
}

pub fn queue_show(json_output: bool) -> Result<()> {
    // Read mpv's position if it is running, but still list the queue if not.
    let pos = MpvClient::connect()
        .ok()
        .and_then(|mut mpv| mpv.get_property("playlist-pos").ok())
        .and_then(|v| v.as_i64())
        .unwrap_or(-1);

    let items = queue::load();
    if json_output {
        return crate::output::print_json(&json!({ "queue_index": pos, "items": items }));
    }
    if items.is_empty() {
        println!("Queue is empty.");
        return Ok(());
    }
    for (i, item) in items.iter().enumerate() {
        let marker = if i as i64 == pos { "▶" } else { " " };
        println!(
            "{marker} {:>3}. {} — {} [{}]",
            i + 1,
            item.title,
            item.artist,
            fmt_duration(item.duration),
        );
    }
    Ok(())
}
