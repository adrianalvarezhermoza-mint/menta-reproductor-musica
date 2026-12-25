//! Música guardada en el equipo.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

use lofty::{config::ParseOptions, prelude::*, probe::Probe};

use crate::{Track, track::clean};

const EXTENSIONS: [&str; 8] = ["mp3", "flac", "ogg", "opus", "m4a", "aac", "wav", "wma"];

/// `~/Música`, o la carpeta de música que tenga el sistema.
pub fn default_dir() -> Option<PathBuf> {
    let home = PathBuf::from(env::var_os("HOME")?);
    ["Música", "Music"]
        .iter()
        .map(|name| home.join(name))
        .find(|dir| dir.is_dir())
}

/// Todas las canciones de la carpeta y sus subcarpetas, por artista y título.
pub fn scan(dir: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            // No sigue enlaces a carpetas: podrían formar un círculo.
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(path),
                Ok(_) if is_music(&path) => tracks.extend(read(&path)),
                _ => {}
            }
        }
    }
    tracks.sort_by_cached_key(|t| (t.artist.to_lowercase(), t.title.to_lowercase()));
    tracks
}

fn is_music(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_lowercase().as_str()))
}

/// Sin etiquetas legibles, vale el nombre del archivo.
fn read(path: &Path) -> Option<Track> {
    let location = path.to_str()?.to_string();
    // Sin carátulas: ocupan mucha más memoria que todo lo demás.
    let options = ParseOptions::new().read_cover_art(false);
    let file = Probe::open(path)
        .ok()
        .and_then(|p| p.options(options).read().ok());
    let tag = file
        .as_ref()
        .and_then(|f| f.primary_tag().or_else(|| f.first_tag()));
    let text = |value: Option<std::borrow::Cow<str>>| value.map(|v| clean(&v)).unwrap_or_default();

    let mut title = text(tag.and_then(|t| t.title()));
    if title.is_empty() {
        title = clean(path.file_stem()?.to_str()?);
    }
    Some(Track {
        id: format!("local:{location}"),
        title,
        artist: text(tag.and_then(|t| t.artist())),
        duration_secs: file.map_or(0, |f| f.properties().duration().as_secs() as u32),
        is_playable: true,
        stream_url: location,
        ..Track::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_music_in_subfolders_and_falls_back_to_the_file_name() {
        let dir = env::temp_dir().join(format!("menta-prueba-{}", std::process::id()));
        fs::create_dir_all(dir.join("disco")).unwrap();
        fs::write(dir.join("disco/Una Canción.MP3"), b"no es audio").unwrap();
        fs::write(dir.join("portada.jpg"), b"").unwrap();
        let found = scan(&dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Una Canción");
        assert!(found[0].is_local());
    }
}
