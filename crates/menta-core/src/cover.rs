//! La carátula de una canción, solo cuando se va a ver.
use std::{path::Path, time::Duration};

use lofty::{file::TaggedFileExt, probe::Probe};

use crate::Track;

const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// La imagen tal cual (JPEG, PNG…), de la red o de dentro del archivo.
/// Tarda: hay que llamarla fuera del hilo de la interfaz.
pub fn load(track: &Track) -> Option<Vec<u8>> {
    if track.is_local() {
        let file = Probe::open(Path::new(&track.stream_url))
            .ok()?
            .read()
            .ok()?;
        let tag = file.primary_tag().or_else(|| file.first_tag())?;
        return Some(tag.pictures().first()?.data().to_vec());
    }
    if !track.cover_url.starts_with("https://") {
        return None;
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent.get(&track.cover_url).call().ok()?;
    response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .ok()
}
