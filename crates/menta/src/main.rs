//! Paso 1: busca un género en Audius y reproduce sus rarezas.
use std::{env, io, process::ExitCode, sync::mpsc, thread};

use menta_core::{
    Track, audius, filters,
    player::{Event, Player},
};

const USAGE: &str = "\
Uso: menta [opciones] GÉNERO

  menta vaporwave
  menta --max 200 italo disco

Opciones:
  --lista        muestra las canciones sin reproducirlas
  --max N        máximo de reproducciones para ser «poco conocida» (1000)
  -n N           cuántas canciones (12)
  --sin-sonido   reproduce sin usar la tarjeta de sonido (para medir)

Mientras suena, escribe y pulsa Intro:
  (nada) siguiente · p pausa · q salir";

#[derive(Debug, PartialEq)]
struct Options {
    genre: String,
    max_plays: u64,
    count: usize,
    list_only: bool,
    silent: bool,
}

/// `Ok(None)` si solo se pide la ayuda.
fn parse_args(args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut o = Options {
        genre: String::new(),
        max_plays: 1000,
        count: 12,
        list_only: false,
        silent: false,
    };
    let mut words = Vec::new();
    let mut args = args;
    while let Some(arg) = args.next() {
        let mut number = || {
            args.next()
                .and_then(|v| v.parse::<u32>().ok())
                .ok_or(format!("{arg} necesita un número"))
        };
        match arg.as_str() {
            "-h" | "--help" | "--ayuda" => return Ok(None),
            "--lista" => o.list_only = true,
            "--sin-sonido" => o.silent = true,
            "--max" => o.max_plays = number()?.into(),
            "-n" => o.count = number()? as usize,
            _ if arg.starts_with('-') => return Err(format!("opción desconocida: {arg}")),
            _ => words.push(arg),
        }
    }
    o.genre = words.join(" ");
    if o.genre.trim().is_empty() {
        Err("falta el género".into())
    } else {
        Ok(Some(o))
    }
}

fn describe(i: usize, t: &Track) -> String {
    format!(
        "{:>2}. {} — {}  [{}:{:02} · {} reprod. · {} ♥]",
        i + 1,
        t.artist,
        t.title,
        t.duration_secs / 60,
        t.duration_secs % 60,
        t.plays,
        t.approvals
    )
}

enum Message {
    Player(Event),
    Finished,
    Key(String),
}

fn play(tracks: &[Track], silent: bool) -> io::Result<()> {
    let (mut player, events) = Player::start(silent)?;
    for t in tracks {
        player.enqueue(t)?;
    }

    let (tx, rx) = mpsc::channel();
    let keys = tx.clone();
    thread::spawn(move || {
        for event in events {
            let _ = tx.send(Message::Player(event));
        }
        let _ = tx.send(Message::Finished);
    });
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(Result::ok) {
            let _ = keys.send(Message::Key(line));
        }
    });

    let mut paused = false;
    for message in rx {
        match message {
            Message::Player(Event::Started(i)) => {
                if let Some(t) = tracks.get(i) {
                    println!("♪ {}", describe(i, t));
                }
            }
            Message::Player(Event::Paused(now)) => {
                if now != paused {
                    println!("{}", if now { "‖ pausa" } else { "▶ sigue" });
                }
                paused = now;
            }
            Message::Player(Event::Failed) => {
                println!("✗ no se pudo reproducir; paso a la siguiente")
            }
            Message::Finished => break,
            // Si mpv se está cerrando, el envío falla y llega `Finished`.
            Message::Key(key) => match key.trim() {
                "" => drop(player.skip()),
                "p" => drop(player.toggle_pause()),
                "q" => break,
                _ => println!("Intro: siguiente · p: pausa · q: salir"),
            },
        }
    }
    Ok(())
}

fn run(o: Options) -> Result<(), String> {
    println!("Buscando rarezas de «{}»…", o.genre);
    let tracks = filters::select(audius::search(&o.genre)?, &o.genre, o.max_plays, o.count);
    if tracks.is_empty() {
        return Err("nada con esos filtros; prueba otro género o sube --max".into());
    }
    if o.list_only {
        for (i, t) in tracks.iter().enumerate() {
            println!("{}", describe(i, t));
        }
        return Ok(());
    }
    println!(
        "{} canciones. Intro: siguiente · p: pausa · q: salir",
        tracks.len()
    );
    play(&tracks, o.silent).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => "falta mpv: sudo apt install mpv".into(),
        _ => format!("fallo de mpv: {e}"),
    })
}

fn main() -> ExitCode {
    let result = match parse_args(env::args().skip(1)) {
        Ok(Some(options)) => run(options),
        Ok(None) => {
            println!("{USAGE}");
            Ok(())
        }
        Err(e) => Err(format!("{e}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("menta: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Option<Options>, String> {
        parse_args(line.split_whitespace().map(String::from))
    }

    #[test]
    fn genre_can_have_several_words() {
        let o = args("--max 200 italo disco -n 5 --lista").unwrap().unwrap();
        assert_eq!(
            (o.genre.as_str(), o.max_plays, o.count, o.list_only),
            ("italo disco", 200, 5, true)
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(args("").is_err());
        assert!(args("--max muchas jazz").is_err());
        assert!(args("--nada jazz").is_err());
        assert_eq!(args("--ayuda"), Ok(None));
    }
}
