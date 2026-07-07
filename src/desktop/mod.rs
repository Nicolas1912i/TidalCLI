#[cfg(any(target_os = "macos", target_os = "windows"))]
mod mediakeys;
#[cfg(target_os = "linux")]
mod mpris_linux;

use anyhow::Result;

#[derive(Copy, Clone, Debug)]
pub enum MediaAction {
    PlayPause,
    Next,
    Prev,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn send(action: MediaAction) -> Result<()> {
    mediakeys::send(action)?;
    #[cfg(target_os = "macos")]
    eprintln!(
        "note: media keys go to the system's current \"Now Playing\" app; \
         make sure that is TIDAL."
    );
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn send(action: MediaAction) -> Result<()> {
    mpris_linux::send(action)
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn status() -> Result<()> {
    anyhow::bail!("`tidal app status` is only supported on Linux (MPRIS) in v1")
}

#[cfg(target_os = "linux")]
pub fn status() -> Result<()> {
    mpris_linux::status()
}
