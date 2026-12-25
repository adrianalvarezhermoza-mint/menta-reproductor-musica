//! Estado de la terminal y qué hace cada tecla. No dibuja: eso es `ui.rs`.
use std::{
    collections::HashSet,
    io,
    sync::mpsc::Sender,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use menta_core::{
    Track, audius, filters, local,
    player::{Event, Player},
    store::Store,
};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    layout::{Position, Rect},
    widgets::TableState,
};

const RESULTS: usize = 30;
/// Segundos sonando para darla por escuchada y no volver a proponerla.
const HEARD_AFTER: f64 = 10.0;
/// Botón del Caos: un género al azar.
const CHAOS: [&str; 20] = [
    "vaporwave",
    "future funk",
    "italo disco",
    "nu disco",
    "synthwave",
    "dream pop",
    "shoegaze",
    "bossa nova",
    "dub",
    "jungle",
    "krautrock",
    "trip hop",
    "ambient",
    "city pop",
    "jazz fusion",
    "post punk",
    "afrobeat",
    "cumbia",
    "math rock",
    "idm",
];

pub enum Message {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Redraw,
    Player(Event),
    PlayerClosed,
    Found {
        search: u32,
        genre: String,
        autoplay: bool,
        result: Result<Vec<Track>, String>,
    },
    Local(Vec<Track>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Discover,
    Queue,
    Likes,
    Local,
}

pub const TABS: [(Tab, &str); 4] = [
    (Tab::Discover, "Descubrir"),
    (Tab::Queue, "Cola"),
    (Tab::Likes, "Me gusta"),
    (Tab::Local, "Mi música"),
];

#[derive(Default, PartialEq)]
pub enum LocalState {
    #[default]
    Unread,
    Reading,
    Ready,
}

/// Dónde quedó cada cosa al dibujar, para saber qué se pulsa con el ratón.
#[derive(Default)]
pub struct Areas {
    pub tabs: [Rect; 4],
    pub rows: Rect,
    pub progress: Rect,
}

pub struct App {
    pub tab: Tab,
    pub tables: [TableState; 4],
    pub discover: Vec<Track>,
    pub queue: Vec<Track>,
    pub likes: Vec<Track>,
    pub liked: HashSet<String>,
    pub local: Vec<Track>,
    pub local_state: LocalState,
    pub local_filter: String,
    /// Texto que se está escribiendo tras pulsar `/`.
    pub input: Option<String>,
    pub genre: String,
    pub is_searching: bool,
    /// Posición en la cola de lo que suena.
    pub current: Option<usize>,
    pub is_paused: bool,
    pub position: f64,
    /// Segundos que dura lo que suena.
    pub duration: f64,
    pub volume: f64,
    pub notice: String,
    pub areas: Areas,
    pub should_quit: bool,
    is_heard: bool,
    search: u32,
    silent: bool,
    player: Option<Player>,
    store: Store,
    tx: Sender<Message>,
}

impl App {
    pub fn new(store: Store, tx: Sender<Message>, silent: bool) -> App {
        let mut app = App {
            tab: Tab::Discover,
            tables: Default::default(),
            discover: Vec::new(),
            queue: Vec::new(),
            likes: Vec::new(),
            liked: HashSet::new(),
            local: Vec::new(),
            local_state: LocalState::default(),
            local_filter: String::new(),
            input: None,
            genre: String::new(),
            is_searching: false,
            current: None,
            is_paused: false,
            position: 0.0,
            duration: 0.0,
            volume: 100.0,
            notice: String::new(),
            areas: Areas::default(),
            should_quit: false,
            is_heard: false,
            search: 0,
            silent,
            player: None,
            store,
            tx,
        };
        app.load_likes();
        app
    }

    pub fn is_playing(&self) -> bool {
        self.current.is_some() && !self.is_paused
    }

    pub fn playing(&self) -> Option<&Track> {
        self.queue.get(self.current?)
    }

    /// Las canciones de la pestaña abierta, ya filtradas.
    pub fn visible(&self) -> Vec<&Track> {
        match self.tab {
            Tab::Discover => self.discover.iter().collect(),
            Tab::Queue => self.queue.iter().collect(),
            Tab::Likes => self.likes.iter().collect(),
            Tab::Local => {
                let wanted = self.local_filter.to_lowercase();
                self.local
                    .iter()
                    .filter(|t| {
                        format!("{} {}", t.artist, t.title)
                            .to_lowercase()
                            .contains(&wanted)
                    })
                    .collect()
            }
        }
    }

    pub fn table(&mut self) -> &mut TableState {
        &mut self.tables[self.tab as usize]
    }

    fn selected(&self) -> Option<usize> {
        self.tables[self.tab as usize]
            .selected()
            .filter(|&i| i < self.visible().len())
    }

    // --- mensajes -----------------------------------------------------------

    pub fn handle(&mut self, message: Message) {
        match message {
            Message::Key(key) => self.key(key),
            Message::Mouse(mouse) => self.mouse(mouse),
            Message::Redraw => {}
            Message::Player(event) => self.player_event(event),
            Message::PlayerClosed => {
                self.player = None;
                self.current = None;
                self.notice = "mpv se ha cerrado".into();
            }
            // Una búsqueda anterior que llega tarde no cuenta.
            Message::Found { search, .. } if search != self.search => {}
            Message::Found {
                genre,
                autoplay,
                result,
                ..
            } => self.found(genre, autoplay, result),
            Message::Local(tracks) => {
                self.local = tracks;
                self.local_state = LocalState::Ready;
                self.tables[Tab::Local as usize].select(Some(0));
            }
        }
    }

    /// Una vez por segundo mientras suena.
    pub fn tick(&mut self) {
        self.control(Player::ask_position);
    }

    fn found(&mut self, genre: String, autoplay: bool, result: Result<Vec<Track>, String>) {
        self.is_searching = false;
        match result {
            Err(e) => self.notice = e,
            Ok(tracks) if tracks.is_empty() => {
                self.notice = format!("Nada nuevo de «{genre}». Prueba otro género.");
            }
            Ok(tracks) => {
                self.notice = format!("{} rarezas de «{genre}»", tracks.len());
                self.discover = tracks;
                self.genre = genre;
                self.tables[Tab::Discover as usize].select(Some(0));
                if autoplay {
                    self.play(self.discover.clone(), 0);
                }
            }
        }
    }

    fn player_event(&mut self, event: Event) {
        match event {
            Event::Opening => self.control(Player::ask_index),
            Event::Index(i) => {
                self.current = (i < self.queue.len()).then_some(i);
                self.position = 0.0;
                self.duration = self.playing().map_or(0.0, |t| t.duration_secs.into());
                self.is_heard = false;
                self.control(|p| p.set_pause(false));
            }
            Event::Position(seconds) => {
                self.position = seconds;
                if seconds >= HEARD_AFTER && !self.is_heard {
                    self.is_heard = true;
                    if let Some(track) = self.playing().filter(|t| !t.is_local())
                        && let Err(e) = self.store.mark_heard(track)
                    {
                        self.notice = format!("No pude guardar el historial: {e}");
                    }
                }
            }
            Event::Duration(seconds) => self.duration = seconds,
            Event::Paused(paused) => self.is_paused = paused,
            Event::Volume(volume) => self.volume = volume,
            Event::Failed => {
                self.notice = "Una canción no se pudo reproducir; paso a la siguiente".into()
            }
            Event::Stopped => {
                self.current = None;
                self.position = 0.0;
            }
        }
    }

    // --- teclado y ratón ----------------------------------------------------

    fn key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit |= key.code == KeyCode::Char('c');
            return;
        }
        // Alt+letra es del escritorio, no de Menta.
        if key.modifiers.contains(KeyModifiers::ALT) {
            return;
        }
        if self.input.is_some() {
            return self.type_key(key.code);
        }
        self.notice.clear();
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('/') => self.open_input(),
            KeyCode::Char('c') => self.chaos(),
            KeyCode::Char(n @ '1'..='4') => self.open(TABS[n as usize - '1' as usize].0),
            KeyCode::Tab => self.open(TABS[(self.tab as usize + 1) % 4].0),
            KeyCode::BackTab => self.open(TABS[(self.tab as usize + 3) % 4].0),
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home => self.move_by(isize::MIN),
            KeyCode::End => self.move_by(isize::MAX),
            KeyCode::Enter => self.play_selected(),
            KeyCode::Char('a') => self.enqueue_selected(),
            KeyCode::Char('x') if self.tab == Tab::Queue => self.remove_selected(),
            KeyCode::Char(' ') => {
                let paused = !self.is_paused;
                self.control(|p| p.set_pause(paused));
            }
            KeyCode::Char('n') => self.control(Player::skip),
            KeyCode::Char('p') => self.control(Player::previous),
            KeyCode::Left => self.seek(-10),
            KeyCode::Right => self.seek(10),
            KeyCode::Char('+') => self.change_volume(5.0),
            KeyCode::Char('-') => self.change_volume(-5.0),
            KeyCode::Char('m') => self.toggle_like(self.playing().cloned()),
            KeyCode::Char('M') => {
                let track = self.selected().map(|i| self.visible()[i].clone());
                self.toggle_like(track);
            }
            KeyCode::Esc if self.tab == Tab::Local => self.local_filter.clear(),
            _ => {}
        }
    }

    fn open_input(&mut self) {
        if self.tab == Tab::Local {
            self.local_filter.clear();
        } else {
            self.tab = Tab::Discover;
        }
        self.input = Some(String::new());
    }

    fn type_key(&mut self, code: KeyCode) {
        let Some(input) = &mut self.input else { return };
        match code {
            KeyCode::Char(c) => input.push(c),
            KeyCode::Backspace => drop(input.pop()),
            KeyCode::Esc => {
                self.input = None;
                self.local_filter.clear();
                return;
            }
            KeyCode::Enter => {
                let text = self.input.take().unwrap_or_default();
                if self.tab == Tab::Discover && !text.trim().is_empty() {
                    self.search(text.trim().to_string(), false);
                }
                return;
            }
            _ => return,
        }
        // «Mi música» se filtra según se escribe.
        if self.tab == Tab::Local {
            self.local_filter = input.clone();
            self.table().select(Some(0));
        }
    }

    fn mouse(&mut self, mouse: MouseEvent) {
        let at = Position::new(mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::ScrollUp => self.move_by(-3),
            MouseEventKind::ScrollDown => self.move_by(3),
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(i) = self.areas.tabs.iter().position(|area| area.contains(at)) {
                    self.open(TABS[i].0);
                } else if self.areas.rows.contains(at) {
                    let row = self.table().offset() + usize::from(at.y - self.areas.rows.y);
                    // El segundo clic en la misma fila la reproduce.
                    if self.selected() == Some(row) {
                        self.play_selected();
                    } else if row < self.visible().len() {
                        self.table().select(Some(row));
                    }
                } else if self.areas.progress.contains(at) {
                    let bar = self.areas.progress;
                    let part = f64::from(at.x - bar.x) / f64::from(bar.width.max(1));
                    self.seek((part * self.duration - self.position) as i32);
                }
            }
            _ => {}
        }
    }

    pub fn open(&mut self, tab: Tab) {
        self.tab = tab;
        self.input = None;
        if tab == Tab::Local && self.local_state == LocalState::Unread {
            self.local_state = LocalState::Reading;
            let tx = self.tx.clone();
            thread::spawn(move || {
                let tracks = local::default_dir()
                    .map(|dir| local::scan(&dir))
                    .unwrap_or_default();
                let _ = tx.send(Message::Local(tracks));
            });
        }
        if self.selected().is_none() {
            self.table().select(Some(0));
        }
    }

    fn move_by(&mut self, step: isize) {
        let last = self.visible().len().saturating_sub(1);
        let now = self.selected().unwrap_or(0);
        self.table()
            .select(Some(now.saturating_add_signed(step).min(last)));
    }

    // --- acciones -----------------------------------------------------------

    pub fn search(&mut self, genre: String, autoplay: bool) {
        self.search += 1;
        self.is_searching = true;
        self.tab = Tab::Discover;
        self.genre = genre.clone();
        let known = self.store.known().unwrap_or_default();
        let (tx, search) = (self.tx.clone(), self.search);
        thread::spawn(move || {
            let result = audius::search(&genre)
                .map(|found| filters::select(found, &genre, filters::MAX_PLAYS, RESULTS, &known));
            let _ = tx.send(Message::Found {
                search,
                genre,
                autoplay,
                result,
            });
        });
    }

    fn chaos(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        self.search(CHAOS[now as usize / 1000 % CHAOS.len()].into(), true);
    }

    /// Da una orden a `mpv`, si está en marcha.
    fn control(&mut self, order: impl FnOnce(&mut Player) -> io::Result<()>) {
        // Si falla es que se está cerrando: llegará `PlayerClosed`.
        if let Some(player) = &mut self.player {
            let _ = order(player);
        }
    }

    /// `mpv` solo se arranca cuando hace falta por primera vez.
    fn ensure_player(&mut self) -> bool {
        if self.player.is_some() {
            return true;
        }
        match Player::start(self.silent) {
            Ok((player, events)) => {
                let tx = self.tx.clone();
                thread::spawn(move || {
                    for event in events {
                        let _ = tx.send(Message::Player(event));
                    }
                    let _ = tx.send(Message::PlayerClosed);
                });
                self.player = Some(player);
                true
            }
            Err(e) => {
                self.notice = match e.kind() {
                    io::ErrorKind::NotFound => "Falta mpv: sudo apt install mpv".into(),
                    _ => format!("No pude arrancar mpv: {e}"),
                };
                false
            }
        }
    }

    fn play(&mut self, tracks: Vec<Track>, start: usize) {
        if !self.ensure_player() {
            return;
        }
        self.control(|p| p.play(&tracks, start));
        self.queue = tracks;
        self.tables[Tab::Queue as usize].select(Some(start));
    }

    /// Intro: suena esta y detrás el resto de la lista.
    fn play_selected(&mut self) {
        let Some(i) = self.selected() else { return };
        if self.tab == Tab::Queue {
            self.control(|p| p.play_index(i));
        } else {
            let tracks = self.visible().into_iter().cloned().collect();
            self.play(tracks, i);
        }
    }

    fn enqueue_selected(&mut self) {
        let Some(i) = self.selected().filter(|_| self.tab != Tab::Queue) else {
            return;
        };
        let track = self.visible()[i].clone();
        if !self.ensure_player() {
            return;
        }
        self.control(|p| p.append(&track));
        self.notice = format!("A la cola: {}", track.title);
        self.queue.push(track);
        if self.current.is_none() {
            let last = self.queue.len() - 1;
            self.control(|p| p.play_index(last));
        }
    }

    fn remove_selected(&mut self) {
        let Some(i) = self.selected() else { return };
        self.control(|p| p.remove(i));
        self.queue.remove(i);
        // Si era la que sonaba, mpv abre la siguiente y avisa él mismo.
        if let Some(current) = self.current.filter(|&c| i < c) {
            self.current = Some(current - 1);
        }
        self.move_by(0);
    }

    fn seek(&mut self, seconds: i32) {
        self.control(|p| p.seek(seconds));
        self.control(Player::ask_position);
    }

    fn change_volume(&mut self, step: f64) {
        let volume = self.volume + step;
        self.control(|p| p.set_volume(volume));
    }

    fn load_likes(&mut self) {
        match self.store.likes() {
            Ok(likes) => {
                self.liked = likes.iter().map(|t| t.id.clone()).collect();
                self.likes = likes;
            }
            Err(e) => self.notice = format!("No pude leer tus «me gusta»: {e}"),
        }
    }

    fn toggle_like(&mut self, track: Option<Track>) {
        let Some(track) = track else { return };
        match self.store.toggle_like(&track) {
            Ok(true) => self.notice = format!("<3 {}", track.title),
            Ok(false) => self.notice = format!("Quitada de «Me gusta»: {}", track.title),
            Err(e) => self.notice = format!("No pude guardarlo: {e}"),
        }
        self.load_likes();
    }
}

#[cfg(test)]
pub mod tests {
    use std::sync::mpsc::{Receiver, channel};

    use super::*;

    pub fn track(id: &str, title: &str) -> Track {
        Track {
            id: id.into(),
            title: title.into(),
            artist: "Artista".into(),
            duration_secs: 200,
            ..Track::default()
        }
    }

    pub fn app() -> (App, Receiver<Message>) {
        let (tx, rx) = channel();
        (App::new(Store::in_memory().unwrap(), tx, true), rx)
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            let code = if c == '\n' {
                KeyCode::Enter
            } else {
                KeyCode::Char(c)
            };
            app.handle(Message::Key(KeyEvent::from(code)));
        }
    }

    #[test]
    fn local_music_filters_while_typing() {
        let (mut app, _rx) = app();
        app.local_state = LocalState::Ready;
        app.handle(Message::Local(vec![track("a", "Café"), track("b", "Luna")]));
        press(&mut app, "4/LUN");
        assert_eq!(app.visible().len(), 1);
        // Escribir «q» no cierra el programa.
        press(&mut app, "q\n");
        assert!(!app.should_quit && app.visible().is_empty());
        app.handle(Message::Key(KeyEvent::from(KeyCode::Esc)));
        assert_eq!(app.visible().len(), 2);
    }

    #[test]
    fn late_searches_are_ignored() {
        let (mut app, _rx) = app();
        app.search = 2;
        let found = |search| Message::Found {
            search,
            genre: "x".into(),
            autoplay: false,
            result: Ok(vec![track("a", "A")]),
        };
        app.handle(found(1));
        assert!(app.discover.is_empty());
        app.handle(found(2));
        assert_eq!(app.discover.len(), 1);
    }

    #[test]
    fn likes_the_selected_track_and_shows_it() {
        let (mut app, _rx) = app();
        app.discover = vec![track("a", "A"), track("b", "B")];
        app.open(Tab::Discover);
        press(&mut app, "jM3");
        assert_eq!(app.visible()[0].id, "b");
        press(&mut app, "M");
        assert!(app.visible().is_empty() && app.liked.is_empty());
    }

    #[test]
    fn counts_as_heard_after_ten_seconds_but_not_local_files() {
        let (mut app, _rx) = app();
        app.queue = vec![track("audius:a", "A"), track("local:/b", "B")];
        for i in 0..2 {
            app.handle(Message::Player(Event::Index(i)));
            app.handle(Message::Player(Event::Position(9.0)));
            assert_eq!(app.store.known().unwrap().len(), i);
            app.handle(Message::Player(Event::Position(10.0)));
        }
        assert_eq!(
            app.store.known().unwrap(),
            HashSet::from(["audius:a".to_string()])
        );
    }

    #[test]
    fn removing_from_the_queue_keeps_track_of_what_plays() {
        let (mut app, _rx) = app();
        app.queue = vec![track("a", "A"), track("b", "B"), track("c", "C")];
        app.current = Some(2);
        app.open(Tab::Queue);
        press(&mut app, "x");
        assert_eq!(app.playing().unwrap().id, "c");
    }
}
