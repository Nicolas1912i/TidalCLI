use super::MediaAction;
use anyhow::{Context, Result};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

pub fn send(action: MediaAction) -> Result<()> {
    let mut enigo = Enigo::new(&Settings::default()).context(
        "could not initialize input synthesis \
         (on macOS, grant your terminal Accessibility permission in \
         System Settings > Privacy & Security > Accessibility)",
    )?;
    let key = match action {
        MediaAction::PlayPause => Key::MediaPlayPause,
        MediaAction::Next => Key::MediaNextTrack,
        MediaAction::Prev => Key::MediaPrevTrack,
    };
    enigo
        .key(key, Direction::Click)
        .context("failed to send the media key")?;
    Ok(())
}
