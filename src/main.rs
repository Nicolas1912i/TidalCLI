mod api;
mod auth;
mod cli;
mod commands;
mod config;
mod desktop;
mod error;
mod output;
mod player;

use clap::Parser;
use cli::{AuthCommand, Cli, Command, FavoritesCommand, PlayerCommand, PlaylistCommand, QueueCommand};
use error::CliError;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("Error: {e:#}");
        let code = e.downcast_ref::<CliError>().map(CliError::exit_code).unwrap_or(1);
        std::process::exit(code);
    }
}

async fn run(cli: Cli) -> anyhow::Result<()> {
    let config = config::Config::load()?;
    let quality = config.quality(cli.quality);
    let json = cli.json;

    match cli.command {
        Command::Auth { command } => match command {
            AuthCommand::Login => commands::auth::login(&config).await?,
            AuthCommand::Logout => commands::auth::logout()?,
            AuthCommand::Status => commands::auth::status(json)?,
        },
        Command::Search { query, kind, limit } => {
            let client = api::authenticated_client(&config)?;
            commands::search::run(&client, &query, kind, limit, json).await?;
        }
        Command::Play(args) => {
            let client = api::authenticated_client(&config)?;
            commands::player::play(&client, &config, &args, quality).await?;
        }
        Command::Player { command } => match command {
            PlayerCommand::Play(args) => {
                let client = api::authenticated_client(&config)?;
                commands::player::play(&client, &config, &args, quality).await?;
            }
            PlayerCommand::Pause => commands::player::pause()?,
            PlayerCommand::Resume => commands::player::resume()?,
            PlayerCommand::Toggle => commands::player::toggle()?,
            PlayerCommand::Next => commands::player::next()?,
            PlayerCommand::Prev => commands::player::prev()?,
            PlayerCommand::Stop => commands::player::stop()?,
            PlayerCommand::Status => commands::player::status(json)?,
            PlayerCommand::Volume { level } => commands::player::volume(level)?,
            PlayerCommand::Queue { command } => match command {
                Some(QueueCommand::Add(args)) => {
                    let client = api::authenticated_client(&config)?;
                    commands::player::queue_add(&client, &config, &args, quality).await?;
                }
                None => commands::player::queue_show(json)?,
            },
        },
        Command::App { command } => commands::app::run(&command)?,
        Command::Playlist { command } => {
            let client = api::authenticated_client(&config)?;
            match command {
                PlaylistCommand::List => commands::playlist::list(&client, json).await?,
                PlaylistCommand::Show { id } => commands::playlist::show(&client, &id, json).await?,
                PlaylistCommand::Create { name, description } => {
                    commands::playlist::create(&client, &name, &description, json).await?
                }
                PlaylistCommand::Add { id, tracks } => {
                    commands::playlist::add(&client, &id, tracks).await?
                }
                PlaylistCommand::Remove { id, track } => {
                    commands::playlist::remove(&client, &id, track).await?
                }
            }
        }
        Command::Favorites { command } => {
            let client = api::authenticated_client(&config)?;
            match command {
                FavoritesCommand::Tracks => commands::favorites::tracks(&client, json).await?,
                FavoritesCommand::Albums => commands::favorites::albums(&client, json).await?,
                FavoritesCommand::Artists => commands::favorites::artists(&client, json).await?,
                FavoritesCommand::Add(item) => commands::favorites::add(&client, &item).await?,
                FavoritesCommand::Remove(item) => commands::favorites::remove(&client, &item).await?,
            }
        }
    }
    Ok(())
}
