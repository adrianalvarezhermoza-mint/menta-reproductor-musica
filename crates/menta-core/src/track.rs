use serde::{Deserialize, Serialize};

/// Una canción, venga del servicio que venga.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    /// Con el servicio delante: `audius:g6gJq`, `local:/ruta/cancion.mp3`.
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: u32,
    /// Reproducciones en su servicio (no comparables entre servicios).
    pub plays: u64,
    /// ♥ más *reposts*: señal de que le gustó a alguien.
    pub approvals: u64,
    /// Género y etiquetas, en minúsculas.
    pub tags: Vec<String>,
    pub is_remix: bool,
    pub is_ai: bool,
    /// Se puede escuchar entera y sin pagar.
    pub is_playable: bool,
    /// Dirección web o ruta que entiende `mpv`.
    pub stream_url: String,
    /// Vacía si no hay o si va dentro del archivo.
    pub cover_url: String,
}

impl Track {
    pub fn is_local(&self) -> bool {
        self.id.starts_with("local:")
    }

    /// La reconoce por lo que anuncia un reproductor: `file:///…`, una ruta o la
    /// dirección de Audius. Así comparte con la ventana lo guardado de ella.
    pub fn from_source(source: &str) -> Track {
        let path = match source.strip_prefix("file://") {
            Some(encoded) => decode(encoded),
            None => source.to_string(),
        };
        let audius = path
            .strip_prefix("https://api.audius.co/v1/tracks/")
            .and_then(|rest| rest.strip_suffix("/stream"));
        let id = match audius {
            Some(id) => format!("audius:{id}"),
            None if path.starts_with('/') => format!("local:{path}"),
            None => String::new(),
        };
        Track {
            id,
            stream_url: path,
            ..Track::default()
        }
    }
}

/// Deshace los `%C3%BA` de una dirección.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(bytes[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Los textos los escribe cualquiera: se quitan los caracteres de control para
/// que un título no pueda mandar órdenes a la terminal.
pub(crate) fn clean(text: &str) -> String {
    let safe: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    safe.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_a_song_by_its_source() {
        let local = Track::from_source("file:///home/yo/M%C3%BAsica/100%25%20tuya.mp3");
        assert_eq!(local.id, "local:/home/yo/Música/100% tuya.mp3");
        assert_eq!(local.stream_url, "/home/yo/Música/100% tuya.mp3");
        let web = Track::from_source("https://api.audius.co/v1/tracks/g6gJq/stream");
        assert_eq!(web.id, "audius:g6gJq");
        assert_eq!(Track::from_source("").id, "");
    }

    #[test]
    fn strips_terminal_escapes() {
        assert_eq!(clean("hola\u{1b}[2J\n mundo"), "hola [2J mundo");
    }
}
