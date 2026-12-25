//! Las secciones de la portada y las emisoras: qué etiquetas busca cada una.
use std::{collections::HashSet, thread};

use crate::{Track, audius, filters, random};

const PER_ROW: usize = 10;
const PER_BATCH: usize = 16;
const PER_DIVE: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SectionId {
    Vhs,
    Genre,
    Hidden,
    Mood,
    Cyber,
    Affinity,
}

/// Cuántas hay, contando las que no salen en la portada.
pub const COUNT: usize = 6;

/// Orden de la portada. CyberMint tiene su propia pantalla.
pub const HOME: [SectionId; 5] = [
    SectionId::Affinity,
    SectionId::Vhs,
    SectionId::Genre,
    SectionId::Hidden,
    SectionId::Mood,
];

const ANY_GENRE: [&str; 12] = [
    "indie rock",
    "dream pop",
    "jazz fusion",
    "dub",
    "bossa nova",
    "krautrock",
    "trip hop",
    "post punk",
    "afrobeat",
    "ambient",
    "psychedelic rock",
    "neo soul",
];

struct Mood {
    label: &'static str,
    tags: [&'static str; 3],
}

fn mood(hour: u32) -> Mood {
    match hour {
        0..7 | 22.. => Mood {
            label: "Calma",
            tags: ["chillout", "ambient", "downtempo"],
        },
        7..12 => Mood {
            label: "Buen rollo",
            tags: ["funk", "feel good", "soul"],
        },
        12..19 => Mood {
            label: "Energía alta",
            tags: ["breakbeat", "electro", "dance"],
        },
        _ => Mood {
            label: "Soñador",
            tags: ["dream pop", "ethereal", "shoegaze"],
        },
    }
}

#[derive(Default)]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(String),
}

#[derive(Default)]
pub struct Section {
    pub status: Status,
    pub description: String,
    /// De dónde ha salido la tanda actual.
    pub tags: Vec<String>,
    pub tracks: Vec<Track>,
}

impl SectionId {
    pub fn title(self) -> &'static str {
        match self {
            SectionId::Vhs => "VCR Chronos // VHS Vintage",
            SectionId::Genre => "Onda Estática",
            SectionId::Hidden => "Cápsula Anónima",
            SectionId::Mood => "Mix de Ánimo Dinámico",
            SectionId::Cyber => "~/cybermint/pistas",
            SectionId::Affinity => "Frecuencia de Afinidad",
        }
    }

    /// Etiquetas al azar para una tanda nueva, y cómo contarlo.
    pub fn plan(self, tastes: &[String], hour: u32) -> (Vec<String>, String) {
        let any = |tags: &[&str], n| -> Vec<String> {
            random::shuffled(tags.to_vec())
                .into_iter()
                .take(n)
                .map(String::from)
                .collect()
        };
        match self {
            SectionId::Vhs => (
                any(
                    &[
                        "city pop",
                        "vaporwave",
                        "synthwave",
                        "future funk",
                        "retrowave",
                    ],
                    2,
                ),
                "City pop japonés, synthwave y vaporwave: nostalgia analógica de los 80 y 90."
                    .into(),
            ),
            SectionId::Genre => {
                let mut tags = random::shuffled(tastes.to_vec());
                tags.truncate(3);
                if tags.is_empty() {
                    tags = any(&ANY_GENRE, 2);
                }
                let text = format!("Señales nuevas de {}.", tags.join(", "));
                (tags, text)
            }
            // Parte de tus artistas, no de etiquetas: ver [`affinity_plan`].
            SectionId::Affinity => (Vec::new(), String::new()),
            SectionId::Hidden => (
                any(&ANY_GENRE, 2),
                "Lo que casi nadie ha oído: menos de 100 escuchas.".into(),
            ),
            SectionId::Mood => {
                let mood = mood(hour);
                (
                    any(&mood.tags, 2),
                    format!("Vibra sugerida para esta hora: {}.", mood.label),
                )
            }
            SectionId::Cyber => (
                any(
                    &[
                        "nu disco",
                        "italo disco",
                        "space disco",
                        "french house",
                        "synth disco",
                    ],
                    2,
                ),
                "synth-disco · nu-disco · french touch — sintetizadores para romper la rutina."
                    .into(),
            ),
        }
    }

    fn max_plays(self) -> u64 {
        if self == SectionId::Hidden {
            100
        } else {
            filters::MAX_PLAYS
        }
    }
}

/// Tus últimos tres artistas distintos: sus canciones, y cómo contarlo.
pub(crate) fn affinity_plan(songs: Vec<(String, String)>) -> (Vec<String>, String) {
    let mut artists: Vec<(String, String)> = Vec::new();
    for (id, artist) in songs {
        let is_new = !artists
            .iter()
            .any(|(_, a)| a.to_lowercase() == artist.to_lowercase());
        if id.starts_with("audius:") && is_new && artists.len() < 3 {
            artists.push((id, artist));
        }
    }
    let (ids, names): (Vec<_>, Vec<_>) = artists.into_iter().unzip();
    let text = match names.len() {
        0 => String::new(),
        _ => format!("Sintonizada con {}, sin repetirlos.", names.join(", ")),
    };
    (ids, text)
}

/// Una canción de cada artista parecido a los de esas canciones.
fn affinity(songs: &[String], n: usize, known: &HashSet<String>) -> Result<Vec<Track>, String> {
    let related: Vec<Result<Vec<String>, String>> = at_once(songs, audius::related_artists);
    if let Some(Err(e)) = related
        .first()
        .filter(|_| related.iter().all(Result::is_err))
    {
        return Err(e.clone());
    }
    let mut artists: Vec<String> = Vec::new();
    for artist in related.into_iter().flatten().flatten() {
        if !artists.contains(&artist) {
            artists.push(artist);
        }
    }
    let mut artists = random::shuffled(artists);
    artists.truncate(n + 6);
    let mut found = Vec::new();
    for group in artists.chunks(6) {
        for songs in at_once(group, audius::songs_by).into_iter().flatten() {
            let best = filters::select(songs, "", filters::MAX_PLAYS, 4, known);
            found.extend(random::shuffled(best).into_iter().next());
        }
        if found.len() >= n {
            break;
        }
    }
    found.truncate(n);
    Ok(found)
}

fn at_once<T: Send>(
    items: &[String],
    work: impl Fn(&str) -> Result<T, String> + Sync,
) -> Vec<Result<T, String>> {
    thread::scope(|scope| {
        let work = &work;
        let running: Vec<_> = items
            .iter()
            .map(|item| scope.spawn(move || work(item)))
            .collect();
        running
            .into_iter()
            .map(|t| t.join().unwrap_or_else(|_| Err("fallo interno".into())))
            .collect()
    })
}

pub struct Station {
    pub id: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub frequency: &'static str,
    pub tags: &'static [&'static str],
}

pub const STATIONS: [Station; 4] = [
    Station {
        id: "lofi",
        name: "Lo-Fi Mint",
        tagline: "Menta Lo-Fi con menta fresca",
        frequency: "88.1",
        tags: &["chillhop", "lofi hip hop", "jazzhop"],
    },
    Station {
        id: "lane",
        name: "Mint Lane",
        tagline: "El camino de la menta y la paz",
        frequency: "91.7",
        tags: &["psychedelic folk", "new age", "ambient", "balearic"],
    },
    Station {
        id: "lights",
        name: "Mint Lights",
        tagline: "Luces menta, tecno menta",
        frequency: "104.3",
        tags: &["minimal techno", "dub techno", "acid house"],
    },
    Station {
        id: "expansions",
        name: "Mint Expansions",
        tagline: "Expande tu menta",
        frequency: "107.9",
        tags: &["spiritual jazz", "nu jazz", "jazz fusion"],
    },
];

/// Una tanda de canciones de varias etiquetas, intercaladas.
fn gather(
    tags: &[String],
    max_plays: u64,
    n: usize,
    known: &HashSet<String>,
) -> Result<Vec<Track>, String> {
    let found = at_once(tags, audius::browse);
    if let Some(Err(e)) = found.first().filter(|_| found.iter().all(Result::is_err)) {
        return Err(e.clone());
    }
    // De lo mejor de cada etiqueta, unas cuantas al azar: así cada tanda es otra.
    let lists: Vec<Vec<Track>> = found
        .into_iter()
        .zip(tags)
        .map(|(list, tag)| {
            random::shuffled(filters::select(
                list.unwrap_or_default(),
                tag,
                max_plays,
                n * 3,
                known,
            ))
        })
        .collect();
    Ok(interleave(lists, n))
}

/// a1, b1, c1, a2, b2… sin repetir artista.
fn interleave(lists: Vec<Vec<Track>>, n: usize) -> Vec<Track> {
    let mut lists: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let (mut out, mut artists) = (Vec::new(), HashSet::new());
    while out.len() < n {
        let round: Vec<Track> = lists.iter_mut().filter_map(Iterator::next).collect();
        if round.is_empty() {
            break;
        }
        out.extend(
            round
                .into_iter()
                .filter(|t| artists.insert(t.artist.to_lowercase())),
        );
    }
    out.truncate(n);
    out
}

pub(crate) fn load(
    id: SectionId,
    tags: &[String],
    known: &HashSet<String>,
) -> Result<Vec<Track>, String> {
    batch(id, tags, PER_ROW, known)
}

/// Otra tanda para «Ver más».
pub(crate) fn load_more(
    id: SectionId,
    tags: &[String],
    known: &HashSet<String>,
) -> Result<Vec<Track>, String> {
    batch(id, tags, PER_BATCH, known)
}

/// Botón del Caos: unas cuantas de la Cápsula Anónima.
pub(crate) fn dive(known: &HashSet<String>) -> Result<Vec<Track>, String> {
    let (tags, _) = SectionId::Hidden.plan(&[], 0);
    batch(SectionId::Hidden, &tags, PER_DIVE, known)
}

fn batch(
    id: SectionId,
    tags: &[String],
    n: usize,
    known: &HashSet<String>,
) -> Result<Vec<Track>, String> {
    match id {
        SectionId::Affinity => affinity(tags, n, known),
        _ => gather(tags, id.max_plays(), n, known),
    }
}

pub(crate) fn tune(station: &Station, known: &HashSet<String>) -> Result<Vec<Track>, String> {
    let tags: Vec<String> = station.tags.iter().map(|t| t.to_string()).collect();
    gather(&tags, filters::MAX_PLAYS, 30, known)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(artist: &str) -> Track {
        Track {
            artist: artist.into(),
            ..Track::default()
        }
    }

    #[test]
    fn interleaves_without_repeating_artists() {
        let lists = vec![
            vec![track("a"), track("b"), track("c")],
            vec![track("A"), track("d")],
        ];
        let names: Vec<_> = interleave(lists, 3).into_iter().map(|t| t.artist).collect();
        assert_eq!(names, ["a", "b", "d"]);
    }

    #[test]
    fn genre_section_uses_your_tastes() {
        let (tags, text) = SectionId::Genre.plan(&["dub".into()], 12);
        assert_eq!(tags, ["dub"]);
        assert!(text.contains("dub"));
        assert_eq!(SectionId::Genre.plan(&[], 12).0.len(), 2);
    }

    #[test]
    fn affinity_starts_from_three_different_artists() {
        let song = |id: &str, artist: &str| (id.to_string(), artist.to_string());
        let (ids, text) = affinity_plan(vec![
            song("audius:1", "Ana"),
            song("local:/x", "Beto"),
            song("audius:2", "ANA"),
            song("audius:3", "Caro"),
        ]);
        assert_eq!(ids, ["audius:1", "audius:3"]);
        assert_eq!(text, "Sintonizada con Ana, Caro, sin repetirlos.");
        assert!(affinity_plan(Vec::new()).0.is_empty());
    }

    #[test]
    fn every_hour_has_a_mood() {
        for hour in 0..24 {
            assert!(!mood(hour).label.is_empty());
        }
    }
}
