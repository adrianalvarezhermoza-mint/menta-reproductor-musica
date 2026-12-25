//! Un solo proceso de `mpv` sin vídeo, controlado por un socket.
//!
//! El socket es la entrada estándar de `mpv`: no deja archivos en disco y, si
//! Menta se cierra por lo que sea, `mpv` se cierra con ella. La cola es la lista
//! de `mpv`, así que las teclas multimedia (MPRIS) también la recorren.
use std::{
    io::{self, BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Child, Command, Stdio},
};

use serde_json::{Value, json};

use crate::Track;

const ASK_INDEX: u64 = 1;
const ASK_POSITION: u64 = 2;

#[derive(Debug, PartialEq)]
pub enum Event {
    /// Se abre una canción; hay que preguntar cuál con [`Player::ask_index`].
    Opening,
    /// Respuesta: la canción que ocupa esa posición de la cola.
    Index(usize),
    /// Respuesta a [`Player::ask_position`], en segundos.
    Position(f64),
    /// Duración real de la canción que suena, en segundos.
    Duration(f64),
    Paused(bool),
    /// Suena de nuevo tras abrir o saltar: ya se puede preguntar la posición.
    Restarted,
    Volume(f64),
    /// La canción actual no se pudo reproducir; `mpv` pasa a la siguiente.
    Failed,
    /// No suena nada: se acabó la cola.
    Stopped,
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
                "--idle=yes",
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
        for (id, name) in ["pause", "volume", "duration", "idle-active"]
            .iter()
            .enumerate()
        {
            player.send(json!(["observe_property", id + 1, name]))?;
        }
        Ok((player, events))
    }

    fn send(&mut self, command: Value) -> io::Result<()> {
        writeln!(self.socket, "{}", json!({ "command": command }))
    }

    fn ask(&mut self, property: &str, id: u64) -> io::Result<()> {
        writeln!(
            self.socket,
            "{}",
            json!({ "command": ["get_property", property], "request_id": id })
        )
    }

    /// Cambia la cola entera y empieza por la posición `start`.
    pub fn play(&mut self, tracks: &[Track], start: usize) -> io::Result<()> {
        self.send(json!(["stop"]))?;
        // Recién arrancado, mpv olvida `playlist-play-index` y empieza por aquí.
        self.send(json!(["set_property", "playlist-start", start]))?;
        for track in tracks {
            self.append(track)?;
        }
        self.play_index(start)
    }

    /// Añade al final, sin empezar a sonar.
    pub fn append(&mut self, track: &Track) -> io::Result<()> {
        // El título es lo que ven la barra del escritorio y `playerctl`.
        let title = match track.artist.as_str() {
            "" => track.title.clone(),
            artist => format!("{artist} - {}", track.title),
        };
        self.send(
            json!(["loadfile", track.stream_url, "append", -1, { "force-media-title": title }]),
        )
    }

    /// La abre en pausa; hay que soltarla con [`Player::set_pause`] al recibir
    /// [`Event::Index`]. MPRIS solo se entera de que suena si cambia la pausa.
    pub fn play_index(&mut self, index: usize) -> io::Result<()> {
        self.set_pause(true)?;
        self.send(json!(["playlist-play-index", index]))
    }

    /// Cambia el orden sin cortar la que suena, que es la `current` de `tracks`.
    pub fn reorder(&mut self, tracks: &[Track], current: usize) -> io::Result<()> {
        // Quita todas menos la que suena, que queda la primera.
        self.send(json!(["playlist-clear"]))?;
        for (i, track) in tracks.iter().enumerate() {
            if i != current {
                self.append(track)?;
            }
        }
        // mpv la pone «delante de» esa posición: por eso el +1.
        self.send(json!(["playlist-move", 0, current + 1]))
    }

    pub fn remove(&mut self, index: usize) -> io::Result<()> {
        self.send(json!(["playlist-remove", index]))
    }

    pub fn set_pause(&mut self, paused: bool) -> io::Result<()> {
        self.send(json!(["set_property", "pause", paused]))
    }

    /// Siguiente canción; en la última, termina.
    pub fn skip(&mut self) -> io::Result<()> {
        self.send(json!(["playlist-next", "force"]))
    }

    pub fn previous(&mut self) -> io::Result<()> {
        self.send(json!(["playlist-prev"]))
    }

    pub fn seek(&mut self, seconds: i32) -> io::Result<()> {
        self.send(json!(["seek", seconds]))
    }

    pub fn seek_to(&mut self, seconds: f64) -> io::Result<()> {
        self.send(json!(["seek", seconds.max(0.0), "absolute+exact"]))
    }

    pub fn set_volume(&mut self, volume: f64) -> io::Result<()> {
        self.send(json!(["set_property", "volume", volume.clamp(0.0, 100.0)]))
    }

    pub fn ask_index(&mut self) -> io::Result<()> {
        self.ask("playlist-pos", ASK_INDEX)
    }

    pub fn ask_position(&mut self) -> io::Result<()> {
        self.ask("time-pos", ASK_POSITION)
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
    let data = &v["data"];
    match (v["event"].as_str(), v["name"].as_str()) {
        (None, _) => match v["request_id"].as_u64()? {
            // Vale -1 si no suena nada.
            ASK_INDEX => data
                .as_i64()
                .and_then(|n| usize::try_from(n).ok())
                .map(Event::Index),
            ASK_POSITION => data.as_f64().map(Event::Position),
            _ => None,
        },
        (Some("start-file"), _) => Some(Event::Opening),
        (Some("playback-restart"), _) => Some(Event::Restarted),
        (Some("end-file"), _) if v["reason"] == "error" => Some(Event::Failed),
        (Some("property-change"), Some("pause")) => data.as_bool().map(Event::Paused),
        (Some("property-change"), Some("duration")) => data.as_f64().map(Event::Duration),
        (Some("property-change"), Some("volume")) => data.as_f64().map(Event::Volume),
        (Some("property-change"), Some("idle-active")) if *data == true => Some(Event::Stopped),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_mpv() {
        let property = |name, data| {
            parse(&format!(
                r#"{{"event":"property-change","id":1,"name":"{name}","data":{data}}}"#
            ))
        };
        assert_eq!(property("pause", "true"), Some(Event::Paused(true)));
        assert_eq!(property("volume", "85.0"), Some(Event::Volume(85.0)));
        assert_eq!(property("idle-active", "true"), Some(Event::Stopped));
        assert_eq!(property("idle-active", "false"), None);
        assert_eq!(
            parse(r#"{"event":"start-file","playlist_entry_id":3}"#),
            Some(Event::Opening)
        );
        assert_eq!(
            parse(r#"{"event":"end-file","reason":"error"}"#),
            Some(Event::Failed)
        );
        assert_eq!(parse(r#"{"event":"end-file","reason":"eof"}"#), None);
        assert_eq!(
            parse(r#"{"event":"playback-restart"}"#),
            Some(Event::Restarted)
        );
        assert_eq!(parse("basura"), None);
    }

    #[test]
    fn understands_answers() {
        assert_eq!(
            parse(r#"{"data":2,"request_id":1,"error":"success"}"#),
            Some(Event::Index(2))
        );
        assert_eq!(
            parse(r#"{"data":-1,"request_id":1,"error":"success"}"#),
            None
        );
        assert_eq!(
            parse(r#"{"data":9.5,"request_id":2,"error":"success"}"#),
            Some(Event::Position(9.5))
        );
        assert_eq!(
            parse(r#"{"request_id":2,"error":"property unavailable"}"#),
            None
        );
        assert_eq!(parse(r#"{"request_id":0,"error":"success"}"#), None);
    }

    /// Con mpv de verdad: es él quien fallaba al recibir órdenes arrancando.
    #[test]
    fn the_first_song_is_the_chosen_one() {
        let path = std::env::temp_dir().join(format!("menta-{}.wav", std::process::id()));
        // Dos segundos de silencio: 8000 Hz, un canal, 8 bits.
        let mut wav = b"RIFF\xa4\x3e\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav.extend(b"\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x80\x3e\0\0");
        wav.extend([0x80; 16000]);
        std::fs::write(&path, wav).unwrap();
        let track = Track {
            stream_url: path.to_str().unwrap().into(),
            ..Track::default()
        };

        let (mut player, mut events) = Player::start(true).expect("hace falta mpv");
        player
            .play(&[track.clone(), track.clone(), track], 2)
            .unwrap();
        let mut first = None;
        for event in events.by_ref() {
            match event {
                Event::Opening => player.ask_index().unwrap(),
                Event::Index(i) => {
                    first = Some(i);
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(first, Some(2));

        // Reordenar no la corta, y sigue siendo la que toca.
        let other = Track {
            stream_url: "/no/existe".into(),
            ..Track::default()
        };
        let playing = Track {
            stream_url: path.to_str().unwrap().into(),
            ..Track::default()
        };
        player.reorder(&[other.clone(), playing, other], 1).unwrap();
        player.ask_index().unwrap();
        let index = events.find_map(|e| {
            if let Event::Index(i) = e {
                Some(i)
            } else {
                None
            }
        });
        std::fs::remove_file(path).unwrap();
        assert_eq!(index, Some(1));
    }
}
