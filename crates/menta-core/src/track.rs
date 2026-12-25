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
    fn strips_terminal_escapes() {
        assert_eq!(clean("hola\u{1b}[2J\n mundo"), "hola [2J mundo");
    }
}
