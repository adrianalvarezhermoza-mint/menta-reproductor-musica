//! Estado de la terminal y qué hace cada tecla. No dibuja: eso es `ui.rs`.
use menta_core::{
    Track,
    session::{Changed, Session, TABS, Tab, Update},
};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    layout::{Position, Rect},
    widgets::TableState,
};

pub enum Message {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Redraw,
    Session(Update),
}

/// Dónde quedó cada cosa al dibujar, para saber qué se pulsa con el ratón.
#[derive(Default)]
pub struct Areas {
    pub tabs: [Rect; 4],
    pub rows: Rect,
    pub progress: Rect,
}

pub struct App {
    pub session: Session,
    pub tab: Tab,
    pub tables: [TableState; 4],
    /// Texto que se está escribiendo tras pulsar `/`.
    pub input: Option<String>,
    pub areas: Areas,
    pub should_quit: bool,
}

impl App {
    pub fn new(session: Session) -> App {
        App {
            session,
            tab: Tab::Discover,
            tables: Default::default(),
            input: None,
            areas: Areas::default(),
            should_quit: false,
        }
    }

    /// Las canciones de la pestaña abierta.
    pub fn visible(&self) -> Vec<&Track> {
        self.session.tracks(self.tab)
    }

    pub fn table(&mut self) -> &mut TableState {
        &mut self.tables[self.tab as usize]
    }

    fn selected(&self) -> Option<usize> {
        self.tables[self.tab as usize]
            .selected()
            .filter(|&i| i < self.visible().len())
    }

    pub fn handle(&mut self, message: Message) {
        match message {
            Message::Key(key) => self.key(key),
            Message::Mouse(mouse) => self.mouse(mouse),
            Message::Redraw => {}
            Message::Session(update) => match self.session.update(update) {
                Changed::Discover => self.tables[Tab::Discover as usize].select(Some(0)),
                Changed::Local => self.tables[Tab::Local as usize].select(Some(0)),
                Changed::Nothing => {}
            },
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
        self.session.notice.clear();
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('/') => self.open_input(),
            KeyCode::Char('c') => {
                self.tab = Tab::Discover;
                self.session.chaos();
            }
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
            KeyCode::Char('x') if self.tab == Tab::Queue => {
                if let Some(i) = self.selected() {
                    self.session.remove_from_queue(i);
                    self.move_by(0);
                }
            }
            KeyCode::Char(' ') => self.session.toggle_pause(),
            KeyCode::Char('r') => self.shuffle(),
            KeyCode::Char('n') => self.session.next(),
            KeyCode::Char('p') => self.session.previous(),
            KeyCode::Left => self.session.seek(-10),
            KeyCode::Right => self.session.seek(10),
            KeyCode::Char('+') => self.session.set_volume(self.session.volume + 5.0),
            KeyCode::Char('-') => self.session.set_volume(self.session.volume - 5.0),
            KeyCode::Char('m') => self.toggle_like(self.session.playing().cloned()),
            KeyCode::Char('M') => {
                let track = self.selected().map(|i| self.visible()[i].clone());
                self.toggle_like(track);
            }
            KeyCode::Esc if self.tab == Tab::Local => self.session.library_filter.clear(),
            _ => {}
        }
    }

    fn open_input(&mut self) {
        if self.tab == Tab::Local {
            self.session.library_filter.clear();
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
                self.session.library_filter.clear();
                return;
            }
            KeyCode::Enter => {
                let text = self.input.take().unwrap_or_default();
                if self.tab == Tab::Discover && !text.trim().is_empty() {
                    self.session.search(text.trim(), false);
                }
                return;
            }
            _ => return,
        }
        // «Mi música» se filtra según se escribe.
        if self.tab == Tab::Local {
            self.session.library_filter = input.clone();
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
                    self.session.seek_to(part);
                }
            }
            _ => {}
        }
    }

    pub fn open(&mut self, tab: Tab) {
        self.tab = tab;
        self.input = None;
        if tab == Tab::Local {
            self.session.load_local();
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

    /// Intro: suena esta y detrás el resto de la lista.
    fn play_selected(&mut self) {
        if let Some(i) = self.selected() {
            self.session.play(self.tab, i);
            if self.tab != Tab::Queue {
                self.tables[Tab::Queue as usize].select(Some(i));
            }
        }
    }

    /// Si no suena nada, empieza la lista abierta en orden aleatorio.
    fn shuffle(&mut self) {
        let tracks: Vec<Track> = self.visible().into_iter().cloned().collect();
        if self.session.current.is_none() && !tracks.is_empty() {
            self.session.play_shuffled(tracks);
        } else {
            self.session.toggle_shuffle();
        }
    }

    fn enqueue_selected(&mut self) {
        if let Some(i) = self.selected().filter(|_| self.tab != Tab::Queue) {
            let track = self.visible()[i].clone();
            self.session.enqueue(track);
        }
    }

    fn toggle_like(&mut self, track: Option<Track>) {
        if let Some(track) = track {
            self.session.toggle_like(&track);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use menta_core::store::Store;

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

    pub fn app() -> App {
        App::new(Session::new(Store::in_memory().unwrap(), true, |_| {}))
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
        let mut app = app();
        app.tab = Tab::Local;
        app.handle(Message::Session(Update::Local(vec![
            track("a", "Café"),
            track("b", "Luna"),
        ])));
        press(&mut app, "/LUN");
        assert_eq!(app.visible().len(), 1);
        // Escribir «q» no cierra el programa.
        press(&mut app, "q\n");
        assert!(!app.should_quit && app.visible().is_empty());
        app.handle(Message::Key(KeyEvent::from(KeyCode::Esc)));
        assert_eq!(app.visible().len(), 2);
    }

    #[test]
    fn likes_the_selected_track_and_shows_it() {
        let mut app = app();
        app.session.discover = vec![track("a", "A"), track("b", "B")];
        app.open(Tab::Discover);
        press(&mut app, "jM3");
        assert_eq!(app.visible()[0].id, "b");
        press(&mut app, "M");
        assert!(app.visible().is_empty() && app.session.liked.is_empty());
    }
}
