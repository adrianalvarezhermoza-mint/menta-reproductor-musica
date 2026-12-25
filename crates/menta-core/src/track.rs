/// Una canción, venga del servicio que venga.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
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
    pub stream_url: String,
}
