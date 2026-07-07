use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "tidal", version, about = "Control TIDAL from your terminal: search, playlists, favorites, playback (mpv) and desktop app control")]
pub struct Cli {
    /// Output machine-readable JSON instead of tables (read commands)
    #[arg(long, global = true)]
    pub json: bool,

    /// Streaming quality (defaults to config value or lossless)
    #[arg(long, global = true, value_enum)]
    pub quality: Option<Quality>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum Quality {
    Low,
    High,
    Lossless,
    Max,
}

impl From<Quality> for tidalrs::AudioQuality {
    fn from(q: Quality) -> Self {
        match q {
            Quality::Low => tidalrs::AudioQuality::Low,
            Quality::High => tidalrs::AudioQuality::High,
            Quality::Lossless => tidalrs::AudioQuality::Lossless,
            Quality::Max => tidalrs::AudioQuality::HiResLossless,
        }
    }
}

#[derive(Subcommand)]
pub enum Command {
    /// Manage authentication with TIDAL
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
    /// Search the TIDAL catalog
    Search {
        query: Vec<String>,
        #[arg(long = "type", value_enum, default_value = "all")]
        kind: SearchKind,
        #[arg(long, default_value = "10")]
        limit: u32,
    },
    /// Play music in the terminal (shortcut for `player play`)
    Play(PlayArgs),
    /// Control the terminal player (mpv)
    Player {
        #[command(subcommand)]
        command: PlayerCommand,
    },
    /// Control the TIDAL desktop app
    App {
        #[command(subcommand)]
        command: AppCommand,
    },
    /// Manage your playlists
    Playlist {
        #[command(subcommand)]
        command: PlaylistCommand,
    },
    /// Manage your favorites
    Favorites {
        #[command(subcommand)]
        command: FavoritesCommand,
    },
}

#[derive(Subcommand)]
pub enum AuthCommand {
    /// Log in via the TIDAL device flow
    Login,
    /// Delete stored credentials
    Logout,
    /// Show the current session
    Status,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum SearchKind {
    All,
    Track,
    Album,
    Artist,
    Playlist,
}

#[derive(Args, Clone)]
pub struct PlayArgs {
    /// Search query; the top matching track (or album with --first-album) is played
    pub query: Vec<String>,
    /// Play a specific track by ID
    #[arg(long, conflicts_with_all = ["album", "playlist"])]
    pub track: Option<u64>,
    /// Play a whole album by ID
    #[arg(long, conflicts_with = "playlist")]
    pub album: Option<u64>,
    /// Play a whole playlist by UUID
    #[arg(long)]
    pub playlist: Option<String>,
}

#[derive(Subcommand)]
pub enum PlayerCommand {
    /// Start playback (replaces the current queue)
    Play(PlayArgs),
    /// Pause playback
    Pause,
    /// Resume playback
    Resume,
    /// Toggle pause/resume
    Toggle,
    /// Skip to the next track in the queue
    Next,
    /// Go back to the previous track in the queue
    Prev,
    /// Stop the player and clean up
    Stop,
    /// Show what is playing
    Status,
    /// Set the player volume (0-100)
    Volume { level: u8 },
    /// Show or extend the queue
    Queue {
        #[command(subcommand)]
        command: Option<QueueCommand>,
    },
}

#[derive(Subcommand)]
pub enum QueueCommand {
    /// Append tracks to the queue
    Add(PlayArgs),
}

#[derive(Subcommand)]
pub enum AppCommand {
    /// Toggle play/pause in the desktop app
    PlayPause,
    /// Next track in the desktop app
    Next,
    /// Previous track in the desktop app
    Prev,
    /// Show what the desktop app is playing (Linux/MPRIS only)
    Status,
}

#[derive(Subcommand)]
pub enum PlaylistCommand {
    /// List your playlists
    List,
    /// Show a playlist and its tracks
    Show { id: String },
    /// Create a new playlist
    Create {
        name: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    /// Add tracks to a playlist
    Add {
        id: String,
        #[arg(long = "track", required = true)]
        tracks: Vec<u64>,
    },
    /// Remove a track from a playlist
    Remove {
        id: String,
        #[arg(long)]
        track: u64,
    },
}

#[derive(Subcommand)]
pub enum FavoritesCommand {
    /// List your favorite tracks
    Tracks,
    /// List your favorite albums
    Albums,
    /// List your favorite artists
    Artists,
    /// Add a favorite
    Add(FavoriteItem),
    /// Remove a favorite
    Remove(FavoriteItem),
}

#[derive(Args)]
#[group(required = true, multiple = false)]
pub struct FavoriteItem {
    #[arg(long)]
    pub track: Option<u64>,
    #[arg(long)]
    pub album: Option<u64>,
    #[arg(long)]
    pub artist: Option<u64>,
}
