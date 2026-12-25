//! Qué se descarta y qué suena primero. Sin red: todo se puede probar.
use std::collections::HashSet;

use crate::Track;

/// A partir de aquí ya no es «poco conocida» (en Audius).
pub const MAX_PLAYS: u64 = 1000;
const MIN_SECS: u32 = 90;
const MAX_SECS: u32 = 15 * 60;
/// Palabras que delatan una versión de otra canción.
const DERIVED: [&str; 9] = [
    "remix",
    "remixed",
    "rmx",
    "karaoke",
    "cover",
    "covers",
    "bootleg",
    "mashup",
    "カラオケ",
];

/// ¿Es una canción completa, propia y hecha por personas?
pub fn is_worthy(t: &Track) -> bool {
    t.is_playable
        && !t.is_ai
        && !t.is_remix
        && !t.title.is_empty()
        && !t.artist.is_empty()
        && (MIN_SECS..=MAX_SECS).contains(&t.duration_secs)
        && !is_derived(&t.title)
        && !says_ai(&t.artist)
}

fn is_derived(title: &str) -> bool {
    title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| DERIVED.contains(&word))
}

/// Artistas que se declaran IA en el nombre aunque Audius no los marque. Solo en
/// mayúsculas: «Ai» es también un nombre y una palabra en otros idiomas.
fn says_ai(artist: &str) -> bool {
    artist
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word == "AI" || word.eq_ignore_ascii_case("suno"))
}

/// Cuanto más alto, antes suena: pocas reproducciones, pero con algún ♥ y del
/// género pedido.
fn score(t: &Track, genre: &str) -> f64 {
    let rarity = -((t.plays + 1) as f64).ln();
    // Más ♥ que escuchas no es creíble (votos inflados): no suman.
    let liked = if (1..=t.plays).contains(&t.approvals) {
        3.0 + ((t.approvals + 1) as f64).ln()
    } else {
        0.0
    };
    let same_genre = if t.tags.iter().any(|tag| tag == genre) {
        2.0
    } else {
        0.0
    };
    rarity + liked + same_genre
}

/// De una búsqueda en bruto, las `n` mejores rarezas: menos de `max_plays`
/// reproducciones, que no estén en `known` y una sola por artista.
pub fn select(
    tracks: Vec<Track>,
    genre: &str,
    max_plays: u64,
    n: usize,
    known: &HashSet<String>,
) -> Vec<Track> {
    let genre = genre.trim().to_lowercase();
    let mut good: Vec<Track> = tracks
        .into_iter()
        .filter(|t| is_worthy(t) && t.plays < max_plays && !known.contains(&t.id))
        .collect();
    good.sort_by(|a, b| score(b, &genre).total_cmp(&score(a, &genre)));

    let mut artists = HashSet::new();
    good.retain(|t| artists.insert(t.artist.to_lowercase()));
    good.truncate(n);
    good
}

#[cfg(test)]
mod tests {
    use super::*;

    fn select(tracks: Vec<Track>, genre: &str, max_plays: u64, n: usize) -> Vec<Track> {
        super::select(tracks, genre, max_plays, n, &HashSet::new())
    }

    #[test]
    fn never_repeats_what_you_know() {
        let known = HashSet::from(["a".to_string()]);
        let list = super::select(
            vec![track("a", 1, 1), track("b", 9, 1)],
            "x",
            1000,
            9,
            &known,
        );
        assert_eq!(ids(&list), ["b"]);
    }

    fn track(id: &str, plays: u64, approvals: u64) -> Track {
        Track {
            id: id.into(),
            title: format!("Canción {id}"),
            artist: format!("Artista {id}"),
            duration_secs: 200,
            plays,
            approvals,
            tags: vec!["vaporwave".into()],
            is_playable: true,
            ..Track::default()
        }
    }

    fn ids(tracks: &[Track]) -> Vec<&str> {
        tracks.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn discards_what_the_plan_says() {
        let ok = track("a", 1, 1);
        assert!(is_worthy(&ok));
        assert!(!is_worthy(&Track {
            duration_secs: 89,
            ..ok.clone()
        }));
        assert!(!is_worthy(&Track {
            duration_secs: 901,
            ..ok.clone()
        }));
        assert!(!is_worthy(&Track {
            is_ai: true,
            ..ok.clone()
        }));
        assert!(!is_worthy(&Track {
            is_remix: true,
            ..ok.clone()
        }));
        assert!(!is_worthy(&Track {
            is_playable: false,
            ..ok.clone()
        }));
        assert!(!is_worthy(&Track {
            title: "Hello (Foo REMIX)".into(),
            ..ok
        }));
    }

    #[test]
    fn whole_words_only() {
        assert!(is_derived("Yesterday [Cover]"));
        assert!(!is_derived("Discovery"));
        assert!(!is_derived("Undercover Lover"));
    }

    #[test]
    fn liked_rarities_go_first() {
        let list = select(
            vec![
                track("popular", 900, 5),
                track("nadie", 5, 0),
                track("joya", 40, 6),
            ],
            "vaporwave",
            1000,
            9,
        );
        assert_eq!(ids(&list), ["joya", "nadie", "popular"]);
    }

    #[test]
    fn inflated_likes_do_not_count() {
        let list = select(
            vec![track("inflada", 10, 86), track("joya", 40, 6)],
            "vaporwave",
            1000,
            9,
        );
        assert_eq!(ids(&list), ["joya", "inflada"]);
    }

    #[test]
    fn spots_self_declared_ai_artists() {
        assert!(says_ai("K - AI Music"));
        assert!(!says_ai("Ai Otsuka"));
        assert!(!says_ai("Mairi"));
    }

    #[test]
    fn respects_play_limit_and_size() {
        let list = select(
            vec![track("a", 1000, 9), track("b", 10, 1), track("c", 20, 1)],
            "x",
            1000,
            1,
        );
        assert_eq!(ids(&list), ["b"]);
    }

    #[test]
    fn one_song_per_artist_and_no_duplicates() {
        let a = track("a", 10, 3);
        let same_artist = Track {
            artist: a.artist.to_uppercase(),
            ..track("b", 20, 3)
        };
        assert_eq!(
            ids(&select(vec![a.clone(), same_artist, a], "x", 1000, 9)),
            ["a"]
        );
    }
}
