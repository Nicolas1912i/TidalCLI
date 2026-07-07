use thiserror::Error;

/// Errors with dedicated exit codes.
#[derive(Debug, Error)]
pub enum CliError {
    #[error("Not logged in. Run: tidal auth login")]
    AuthRequired,
    #[error("No active player. Start one with: tidal play <query>")]
    PlayerNotRunning,
    #[error("mpv not found. Install it:\n  macOS:   brew install mpv\n  Linux:   sudo apt install mpv\n  Windows: winget install mpv")]
    MpvMissing,
}

impl CliError {
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::AuthRequired => 2,
            CliError::PlayerNotRunning => 3,
            CliError::MpvMissing => 4,
        }
    }
}
