//! Un solo proceso de `mpv` sin vídeo, controlado por un socket.
//!
//! El socket es la entrada estándar de `mpv`: no deja archivos en disco y, si
//! Menta se cierra por lo que sea, `mpv` se cierra con ella.
use std::{
    io::{self, BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Child, Command, Stdio},
};

use serde_json::{Value, json};

use crate::Track;

#[derive(Debug, PartialEq)]
pub enum Event {
    /// Empieza la canción que ocupa esa posición de la cola.
    Started(usize),
    Paused(bool),
    /// La canción actual no se pudo reproducir; `mpv` pasa a la siguiente.
    Failed,
}

pub struct Player {
    mpv: Child,
    socket: UnixStream,
}

impl Player {
    /// Arranca `mpv`. `silent` no usa la tarjeta de sonido (para medir y probar).
    /// Los eventos se leen con [`Events`]; se acaban cuando `mpv` se cierra.
    pub fn start(silent: bool) -> io::Result<(Player, Events)> {
        let (ours, theirs) = UnixStream::pair()?;
        let mut command = Command::new("mpv");
        command
            .args([
                "--input-ipc-client=fd://0",
                "--idle=once",
                "--no-video",
                "--no-terminal",
                "--ytdl=no",
                "--keep-open=no",
                "--save-position-on-quit=no",
                "--resume-playback=no",
                "--demuxer-max-bytes=4MiB",
                "--demuxer-max-back-bytes=1MiB",
            ])
            .stdin(Stdio::from(OwnedFd::from(theirs)))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if silent {
            command.arg("--ao=null");
        }
        let mpv = command.spawn()?;
        let events = Events(BufReader::new(ours.try_clone()?));
        let mut player = Player { mpv, socket: ours };
        player.send(json!(["observe_property", 1, "playlist-pos"]))?;
        player.send(json!(["observe_property", 2, "pause"]))?;
        Ok((player, events))
    }

    fn send(&mut self, command: Value) -> io::Result<()> {
        writeln!(self.socket, "{}", json!({ "command": command }))
    }

    /// Pone la canción al final de la cola y empieza si no sonaba nada.
    pub fn enqueue(&mut self, track: &Track) -> io::Result<()> {
        self.send(json!(["loadfile", track.stream_url, "append-play"]))
    }

    pub fn toggle_pause(&mut self) -> io::Result<()> {
        self.send(json!(["cycle", "pause"]))
    }

    /// Siguiente canción; en la última, termina.
    pub fn skip(&mut self) -> io::Result<()> {
        self.send(json!(["playlist-next", "force"]))
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.mpv.kill();
        let _ = self.mpv.wait();
    }
}

/// Eventos de `mpv`. Cada lectura duerme hasta que pasa algo: no gasta CPU.
pub struct Events(BufReader<UnixStream>);

impl Iterator for Events {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        let mut line = String::new();
        loop {
            line.clear();
            if self.0.read_line(&mut line).ok()? == 0 {
                return None;
            }
            if let Some(event) = parse(&line) {
                return Some(event);
            }
        }
    }
}

fn parse(line: &str) -> Option<Event> {
    let v: Value = serde_json::from_str(line).ok()?;
    match (v["event"].as_str()?, v["name"].as_str()) {
        // Vale -1 mientras no suena nada.
        ("property-change", Some("playlist-pos")) => v["data"]
            .as_i64()
            .and_then(|n| usize::try_from(n).ok())
            .map(Event::Started),
        ("property-change", Some("pause")) => v["data"].as_bool().map(Event::Paused),
        ("end-file", _) if v["reason"] == "error" => Some(Event::Failed),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_mpv() {
        let pos =
            |n| format!(r#"{{"event":"property-change","id":1,"name":"playlist-pos","data":{n}}}"#);
        assert_eq!(parse(&pos(2)), Some(Event::Started(2)));
        assert_eq!(parse(&pos(-1)), None);
        assert_eq!(
            parse(r#"{"event":"end-file","reason":"error"}"#),
            Some(Event::Failed)
        );
        assert_eq!(parse(r#"{"event":"end-file","reason":"eof"}"#), None);
        assert_eq!(parse(r#"{"request_id":0,"error":"success"}"#), None);
        assert_eq!(parse("basura"), None);
    }
}
