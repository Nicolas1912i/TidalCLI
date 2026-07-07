use crate::{auth, config::Config, error::CliError};
use anyhow::Result;
use tidalrs::TidalClient;

/// Client for endpoints that require a logged-in user.
pub fn authenticated_client(config: &Config) -> Result<TidalClient> {
    let stored = auth::load()?.ok_or(CliError::AuthRequired)?;
    Ok(base_client(config).with_authz(stored.authz()))
}

/// Client for the auth flow itself (no stored session required).
pub fn unauthenticated_client(config: &Config) -> TidalClient {
    base_client(config)
}

fn base_client(config: &Config) -> TidalClient {
    TidalClient::new(config.client_id()).with_authz_refresh_callback(|new_authz| {
        if let Err(e) = auth::save_refreshed(&new_authz) {
            eprintln!("warning: failed to persist refreshed TIDAL tokens: {e:#}");
        }
    })
}
