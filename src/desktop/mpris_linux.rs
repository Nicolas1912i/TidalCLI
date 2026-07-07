use super::MediaAction;
use anyhow::{Context, Result};
use mpris::{PlayerFinder, Player};

fn find_tidal() -> Result<Player> {
    let finder = PlayerFinder::new().context("could not connect to D-Bus")?;
    let players = finder.find_all().context("listing MPRIS players")?;
    players
        .into_iter()
        .find(|p| {
            p.identity().to_lowercase().contains("tidal")
                || p.bus_name().to_lowercase().contains("tidal")
        })
        .context(
            "no TIDAL MPRIS player found — is the TIDAL desktop app (e.g. tidal-hifi) running?",
        )
}

pub fn send(action: MediaAction) -> Result<()> {
    let player = find_tidal()?;
    match action {
        MediaAction::PlayPause => player.play_pause().context("sending play/pause")?,
        MediaAction::Next => player.next().context("sending next")?,
        MediaAction::Prev => player.previous().context("sending previous")?,
    }
    Ok(())
}

pub fn status() -> Result<()> {
    let player = find_tidal()?;
    let status = player.get_playback_status().context("reading playback status")?;
    let metadata = player.get_metadata().context("reading metadata")?;
    let title = metadata.title().unwrap_or("<unknown>");
    let artists = metadata.artists().map(|a| a.join(", ")).unwrap_or_default();
    println!("{status:?}: {title} — {artists}");
    Ok(())
}
