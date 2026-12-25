//! Lo que pasa en Menta mientras está abierta: listas, cola y reproducción.
//! Lo comparten la terminal y la ventana; cada una solo dibuja y traduce teclas.
use std::{collections::HashSet, io, sync::Arc, thread, time::Instant};

use crate::{
    Track, audius, filters, local,
    lyrics::{self, Lyrics},
    player::{Event, Player},
    random,
    sections::{self, COUNT, HOME, STATIONS, Section, SectionId, Status},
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
    Section {
        id: SectionId,
        batch: u32,
        result: Result<Vec<Track>, String>,
    },
    Station {
        index: usize,
        search: u32,
        result: Result<Vec<Track>, String>,
    },
    More {
        batch: u32,
        result: Result<Vec<Track>, String>,
    },
    Dive {
        search: u32,
        result: Result<Vec<Track>, String>,
    },
    Lyrics {
        id: String,
        result: Result<Option<Lyrics>, String>,
    },
}

/// Qué lista ha cambiado entera, por si la interfaz quiere volver arriba.
#[derive(Debug, PartialEq)]
pub enum Changed {
    Nothing,
    Discover,
    Local,
}

/// El Botón del Caos de la portada.
#[derive(Default, PartialEq)]
pub enum Dive {
    #[default]
    Idle,
    Loading,
    Done {
        title: String,
        artist: String,
    },
    Failed(String),
}

/// En qué orden se ve la Biblioteca.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Sort {
    #[default]
    Recent,
    Title,
    Artist,
}

/// «Ver más»: la sección abierta y todas sus tandas.
#[derive(Default)]
pub struct More {
    pub id: Option<SectionId>,
    pub description: String,
    pub tracks: Vec<Track>,
    pub status: Status,
    /// La última tanda llegó vacía.
    pub is_finished: bool,
}

/// La letra de lo que suena.
#[derive(Default)]
pub enum LyricsState {
    /// Nadie la ha pedido.
    #[default]
    Idle,
    Loading,
    Missing,
    Failed(String),
    Ready(Lyrics),
}

const SECTION_AGE: u64 = 6 * 3600;

type Notify = Arc<dyn Fn(Update) + Send + Sync>;

pub struct Session {
    pub discover: Vec<Track>,
    pub queue: Vec<Track>,
    /// La cola en su orden de siempre, para volver a él al quitar el azar.
    ordered: Vec<Track>,
    pub is_shuffled: bool,
    pub likes: Vec<Track>,
    pub liked: HashSet<String>,
    pub local: Vec<Track>,
    pub local_state: LocalState,
    pub library_filter: String,
    pub library_sort: Sort,
    pub genre: String,
    pub is_searching: bool,
    /// Posición en la cola de lo que suena.
    pub current: Option<usize>,
    pub is_paused: bool,
    pub position: f64,
    /// Cuándo llegó `position`; nada hasta que la canción suena de verdad.
    position_at: Option<Instant>,
    /// Segundos que dura lo que suena.
    pub duration: f64,
    pub volume: f64,
    /// Las de [`HOME`], en su orden, y CyberMint al final.
    pub sections: [Section; COUNT],
    /// Emisora que suena, y si aún se está sintonizando.
    pub station: Option<usize>,
    pub is_tuning: bool,
    pub more: More,
    pub dive: Dive,
    pub lyrics: LyricsState,
    /// Canción de `lyrics`.
    pub lyrics_id: String,
    /// Último aviso para quien escucha.
    pub notice: String,
    is_heard: bool,
    search: u32,
    /// Tanda de cada sección, para ignorar las que lleguen tarde.
    batches: [u32; COUNT],
    more_batch: u32,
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
            ordered: Vec::new(),
            is_shuffled: false,
            likes: Vec::new(),
            liked: HashSet::new(),
            local: Vec::new(),
            local_state: LocalState::default(),
            library_filter: String::new(),
            library_sort: Sort::default(),
            genre: String::new(),
            is_searching: false,
            current: None,
            is_paused: false,
            position: 0.0,
            position_at: None,
            duration: 0.0,
            volume: 100.0,
            sections: Default::default(),
            station: None,
            is_tuning: false,
            more: More::default(),
            dive: Dive::default(),
            lyrics: LyricsState::default(),
            lyrics_id: String::new(),
            notice: String::new(),
            is_heard: false,
            search: 0,
            batches: [0; COUNT],
            more_batch: 0,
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
            Tab::Likes => self.library(&self.likes),
            Tab::Local => self.library(&self.local),
        }
    }

    fn library<'a>(&self, tracks: &'a [Track]) -> Vec<&'a Track> {
        let wanted = self.library_filter.trim().to_lowercase();
        let mut found: Vec<&Track> = tracks
            .iter()
            .filter(|t| {
                format!("{} {}", t.artist, t.title)
                    .to_lowercase()
                    .contains(&wanted)
            })
            .collect();
        match self.library_sort {
            Sort::Recent => {}
            Sort::Title => found.sort_by_cached_key(|t| t.title.to_lowercase()),
            Sort::Artist => found.sort_by_cached_key(|t| t.artist.to_lowercase()),
        }
        found
    }

    /// Por dónde va la canción ahora mismo, sin esperar al próximo aviso.
    pub fn now(&self) -> f64 {
        match self.position_at {
            // Si los avisos dejan de llegar es que está cargando.
            Some(at) if self.is_playing() => self.position + at.elapsed().as_secs_f64().min(1.5),
            _ => self.position,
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
            Update::Section { id, batch, result } => {
                if batch == self.batches[id as usize] {
                    self.section_loaded(id, result);
                }
            }
            Update::Station {
                index,
                search,
                result,
            } => {
                if search == self.search && self.station == Some(index) {
                    self.is_tuning = false;
                    match result {
                        Ok(tracks) if !tracks.is_empty() => {
                            self.start(tracks, 0);
                            self.station = Some(index);
                        }
                        Ok(_) => {
                            self.lose_signal("La estación no tiene señal ahora. Prueba otra vez.")
                        }
                        Err(e) => self.lose_signal(&e),
                    }
                }
            }
            Update::More { batch, result } => {
                if batch == self.more_batch {
                    match result {
                        Ok(tracks) => {
                            self.more.is_finished = tracks.is_empty();
                            self.more.tracks.extend(tracks);
                            self.more.status = Status::Ready;
                        }
                        Err(e) => self.more.status = Status::Failed(e),
                    }
                }
            }
            Update::Dive { search, result } => {
                if search == self.search {
                    self.dive = match result {
                        Ok(tracks) if !tracks.is_empty() => {
                            let (title, artist) =
                                (tracks[0].title.clone(), tracks[0].artist.clone());
                            self.start(tracks, 0);
                            Dive::Done { title, artist }
                        }
                        Ok(_) => Dive::Failed(
                            "La cápsula salió vacía esta vez. Pulsa el Botón del Caos otra vez."
                                .into(),
                        ),
                        Err(e) => Dive::Failed(e),
                    };
                } else if self.dive == Dive::Loading {
                    self.dive = Dive::Idle;
                }
            }
            Update::Lyrics { id, result } => {
                if id == self.lyrics_id {
                    self.lyrics = match result {
                        Ok(Some(lyrics)) => LyricsState::Ready(lyrics),
                        Ok(None) => LyricsState::Missing,
                        Err(e) => LyricsState::Failed(e),
                    };
                }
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
                self.position_at = None;
                self.duration = self.playing().map_or(0.0, |t| t.duration_secs.into());
                self.is_heard = false;
                self.control(|p| p.set_pause(false));
            }
            Event::Position(seconds) => {
                self.position = seconds;
                self.position_at = Some(Instant::now());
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
            Event::Restarted => self.control(Player::ask_position),
            Event::Paused(paused) => {
                self.position = self.now();
                self.position_at = self.position_at.map(|_| Instant::now());
                self.is_paused = paused;
            }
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
        self.search(CHAOS[random::below(CHAOS.len())], true);
    }

    // --- portada ------------------------------------------------------------

    /// Tus géneros: los que hayas escrito o, si no, las etiquetas que más se
    /// repiten entre tus ♥.
    pub fn tastes(&self) -> Vec<String> {
        let own: Vec<String> = self
            .setting("gustos")
            .unwrap_or_default()
            .split(',')
            .map(|genre| genre.trim().to_lowercase())
            .filter(|genre| !genre.is_empty())
            .take(5)
            .collect();
        if !own.is_empty() {
            return own;
        }
        // «electronic» y compañía no dicen nada.
        const VAGUE: [&str; 6] = [
            "electronic",
            "other",
            "alternative",
            "music",
            "experimental",
            "pop",
        ];
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for tag in self
            .likes
            .iter()
            .flat_map(|t| &t.tags)
            .filter(|t| !VAGUE.contains(&t.as_str()))
        {
            match counts.iter_mut().find(|(name, _)| name == tag) {
                Some((_, n)) => *n += 1,
                None => counts.push((tag, 1)),
            }
        }
        counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        counts
            .into_iter()
            .take(5)
            .map(|(name, _)| name.to_string())
            .collect()
    }

    /// Llena la portada con lo guardado hace poco o con una tanda nueva.
    pub fn load_home(&mut self, hour: u32, force: bool) {
        for id in HOME {
            self.load_section(id, hour, force);
        }
    }

    pub fn load_section(&mut self, id: SectionId, hour: u32, force: bool) {
        let i = id as usize;
        if !force && !matches!(self.sections[i].status, Status::Idle | Status::Failed(_)) {
            return;
        }
        let key = format!("seccion:{i}");
        if !force && let Some((tags, description, tracks)) = self.store.cached(&key, SECTION_AGE) {
            self.sections[i] = Section {
                status: Status::Ready,
                description,
                tags,
                tracks,
            };
            return;
        }
        let (tags, description) = self.plan(id, hour);
        self.batches[i] += 1;
        let section = &mut self.sections[i];
        section.status = Status::Loading;
        section.description = description;
        section.tags = tags.clone();
        let (notify, batch) = (self.notify.clone(), self.batches[i]);
        let known = self.store.known().unwrap_or_default();
        thread::spawn(move || {
            let result = sections::load(id, &tags, &known);
            notify(Update::Section { id, batch, result });
        });
    }

    fn plan(&self, id: SectionId, hour: u32) -> (Vec<String>, String) {
        if id != SectionId::Affinity {
            return id.plan(&self.tastes(), hour);
        }
        let liked = self.likes.iter().map(|t| (t.id.clone(), t.artist.clone()));
        let heard = self.store.recent(20).unwrap_or_default();
        sections::affinity_plan(liked.chain(heard).collect())
    }

    /// Abre «Ver más» con lo que ya se ve en la fila y pide otra tanda.
    pub fn open_more(&mut self, id: SectionId, hour: u32) {
        let section = &self.sections[id as usize];
        self.more = More {
            id: Some(id),
            description: section.description.clone(),
            tracks: section.tracks.clone(),
            ..More::default()
        };
        self.load_more(hour);
    }

    pub fn load_more(&mut self, hour: u32) {
        let Some(id) = self.more.id else { return };
        let (tags, _) = self.plan(id, hour);
        let mut known = self.store.known().unwrap_or_default();
        known.extend(self.more.tracks.iter().map(|t| t.id.clone()));
        self.more_batch += 1;
        self.more.status = Status::Loading;
        let (notify, batch) = (self.notify.clone(), self.more_batch);
        thread::spawn(move || {
            let result = sections::load_more(id, &tags, &known);
            notify(Update::More { batch, result });
        });
    }

    pub fn play_more(&mut self, index: usize) {
        self.start(self.more.tracks.clone(), index);
    }

    /// Botón del Caos sin salir de la portada.
    pub fn dive(&mut self) {
        self.search += 1;
        self.is_searching = false;
        self.dive = Dive::Loading;
        let known = self.store.known().unwrap_or_default();
        let (notify, search) = (self.notify.clone(), self.search);
        thread::spawn(move || {
            let result = sections::dive(&known);
            notify(Update::Dive { search, result });
        });
    }

    fn section_loaded(&mut self, id: SectionId, result: Result<Vec<Track>, String>) {
        let section = &mut self.sections[id as usize];
        match result {
            Ok(tracks) => {
                section.status = Status::Ready;
                section.tracks = tracks;
                if !section.tracks.is_empty() {
                    let value = (&section.tags, &section.description, &section.tracks);
                    self.store
                        .cache(&format!("seccion:{}", id as usize), &value);
                }
            }
            Err(e) => section.status = Status::Failed(e),
        }
    }

    pub fn play_section(&mut self, id: SectionId, index: usize) {
        let tracks = self.sections[id as usize].tracks.clone();
        self.start(tracks, index);
    }

    /// Enciende una emisora; si ya suena, la pausa o la sigue.
    pub fn tune(&mut self, index: usize) {
        if self.station == Some(index) {
            if !self.is_tuning {
                self.toggle_pause();
            }
            return;
        }
        self.search += 1;
        self.is_searching = false;
        self.station = Some(index);
        self.is_tuning = true;
        let known = self.store.known().unwrap_or_default();
        let (notify, search) = (self.notify.clone(), self.search);
        thread::spawn(move || {
            let result = sections::tune(&STATIONS[index], &known);
            notify(Update::Station {
                index,
                search,
                result,
            });
        });
    }

    fn lose_signal(&mut self, reason: &str) {
        self.station = None;
        self.notice = reason.into();
    }

    // --- letras -------------------------------------------------------------

    /// Pide la letra de lo que suena, si no la tiene ya.
    pub fn load_lyrics(&mut self) {
        let Some(track) = self.playing().cloned() else {
            self.lyrics = LyricsState::Idle;
            self.lyrics_id.clear();
            return;
        };
        if self.lyrics_id == track.id {
            return;
        }
        self.lyrics_id = track.id.clone();
        self.lyrics = LyricsState::Loading;
        let notify = self.notify.clone();
        thread::spawn(move || {
            let result = lyrics::find_for(&track);
            notify(Update::Lyrics {
                id: track.id,
                result,
            });
        });
    }

    /// Retrasa (o adelanta, en negativo) la letra de esta canción, y lo recuerda.
    pub fn shift_lyrics(&mut self, seconds: f64) {
        if let LyricsState::Ready(lyrics) = &mut self.lyrics {
            let manual = lyrics::manual_offset(&self.store, &self.lyrics_id) + seconds;
            lyrics::set_manual_offset(&self.store, &self.lyrics_id, manual);
            lyrics.offset += seconds;
        }
    }

    // --- ajustes ------------------------------------------------------------

    pub fn setting(&self, key: &str) -> Option<String> {
        self.store.cached(&format!("ajuste:{key}"), u32::MAX.into())
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        self.store.cache(&format!("ajuste:{key}"), &value);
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
        self.start(tracks, index);
    }

    fn start(&mut self, tracks: Vec<Track>, index: usize) {
        if index < tracks.len() && self.ensure_player() {
            self.ordered = tracks.clone();
            let (tracks, index) = if self.is_shuffled {
                (shuffled_from(tracks, index), 0)
            } else {
                (tracks, index)
            };
            self.control(|p| p.play(&tracks, index));
            self.queue = tracks;
            self.station = None;
            self.is_tuning = false;
        }
    }

    /// Aleatorio: baraja lo que queda por sonar, o vuelve al orden de siempre.
    /// La canción que suena no se corta.
    pub fn toggle_shuffle(&mut self) {
        self.is_shuffled = !self.is_shuffled;
        self.notice = if self.is_shuffled {
            "Aleatorio activado"
        } else {
            "Aleatorio desactivado"
        }
        .into();
        let Some(current) = self.current else { return };
        let (queue, current) = if self.is_shuffled {
            (shuffled_from(self.queue.clone(), current), 0)
        } else {
            let id = &self.queue[current].id;
            let place = self.ordered.iter().position(|t| t.id == *id).unwrap_or(0);
            (self.ordered.clone(), place)
        };
        self.control(|p| p.reorder(&queue, current));
        self.queue = queue;
        self.current = Some(current);
    }

    /// Una lista entera, barajada.
    pub fn play_shuffled(&mut self, tracks: Vec<Track>) {
        if !tracks.is_empty() {
            self.is_shuffled = true;
            let first = random::below(tracks.len());
            self.start(tracks, first);
        }
    }

    /// Al final de la cola; si no sonaba nada, empieza.
    pub fn enqueue(&mut self, track: Track) {
        if !self.ensure_player() {
            return;
        }
        self.control(|p| p.append(&track));
        self.notice = format!("A la cola: {}", track.title);
        self.ordered.push(track.clone());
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
        let removed = self.queue.remove(index);
        if let Some(i) = self.ordered.iter().position(|t| t.id == removed.id) {
            self.ordered.remove(i);
        }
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
        // Al llegar, mpv avisa con `Restarted` y se pregunta la posición.
        self.control(|p| p.seek(seconds));
    }

    /// Salta a una parte de la canción: 0 es el principio y 1 el final.
    pub fn seek_to(&mut self, part: f64) {
        self.seek_seconds(part * self.duration);
    }

    pub fn seek_seconds(&mut self, seconds: f64) {
        self.control(|p| p.seek_to(seconds));
        self.position = seconds.max(0.0);
        self.position_at = self.position_at.map(|_| Instant::now());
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

/// La elegida primero y el resto al azar.
fn shuffled_from(mut tracks: Vec<Track>, first: usize) -> Vec<Track> {
    let chosen = tracks.remove(first);
    let mut queue = vec![chosen];
    queue.extend(random::shuffled(tracks));
    queue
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
    fn the_clock_only_runs_while_it_sounds() {
        let mut s = session();
        s.queue = vec![track("a", "A")];
        s.update(Update::Player(Event::Index(0)));
        assert_eq!(s.now(), 0.0);
        s.update(Update::Player(Event::Position(10.0)));
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(s.now() > 10.02);
        s.update(Update::Player(Event::Paused(true)));
        let stopped = s.now();
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(stopped > 10.02 && s.now() == stopped);
    }

    #[test]
    fn the_library_can_be_filtered_and_sorted() {
        let mut s = session();
        s.likes = vec![track("a", "Zeta"), track("b", "alfa"), track("c", "Beta")];
        s.library_sort = Sort::Title;
        let ids = |s: &Session| -> Vec<String> {
            s.tracks(Tab::Likes).iter().map(|t| t.id.clone()).collect()
        };
        assert_eq!(ids(&s), ["b", "c", "a"]);
        s.library_filter = "ETA".into();
        assert_eq!(ids(&s), ["c", "a"]);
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
    fn shuffle_keeps_the_song_and_can_be_undone() {
        let mut s = session();
        s.queue = (0..20).map(|i| track(&i.to_string(), "T")).collect();
        s.ordered = s.queue.clone();
        s.current = Some(7);
        s.toggle_shuffle();
        assert_eq!(s.playing().unwrap().id, "7");
        assert_ne!(s.queue, s.ordered);
        assert_eq!(s.queue.len(), 20);
        s.remove_from_queue(0);
        s.current = Some(3);
        let playing = s.playing().unwrap().id.clone();
        s.toggle_shuffle();
        assert_eq!(s.playing().unwrap().id, playing);
        assert_eq!(s.queue, s.ordered);
        assert!(s.queue.iter().all(|t| t.id != "7"));
    }

    #[test]
    fn tastes_come_from_what_you_like() {
        let mut s = session();
        let tagged = |id: &str, tags: &[&str]| Track {
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..track(id, id)
        };
        s.likes = vec![
            tagged("a", &["electronic", "dub"]),
            tagged("b", &["ska", "dub"]),
        ];
        assert_eq!(s.tastes(), ["dub", "ska"]);
        s.set_setting("gustos", " City Pop, , dub");
        assert_eq!(s.tastes(), ["city pop", "dub"]);
        s.set_setting("gustos", "");
        assert_eq!(s.tastes(), ["dub", "ska"]);
    }

    #[test]
    fn late_batches_and_lyrics_are_ignored() {
        let mut s = session();
        s.batches[SectionId::Vhs as usize] = 2;
        let batch = |batch| Update::Section {
            id: SectionId::Vhs,
            batch,
            result: Ok(vec![track("a", "A")]),
        };
        s.update(batch(1));
        assert!(s.sections[SectionId::Vhs as usize].tracks.is_empty());
        s.update(batch(2));
        assert_eq!(s.sections[SectionId::Vhs as usize].tracks.len(), 1);

        s.lyrics_id = "b".into();
        s.lyrics = LyricsState::Loading;
        s.update(Update::Lyrics {
            id: "a".into(),
            result: Ok(None),
        });
        assert!(matches!(s.lyrics, LyricsState::Loading));
    }

    #[test]
    fn library_filter_ignores_case() {
        let mut s = session();
        s.update(Update::Local(vec![track("a", "Café"), track("b", "Luna")]));
        s.library_filter = "LUN".into();
        assert_eq!(s.tracks(Tab::Local)[0].id, "b");
    }
}
