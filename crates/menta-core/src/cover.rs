//! Las carátulas, solo cuando se van a ver.
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use lofty::{file::TaggedFileExt, probe::Probe};

use crate::Track;

const MAX_BYTES: u64 = 4 * 1024 * 1024;
const KEEP: Duration = Duration::from_secs(30 * 24 * 3600);

#[derive(Clone, Copy, PartialEq)]
pub enum Size {
    /// 150 px, para tarjetas y listas.
    Small,
    /// 480 px.
    Large,
}

/// `~/.cache/menta/caratulas`
fn cache_dir() -> Option<PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    Some(cache.join("menta/caratulas"))
}

/// La imagen tal cual (JPEG, PNG…), de la red o de dentro del archivo.
/// Tarda: hay que llamarla fuera del hilo de la interfaz.
pub fn load(track: &Track, size: Size) -> Option<Vec<u8>> {
    if track.is_local() {
        let file = Probe::open(Path::new(&track.stream_url))
            .ok()?
            .read()
            .ok()?;
        let tag = file.primary_tag().or_else(|| file.first_tag())?;
        return Some(tag.pictures().first()?.data().to_vec());
    }
    let url = match size {
        Size::Small => track.cover_url.replace("/480x480.", "/150x150."),
        Size::Large => track.cover_url.clone(),
    };
    if !url.starts_with("https://") {
        return None;
    }
    let mut hash = DefaultHasher::new();
    url.hash(&mut hash);
    let saved = cache_dir().map(|dir| dir.join(format!("{:016x}", hash.finish())));
    if let Some(image) = saved.as_ref().and_then(|path| fs::read(path).ok()) {
        return Some(image);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent.get(&url).call().ok()?;
    let image = response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .ok()?;
    if let Some(path) = saved {
        let _ = path.parent().map(fs::create_dir_all);
        let _ = fs::write(path, &image);
    }
    Some(image)
}

/// Borra las que llevan un mes guardadas.
pub fn clean_cache() {
    let Some(files) = cache_dir().and_then(|dir| fs::read_dir(dir).ok()) else {
        return;
    };
    for file in files.flatten() {
        let age = file
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|at| SystemTime::now().duration_since(at).ok());
        if age.is_some_and(|age| age > KEEP) {
            let _ = fs::remove_file(file.path());
        }
    }
}
