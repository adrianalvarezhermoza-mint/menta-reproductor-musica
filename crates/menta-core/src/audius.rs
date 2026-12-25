//! Audius: canciones completas de artistas independientes, sin clave.
use std::{thread, time::Duration};

use serde::Deserialize;

use crate::Track;

const API: &str = "https://api.audius.co/v1";
const PAGE: usize = 100;

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    data: Option<Vec<ApiTrack>>,
}

#[derive(Deserialize)]
struct ApiTrack {
    id: String,
    title: Option<String>,
    genre: Option<String>,
    tags: Option<String>,
    duration: Option<u32>,
    play_count: Option<u64>,
    favorite_count: Option<u64>,
    repost_count: Option<u64>,
    is_streamable: Option<bool>,
    is_stream_gated: Option<bool>,
    is_available: Option<bool>,
    is_delete: Option<bool>,
    is_ai_generated: Option<bool>,
    is_ai_labeled: Option<bool>,
    remix_of: Option<serde_json::Value>,
    user: Option<ApiUser>,
}

#[derive(Deserialize)]
struct ApiUser {
    name: Option<String>,
}

/// Los textos los escribe cualquiera: se quitan los caracteres de control para
/// que un título no pueda mandar órdenes a la terminal.
fn clean(text: Option<String>) -> String {
    let text = text.unwrap_or_default();
    let safe: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    safe.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl From<ApiTrack> for Track {
    fn from(t: ApiTrack) -> Self {
        let tags = t.tags.unwrap_or_default();
        Track {
            is_playable: t.is_streamable.unwrap_or(false)
                && t.is_available.unwrap_or(true)
                && !t.is_stream_gated.unwrap_or(false)
                && !t.is_delete.unwrap_or(false),
            is_ai: t.is_ai_generated.unwrap_or(false) || t.is_ai_labeled.unwrap_or(false),
            // Si no es un remix, Audius manda la lista vacía, no `null`.
            is_remix: t
                .remix_of
                .is_some_and(|v| v["tracks"].as_array().is_some_and(|l| !l.is_empty())),
            tags: t
                .genre
                .iter()
                .map(String::as_str)
                .chain(tags.split(','))
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty())
                .collect(),
            title: clean(t.title),
            artist: clean(t.user.and_then(|u| u.name)),
            duration_secs: t.duration.unwrap_or(0),
            plays: t.play_count.unwrap_or(0),
            approvals: t.favorite_count.unwrap_or(0) + t.repost_count.unwrap_or(0),
            // Dirección estable: redirige a una firmada, que sí caduca.
            stream_url: format!("{API}/tracks/{}/stream", t.id),
            id: t.id,
        }
    }
}

fn parse(json: &str) -> Result<Vec<Track>, serde_json::Error> {
    let response: Response = serde_json::from_str(json)?;
    Ok(response
        .data
        .unwrap_or_default()
        .into_iter()
        .map(Track::from)
        .collect())
}

fn page(agent: &ureq::Agent, query: &str, sort: &str, offset: usize) -> Result<Vec<Track>, String> {
    let body = agent
        .get(format!("{API}/tracks/search"))
        .query("query", query)
        .query("sort_method", sort)
        .query("limit", PAGE.to_string())
        .query("offset", offset.to_string())
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| e.to_string())?;
    parse(&body).map_err(|e| format!("respuesta inesperada: {e}"))
}

/// Busca un género: lo más relevante (dos páginas) y lo más reciente.
/// Solo falla si fallan todas las peticiones.
pub fn search(query: &str) -> Result<Vec<Track>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let requests = [("relevant", 0), ("relevant", PAGE), ("recent", 0)];

    let results: Vec<_> = thread::scope(|scope| {
        let running: Vec<_> = requests
            .iter()
            .map(|&(sort, offset)| {
                let agent = &agent;
                scope.spawn(move || page(agent, query, sort, offset))
            })
            .collect();
        running
            .into_iter()
            .map(|t| t.join().unwrap_or_else(|_| Err("fallo interno".into())))
            .collect()
    });

    if results.iter().all(Result::is_err) {
        return Err(format!(
            "Audius no responde: {}",
            results[0].as_ref().unwrap_err()
        ));
    }
    Ok(results.into_iter().flatten().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_track_with_missing_and_null_fields() {
        let json = r#"{"data":[{"id":"g6gJq","title":"Escape","genre":"Electronic","tags":"Vaporwave, retrowave",
            "duration":307,"play_count":463,"favorite_count":34,"repost_count":26,"is_streamable":true,
            "remix_of":null,"user":{"name":"c152","otra_cosa":1}}]}"#;
        let t = &parse(json).unwrap()[0];
        assert_eq!(t.artist, "c152");
        assert_eq!(t.approvals, 60);
        assert_eq!(t.tags, ["electronic", "vaporwave", "retrowave"]);
        assert!(t.is_playable && !t.is_remix && !t.is_ai);
        assert_eq!(t.stream_url, "https://api.audius.co/v1/tracks/g6gJq/stream");
    }

    #[test]
    fn gated_tracks_are_not_playable() {
        let json = r#"{"data":[{"id":"a","is_streamable":true,"is_stream_gated":true}]}"#;
        assert!(!parse(json).unwrap()[0].is_playable);
    }

    #[test]
    fn a_remix_names_its_original() {
        let remix = |tracks| {
            parse(&format!(
                r#"{{"data":[{{"id":"a","remix_of":{{"tracks":{tracks}}}}}]}}"#
            ))
            .unwrap()[0]
                .is_remix
        };
        assert!(!remix("[]"));
        assert!(remix(r#"[{"parent_track_id":"x"}]"#));
    }

    #[test]
    fn strips_terminal_escapes_from_titles() {
        assert_eq!(
            clean(Some("hola\u{1b}[2J\n mundo".into())),
            "hola [2J mundo"
        );
    }

    #[test]
    fn empty_answer_is_an_empty_list() {
        assert!(parse(r#"{"data":null}"#).unwrap().is_empty());
    }
}
