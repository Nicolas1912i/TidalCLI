pub mod mpv;
pub mod queue;

use crate::cli::PlayArgs;
use anyhow::{bail, Context, Result};
use futures::StreamExt;
use tidalrs::{AudioQuality, ResourceType, SearchQuery, TidalClient, Track};

/// Queues longer than this are truncated: every track needs an API call and
/// TIDAL stream URLs expire, so very long queues would break near the end anyway.
const MAX_QUEUE: usize = 100;
const RESOLVE_CONCURRENCY: usize = 6;

pub struct ResolvedTrack {
    pub meta: queue::QueueItem,
    pub url: String,
}

/// Turn play arguments into the list of tracks to queue.
pub async fn collect_tracks(client: &TidalClient, args: &PlayArgs) -> Result<Vec<Track>> {
    if let Some(id) = args.track {
        return Ok(vec![client.track(id).await.context("fetching track")?]);
    }
    if let Some(id) = args.album {
        let tracks = client
            .album_tracks(id, Some(0), Some(MAX_QUEUE as u32))
            .await
            .context("fetching album tracks")?;
        return Ok(tracks.items);
    }
    if let Some(uuid) = &args.playlist {
        let tracks = client
            .playlist_tracks(uuid, Some(0), Some(MAX_QUEUE as u32))
            .await
            .context("fetching playlist tracks")?;
        return Ok(tracks.items);
    }

    let query = args.query.join(" ");
    if query.trim().is_empty() {
        bail!("nothing to play: pass a search query or one of --track/--album/--playlist");
    }
    let mut search = SearchQuery::new(&query);
    search.limit = Some(1);
    search.search_types = Some(vec![ResourceType::Track]);
    let results = client.search(search).await.context("searching TIDAL")?;
    let track = results
        .tracks
        .items
        .into_iter()
        .next()
        .with_context(|| format!("no tracks found for \"{query}\""))?;
    Ok(vec![track])
}

/// Fetch a stream URL for every track, preserving order.
pub async fn resolve_streams(
    client: &TidalClient,
    tracks: Vec<Track>,
    quality: AudioQuality,
) -> Result<Vec<ResolvedTrack>> {
    let total = tracks.len();
    let resolved: Vec<Result<ResolvedTrack>> = futures::stream::iter(tracks)
        .map(|track| async move {
            let stream = client
                .track_stream(track.id, quality)
                .await
                .with_context(|| format!("getting stream for \"{}\"", track.title))?;
            let url = stream
                .primary_url()
                .with_context(|| format!("no stream URL for \"{}\"", track.title))?
                .to_string();
            Ok(ResolvedTrack {
                meta: queue::QueueItem {
                    track_id: track.id,
                    title: track.title.clone(),
                    artist: crate::output::artists_line(&track.artists),
                    duration: track.duration,
                },
                url,
            })
        })
        .buffered(RESOLVE_CONCURRENCY)
        .collect()
        .await;

    let mut out = Vec::with_capacity(total);
    for r in resolved {
        match r {
            Ok(t) => out.push(t),
            // Skip region-locked/unavailable tracks instead of aborting the queue.
            Err(e) => eprintln!("warning: skipping track: {e:#}"),
        }
    }
    if out.is_empty() {
        bail!("could not resolve a stream URL for any track");
    }
    Ok(out)
}
