//! Lo que pasa en Menta mientras está abierta: listas, cola y reproducción.
//! Lo comparten la terminal y la ventana; cada una solo dibuja y traduce teclas.
use std::{
    collections::HashSet,
    io,
    sync::Arc,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    Track, audius, filters, local,
    player::{Event, Player},
    store::Store,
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

/// Noticias de los hilos de trabajo. La interfaz las recibe en su propio hilo y
/// se las pasa a [`Session::update`].
pub enum Update {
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

/// Qué lista ha cambiado entera, por si la interfaz quiere volver arriba.
#[derive(Debug, PartialEq)]
pub enum Changed {
    Nothing,
    Discover,
    Local,
}

type Notify = Arc<dyn Fn(Update) + Send + Sync>;

pub struct Session {
    pub discover: Vec<Track>,
    pub queue: Vec<Track>,
    pub likes: Vec<Track>,
    pub liked: HashSet<String>,
    pub local: Vec<Track>,
    pub local_state: LocalState,
    pub local_filter: String,
    pub genre: String,
    pub is_searching: bool,
    /// Posición en la cola de lo que suena.
    pub current: Option<usize>,
    pub is_paused: bool,
    pub position: f64,
    /// Segundos que dura lo que suena.
    pub duration: f64,
    pub volume: f64,
    /// Último aviso para quien escucha.
    pub notice: String,
    is_heard: bool,
    search: u32,
    silent: bool,
    player: Option<Player>,
    store: Store,
    notify: Notify,
}

impl Session {
    /// `notify` se llama desde otros hilos. `silent` no usa la tarjeta de sonido.
    pub fn new(
        store: Store,
        silent: bool,
        notify: impl Fn(Update) + Send + Sync + 'static,
    ) -> Session {
        let mut session = Session {
            discover: Vec::new(),
            queue: Vec::new(),
            likes: Vec::new(),
            liked: HashSet::new(),
            local: Vec::new(),
            local_state: LocalState::default(),
            local_filter: String::new(),
            genre: String::new(),
            is_searching: false,
            current: None,
            is_paused: false,
            position: 0.0,
            duration: 0.0,
            volume: 100.0,
            notice: String::new(),
            is_heard: false,
            search: 0,
            silent,
            player: None,
            store,
            notify: Arc::new(notify),
        };
        session.load_likes();
        session
    }

    pub fn is_playing(&self) -> bool {
        self.current.is_some() && !self.is_paused
    }

    pub fn playing(&self) -> Option<&Track> {
        self.queue.get(self.current?)
    }

    /// Las canciones de una sección, ya filtradas.
    pub fn tracks(&self, tab: Tab) -> Vec<&Track> {
        match tab {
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

    // --- noticias -----------------------------------------------------------

    pub fn update(&mut self, update: Update) -> Changed {
        match update {
            Update::Player(event) => self.player_event(event),
            Update::PlayerClosed => {
                self.player = None;
                self.current = None;
                self.notice = "mpv se ha cerrado".into();
            }
            // Una búsqueda anterior que llega tarde no cuenta.
            Update::Found { search, .. } if search != self.search => {}
            Update::Found {
                genre,
                autoplay,
                result,
                ..
            } => {
                return self.found(genre, autoplay, result);
            }
            Update::Local(tracks) => {
                self.local = tracks;
                self.local_state = LocalState::Ready;
                return Changed::Local;
            }
        }
        Changed::Nothing
    }

    /// Hay que llamarla una vez por segundo mientras suena.
    pub fn tick(&mut self) {
        self.control(Player::ask_position);
    }

    fn found(
        &mut self,
        genre: String,
        autoplay: bool,
        result: Result<Vec<Track>, String>,
    ) -> Changed {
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
                if autoplay {
                    self.play(Tab::Discover, 0);
                }
                return Changed::Discover;
            }
        }
        Changed::Nothing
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
                self.notice = "Una canción no se pudo reproducir; paso a la siguiente".into();
            }
            Event::Stopped => {
                self.current = None;
                self.position = 0.0;
            }
        }
    }

    // --- buscar -------------------------------------------------------------

    pub fn search(&mut self, genre: &str, autoplay: bool) {
        self.search += 1;
        self.is_searching = true;
        self.genre = genre.to_string();
        let known = self.store.known().unwrap_or_default();
        let (notify, search, genre) = (self.notify.clone(), self.search, genre.to_string());
        thread::spawn(move || {
            let result = audius::search(&genre)
                .map(|found| filters::select(found, &genre, filters::MAX_PLAYS, RESULTS, &known));
            notify(Update::Found {
                search,
                genre,
                autoplay,
                result,
            });
        });
    }

    /// Botón del Caos: género al azar, y suena al instante.
    pub fn chaos(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        self.search(CHAOS[now as usize / 1000 % CHAOS.len()], true);
    }

    /// Lee la carpeta de música la primera vez que hace falta.
    pub fn load_local(&mut self) {
        if self.local_state != LocalState::Unread {
            return;
        }
        self.local_state = LocalState::Reading;
        let notify = self.notify.clone();
        thread::spawn(move || {
            notify(Update::Local(
                local::default_dir()
                    .map(|dir| local::scan(&dir))
                    .unwrap_or_default(),
            ));
        });
    }

    // --- reproducir ---------------------------------------------------------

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
                let notify = self.notify.clone();
                thread::spawn(move || {
                    for event in events {
                        notify(Update::Player(event));
                    }
                    notify(Update::PlayerClosed);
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

    /// Suena esa canción y detrás el resto de su lista, que pasa a ser la cola.
    pub fn play(&mut self, tab: Tab, index: usize) {
        if tab == Tab::Queue {
            return self.control(|p| p.play_index(index));
        }
        let tracks: Vec<Track> = self.tracks(tab).into_iter().cloned().collect();
        if index < tracks.len() && self.ensure_player() {
            self.control(|p| p.play(&tracks, index));
            self.queue = tracks;
        }
    }

    /// Al final de la cola; si no sonaba nada, empieza.
    pub fn enqueue(&mut self, track: Track) {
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

    pub fn remove_from_queue(&mut self, index: usize) {
        if index >= self.queue.len() {
            return;
        }
        self.control(|p| p.remove(index));
        self.queue.remove(index);
        // Si era la que sonaba, mpv abre la siguiente y avisa él mismo.
        if let Some(current) = self.current.filter(|&c| index < c) {
            self.current = Some(current - 1);
        }
    }

    pub fn toggle_pause(&mut self) {
        let paused = !self.is_paused;
        self.control(|p| p.set_pause(paused));
    }

    pub fn next(&mut self) {
        self.control(Player::skip);
    }

    pub fn previous(&mut self) {
        self.control(Player::previous);
    }

    pub fn seek(&mut self, seconds: i32) {
        self.control(|p| p.seek(seconds));
        self.control(Player::ask_position);
    }

    /// Salta a una parte de la canción: 0 es el principio y 1 el final.
    pub fn seek_to(&mut self, part: f64) {
        self.seek((part * self.duration - self.position) as i32);
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 100.0);
        let volume = self.volume;
        self.control(|p| p.set_volume(volume));
    }

    // --- me gusta -----------------------------------------------------------

    fn load_likes(&mut self) {
        match self.store.likes() {
            Ok(likes) => {
                self.liked = likes.iter().map(|t| t.id.clone()).collect();
                self.likes = likes;
            }
            Err(e) => self.notice = format!("No pude leer tus «me gusta»: {e}"),
        }
    }

    pub fn toggle_like(&mut self, track: &Track) {
        self.notice = match self.store.toggle_like(track) {
            Ok(true) => format!("Guardada en «Me gusta»: {}", track.title),
            Ok(false) => format!("Quitada de «Me gusta»: {}", track.title),
            Err(e) => format!("No pude guardarlo: {e}"),
        };
        self.load_likes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, title: &str) -> Track {
        Track {
            id: id.into(),
            title: title.into(),
            ..Track::default()
        }
    }

    fn session() -> Session {
        Session::new(Store::in_memory().unwrap(), true, |_| {})
    }

    #[test]
    fn late_searches_are_ignored() {
        let mut s = session();
        s.search = 2;
        let found = |search| Update::Found {
            search,
            genre: "x".into(),
            autoplay: false,
            result: Ok(vec![track("a", "A")]),
        };
        assert_eq!(s.update(found(1)), Changed::Nothing);
        assert!(s.discover.is_empty());
        assert_eq!(s.update(found(2)), Changed::Discover);
        assert_eq!(s.discover.len(), 1);
    }

    #[test]
    fn counts_as_heard_after_ten_seconds_but_not_local_files() {
        let mut s = session();
        s.queue = vec![track("audius:a", "A"), track("local:/b", "B")];
        for i in 0..2 {
            s.update(Update::Player(Event::Index(i)));
            s.update(Update::Player(Event::Position(9.0)));
            assert_eq!(s.store.known().unwrap().len(), i);
            s.update(Update::Player(Event::Position(10.0)));
        }
        assert_eq!(
            s.store.known().unwrap(),
            HashSet::from(["audius:a".to_string()])
        );
    }

    #[test]
    fn removing_from_the_queue_keeps_track_of_what_plays() {
        let mut s = session();
        s.queue = vec![track("a", "A"), track("b", "B"), track("c", "C")];
        s.current = Some(2);
        s.remove_from_queue(0);
        assert_eq!(s.playing().unwrap().id, "c");
        s.remove_from_queue(9);
        assert_eq!(s.queue.len(), 2);
    }

    #[test]
    fn local_filter_ignores_case() {
        let mut s = session();
        s.update(Update::Local(vec![track("a", "Café"), track("b", "Luna")]));
        s.local_filter = "LUN".into();
        assert_eq!(s.tracks(Tab::Local)[0].id, "b");
    }
}
