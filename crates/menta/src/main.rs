//! Menta en la terminal.
mod app;
mod ui;

use std::{
    env,
    io::{self, Write, stdout},
    process::ExitCode,
    sync::mpsc::{self, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};

use app::{App, Message};
use menta_core::{
    Track, audius, filters, lyrics,
    session::{Session, Update},
    store::Store,
};
use ratatui::{
    DefaultTerminal,
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind},
        execute,
    },
};

const USAGE: &str = "\
Uso: menta [opciones] [GÉNERO]

  menta                abre Menta
  menta vaporwave      la abre buscando ese género y lo reproduce
  menta --lista dub    solo escribe las canciones, sin abrirla
  menta --letra ARTISTA TÍTULO SEGUNDOS [ARCHIVO O DIRECCIÓN]
                       escribe la letra sincronizada (la usa la isla)

Opciones:
  --sin-sonido   no usa la tarjeta de sonido (para medir)";

const TICK: Duration = Duration::from_secs(1);

#[derive(Debug, PartialEq)]
struct Options {
    genre: String,
    list_only: bool,
    silent: bool,
}

/// `Ok(None)` si solo se pide la ayuda.
fn parse_args(args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let (mut list_only, mut silent, mut words) = (false, false, Vec::new());
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" | "--ayuda" => return Ok(None),
            "--lista" => list_only = true,
            "--sin-sonido" => silent = true,
            _ if arg.starts_with('-') => return Err(format!("opción desconocida: {arg}")),
            _ => words.push(arg),
        }
    }
    let genre = words.join(" ").trim().to_string();
    if list_only && genre.is_empty() {
        return Err("--lista necesita un género".into());
    }
    Ok(Some(Options {
        genre,
        list_only,
        silent,
    }))
}

fn list(genre: &str, store: &Store) -> Result<(), String> {
    let known = store.known().map_err(|e| e.to_string())?;
    for t in filters::select(
        audius::search(genre)?,
        genre,
        filters::MAX_PLAYS,
        30,
        &known,
    ) {
        // Falla si quien lee se va antes (`| head`): no es un error.
        if writeln!(
            stdout(),
            "{} — {}  [{} escuchas]",
            t.artist,
            t.title,
            t.plays
        )
        .is_err()
        {
            break;
        }
    }
    Ok(())
}

/// Lee teclado y ratón en su propio hilo, dormido hasta que pasa algo.
fn read_input(tx: Sender<Message>) {
    while let Ok(event) = event::read() {
        let message = match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => Message::Key(key),
            Event::Mouse(mouse) => Message::Mouse(mouse),
            Event::Resize(..) => Message::Redraw,
            _ => continue,
        };
        if tx.send(message).is_err() {
            break;
        }
    }
}

fn run(terminal: &mut DefaultTerminal, options: Options, store: Store) -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    let updates = tx.clone();
    let notify = move |update: Update| drop(updates.send(Message::Session(update)));
    let mut app = App::new(Session::new(store, options.silent, notify));
    thread::spawn(move || read_input(tx));
    if !options.genre.is_empty() {
        app.session.search(&options.genre, true);
    }

    let mut next_tick = Instant::now() + TICK;
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;
        // Sin música sonando no hay reloj: Menta duerme del todo.
        let message = if app.session.is_playing() {
            rx.recv_timeout(next_tick.saturating_duration_since(Instant::now()))
        } else {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match message {
            Ok(message) => app.handle(message),
            Err(RecvTimeoutError::Timeout) => {
                app.session.tick();
                next_tick = Instant::now() + TICK;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
        // Lo que haya llegado junto se dibuja de una vez.
        while let Ok(message) = rx.try_recv() {
            app.handle(message);
        }
    }
    Ok(())
}

fn start(options: Options) -> Result<(), String> {
    let store = Store::open()?;
    if options.list_only {
        return list(&options.genre, &store);
    }
    let mut terminal = ratatui::init();
    let _ = execute!(stdout(), EnableMouseCapture);
    let result = run(&mut terminal, options, store);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    result.map_err(|e| e.to_string())
}

/// Para la isla de Waybar: sin letra sincronizada, no escribe nada y falla.
fn print_lyrics(args: &[String]) -> ExitCode {
    let (artist, title, seconds, source) = match args {
        [artist, title, seconds] => (artist, title, seconds, ""),
        [artist, title, seconds, source] => (artist, title, seconds, source.as_str()),
        _ => {
            eprintln!("menta: uso: menta --letra ARTISTA TÍTULO SEGUNDOS [ARCHIVO O DIRECCIÓN]");
            return ExitCode::FAILURE;
        }
    };
    let track = Track {
        artist: artist.clone(),
        title: title.clone(),
        duration_secs: seconds.parse().unwrap_or(0),
        ..Track::from_source(source)
    };
    match lyrics::find_for(&track) {
        Ok(Some(found)) if !found.synced.is_empty() => {
            let _ = write!(stdout(), "{}", found.to_lrc());
            ExitCode::SUCCESS
        }
        Ok(_) => ExitCode::from(2),
        Err(e) => {
            eprintln!("menta: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--letra") {
        return print_lyrics(&args[1..]);
    }
    let result = match parse_args(args.into_iter()) {
        Ok(Some(options)) => start(options),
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
        let o = args("--lista italo disco").unwrap().unwrap();
        assert_eq!(
            (o.genre.as_str(), o.list_only, o.silent),
            ("italo disco", true, false)
        );
        assert_eq!(args("").unwrap().unwrap().genre, "");
    }

    #[test]
    fn rejects_bad_input() {
        assert!(args("--lista").is_err());
        assert!(args("--nada jazz").is_err());
        assert_eq!(args("--ayuda"), Ok(None));
    }
}
