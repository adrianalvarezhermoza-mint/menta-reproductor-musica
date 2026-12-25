//! Letras de LRCLIB (<https://lrclib.net>): base pública, gratuita y sin clave.
use std::{thread, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::store::Store;

const API: &str = "https://lrclib.net/api";
const DAY: u64 = 24 * 3600;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    /// Formato LRC: `[01:23.45] texto`. Vacío si no están sincronizadas.
    pub synced: String,
    pub plain: String,
    pub is_instrumental: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiLyrics {
    #[serde(default)]
    artist_name: String,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    instrumental: bool,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

impl From<ApiLyrics> for Lyrics {
    fn from(l: ApiLyrics) -> Self {
        Lyrics {
            synced: l.synced_lyrics.unwrap_or_default(),
            plain: l.plain_lyrics.unwrap_or_default(),
            is_instrumental: l.instrumental,
        }
    }
}

impl Lyrics {
    /// Segundo en que empieza cada línea y su texto, en orden.
    pub fn lines(&self) -> Vec<(f64, String)> {
        let mut lines = Vec::new();
        for raw in self.synced.lines() {
            let mut rest = raw.trim();
            let mut times = Vec::new();
            while let Some((stamp, after)) = rest
                .strip_prefix('[')
                .and_then(|inner| inner.split_once(']'))
            {
                times.extend(seconds(stamp));
                rest = after.trim_start();
            }
            lines.extend(
                times
                    .into_iter()
                    .map(|time| (time, rest.trim().to_string())),
            );
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        lines
    }
}

fn seconds(stamp: &str) -> Option<f64> {
    let (minutes, seconds) = stamp.split_once(':')?;
    Some(minutes.parse::<f64>().ok()? * 60.0 + seconds.parse::<f64>().ok()?)
}

/// Minúsculas, sin «(Remastered)», «- 2012 Remaster» ni signos.
fn simplify(text: &str) -> String {
    let mut plain = String::new();
    let mut depth = 0;
    for c in text.to_lowercase().chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    if let Some((title, note)) = plain.rsplit_once(" - ")
        && ["remaster", "version", "edit", "mix", "live"]
            .iter()
            .any(|w| note.contains(w))
    {
        plain = title.to_string();
    }
    let words: Vec<&str> = plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words.join(" ")
}

/// La del artista correcto, sincronizada si la hay y de duración parecida.
fn pick(found: Vec<ApiLyrics>, artist: &str, duration: f64) -> Option<Lyrics> {
    let wanted = simplify(artist);
    let cost = |l: &ApiLyrics| {
        let unsynced = if l.synced_lyrics.is_some() { 0.0 } else { 20.0 };
        let gap = if duration > 0.0 {
            (l.duration - duration).abs()
        } else {
            0.0
        };
        unsynced + gap
    };
    found
        .into_iter()
        .filter(|l| {
            let name = simplify(&l.artist_name);
            !name.is_empty() && (name.contains(&wanted) || wanted.contains(&name))
        })
        // Con otra duración es otra versión: iría descompasada.
        .filter(|l| duration <= 0.0 || (l.duration - duration).abs() <= 12.0)
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .map(Lyrics::from)
}

/// `Ok(None)` si LRCLIB contesta que no la tiene.
fn get<T: DeserializeOwned>(path: &str, query: &[(&str, &str)]) -> Result<Option<T>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    for wait in [2, 4, 0] {
        let request = agent
            .get(format!("{API}/{path}"))
            .query_pairs(query.iter().copied());
        match request.call() {
            Ok(mut response) => {
                return response
                    .body_mut()
                    .read_json()
                    .map(Some)
                    .map_err(|e| e.to_string());
            }
            Err(ureq::Error::StatusCode(404)) => return Ok(None),
            // Saturado: se espera un poco y se insiste.
            Err(ureq::Error::StatusCode(503)) if wait > 0 => {
                thread::sleep(Duration::from_secs(wait));
            }
            Err(e) => return Err(format!("LRCLIB no responde: {e}")),
        }
    }
    Err("LRCLIB está saturado".into())
}

fn fetch(artist: &str, title: &str, duration: f64) -> Result<Option<Lyrics>, String> {
    let seconds = duration.round().to_string();
    let exact = [
        ("artist_name", artist),
        ("track_name", title),
        ("duration", seconds.as_str()),
    ];
    // La consulta exacta pesa unos 3 KB; la búsqueda, casi 200.
    if duration > 0.0
        && let Some(found) = get::<ApiLyrics>("get", &exact)?
        && (found.synced_lyrics.is_some() || found.instrumental)
    {
        return Ok(Some(found.into()));
    }
    let title = simplify(title);
    let found: Option<Vec<ApiLyrics>> =
        get("search", &[("artist_name", artist), ("track_name", &title)])?;
    Ok(pick(found.unwrap_or_default(), artist, duration))
}

/// Busca la letra, primero en lo ya guardado. Tarda: fuera de la interfaz.
pub fn find(artist: &str, title: &str, duration: f64) -> Result<Option<Lyrics>, String> {
    if artist.trim().is_empty() || title.trim().is_empty() {
        return Ok(None);
    }
    let store = Store::open()?;
    let key = format!(
        "letra:{}|{}|{:.0}",
        simplify(artist),
        simplify(title),
        duration
    );
    // Si no estaba, se vuelve a preguntar a los pocos días.
    if let Some(saved) = store.cached::<Option<Lyrics>>(&key, 365 * DAY)
        && (saved.is_some() || store.cached::<Option<Lyrics>>(&key, 5 * DAY).is_some())
    {
        return Ok(saved);
    }
    let lyrics = fetch(artist, title, duration)?;
    store.cache(&key, &lyrics);
    Ok(lyrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lrc_with_repeated_and_unordered_stamps() {
        let l = Lyrics {
            synced: "[ar:Alguien]\n[00:10.50][01:00]Coro\n[00:05.00] Hola\n[00:20]\nbasura".into(),
            ..Lyrics::default()
        };
        let text = |s: &str| s.to_string();
        assert_eq!(
            l.lines(),
            [
                (5.0, text("Hola")),
                (10.5, text("Coro")),
                (20.0, text("")),
                (60.0, text("Coro"))
            ]
        );
    }

    #[test]
    fn simplifies_titles() {
        assert_eq!(simplify("Starman - 2012 Remaster"), "starman");
        assert_eq!(
            simplify("Around the World (La La La) - Radio Version"),
            "around the world"
        );
        assert_eq!(simplify("Anti-Hero"), "anti hero");
        assert_eq!(simplify("銀のパンプス"), "銀のパンプス");
    }

    #[test]
    fn picks_the_right_artist_and_length() {
        let l = |artist: &str, duration, synced: Option<&str>| ApiLyrics {
            artist_name: artist.into(),
            duration,
            instrumental: false,
            synced_lyrics: synced.map(Into::into),
            plain_lyrics: Some(artist.into()),
        };
        let found = vec![
            l("Otro", 200.0, Some("[00:01]no")),
            l("A-ha", 260.0, Some("[00:01]directo")),
            l("a-ha", 201.0, None),
            l("a-ha", 203.0, Some("[00:01]sí")),
        ];
        assert_eq!(pick(found, "a-ha", 200.0).unwrap().synced, "[00:01]sí");
        assert_eq!(pick(vec![l("Otro", 200.0, None)], "a-ha", 200.0), None);
    }
}
