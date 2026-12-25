//! Letras de LRCLIB (<https://lrclib.net>): base pública, gratuita y sin clave.
use std::{
    env, fs,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Track, store::Store};

const API: &str = "https://lrclib.net/api";
const DAY: u64 = 24 * 3600;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    /// Formato LRC: `[01:23.45] texto`. Vacío si no están sincronizadas.
    pub synced: String,
    pub plain: String,
    pub is_instrumental: bool,
    /// Segundos que esta copia de la canción va por detrás de la letra.
    #[serde(skip)]
    pub offset: f64,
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
            offset: 0.0,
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
                    .map(|time| ((time + self.offset).max(0.0), rest.trim().to_string())),
            );
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        lines
    }

    /// La letra en formato LRC, ya puesta en hora.
    pub fn to_lrc(&self) -> String {
        self.lines()
            .iter()
            .map(|(time, text)| {
                format!(
                    "[{:02}:{:05.2}] {text}\n",
                    (time / 60.0) as u32,
                    time % 60.0
                )
            })
            .collect()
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

/// Como [`find`], y la pone en hora con esta copia de la canción.
pub fn find_for(track: &Track) -> Result<Option<Lyrics>, String> {
    let mut lyrics = find(&track.artist, &track.title, track.duration_secs.into())?;
    if let Some(l) = lyrics.as_mut().filter(|l| !l.synced.is_empty()) {
        l.offset = offset(track);
    }
    Ok(lyrics)
}

/// El silencio del principio más lo que se haya corregido a mano.
fn offset(track: &Track) -> f64 {
    let Ok(store) = Store::open() else { return 0.0 };
    let silence = if track.is_local() {
        known_silence(&store, &track.stream_url)
    } else {
        Default::default()
    };
    silence + manual_offset(&store, &track.id)
}

fn manual_key(id: &str) -> String {
    format!("desfase:{id}")
}

pub fn manual_offset(store: &Store, id: &str) -> f64 {
    store
        .cached(&manual_key(id), u32::MAX.into())
        .unwrap_or(0.0)
}

/// Guarda la corrección a mano y avisa a la isla del escritorio.
pub fn set_manual_offset(store: &Store, id: &str, seconds: f64) {
    store.cache(&manual_key(id), &seconds);
    if let Some(dir) = env::var_os("XDG_RUNTIME_DIR") {
        let _ = fs::write(std::path::Path::new(&dir).join("menta-letra"), "");
    }
}

fn known_silence(store: &Store, path: &str) -> f64 {
    let size = fs::metadata(path).map_or(0, |m| m.len());
    let key = format!("silencio:{size}:{path}");
    store.cached(&key, u32::MAX.into()).unwrap_or_else(|| {
        let silence = leading_silence(path).unwrap_or(0.0);
        store.cache(&key, &silence);
        silence
    })
}

const RATE: usize = 8000;
/// Los discos ya traen este silencio, y la letra cuenta con él.
const USUAL: f64 = 0.2;

/// Muchas copias empiezan con segundos de silencio que el disco no tiene, y la
/// letra se adelantaría. `mpv` tarda unas décimas en leer el principio.
fn leading_silence(path: &str) -> Option<f64> {
    let output = Command::new("mpv")
        .args([
            "--no-config",
            "--no-video",
            "--no-terminal",
            "--ao=pcm",
            "--ao-pcm-file=/dev/stdout",
            "--ao-pcm-waveheader=no",
            "--audio-format=s16",
            "--audio-channels=mono",
            "--length=15",
        ])
        .arg(format!("--audio-samplerate={RATE}"))
        .arg("--")
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    Some(silence_in(&output.stdout))
}

fn silence_in(pcm: &[u8]) -> f64 {
    let samples = pcm
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes([b[0], b[1]]));
    // Un principio flojito no es silencio: el umbral es casi cero.
    let silence = samples
        .into_iter()
        .position(|s| s.unsigned_abs() > 10)
        .map_or(0.0, |i| i as f64 / RATE as f64);
    if silence > 0.5 { silence - USUAL } else { 0.0 }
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
    fn shifts_the_whole_song() {
        let l = Lyrics {
            synced: "[00:58.50]Hola\n[00:01]Antes".into(),
            offset: 3.0,
            ..Lyrics::default()
        };
        assert_eq!(l.to_lrc(), "[00:04.00] Antes\n[01:01.50] Hola\n");
        let early = Lyrics { offset: -2.0, ..l };
        assert_eq!(early.lines()[0].0, 0.0);
    }

    #[test]
    fn measures_only_real_silence() {
        let song = |quiet: usize| -> Vec<u8> {
            let samples = [vec![3i16; quiet], vec![900; 100]].concat();
            samples.iter().flat_map(|s| s.to_le_bytes()).collect()
        };
        assert_eq!(silence_in(&song(3 * RATE)), 3.0 - USUAL);
        assert_eq!(silence_in(&song(RATE / 4)), 0.0);
        assert_eq!(silence_in(&[]), 0.0);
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
