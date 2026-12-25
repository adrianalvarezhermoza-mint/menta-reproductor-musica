//! El panel de letras: la línea que suena, centrada y con el color de acento.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gtk::{glib, prelude::*};
use menta_core::session::{LyricsState, Session};

use crate::{
    icon::{self, Icon},
    ui::{button, column, label, line, scroller, toggle_class},
};

/// Se lee un poco antes de oírse.
const AHEAD: f64 = 0.25;
/// Tras mover la rueda, un rato sin perseguir la línea.
const HANDS_OFF: Duration = Duration::from_secs(4);

pub struct Panel {
    pub root: gtk::Box,
    pub close: gtk::Button,
    title: gtk::Label,
    artist: gtk::Label,
    scroll: gtk::ScrolledWindow,
    content: gtk::Box,
    shift_bar: gtk::Box,
    shift_label: gtk::Label,
    /// Qué está dibujado: canción y estado.
    drawn: RefCell<(String, u8, i64)>,
    lines: RefCell<Vec<(f64, gtk::Button)>>,
    active: Cell<Option<usize>>,
    touched: Rc<Cell<Option<Instant>>>,
    timer: RefCell<Option<glib::SourceId>>,
    seek: Rc<dyn Fn(f64)>,
}

impl Panel {
    /// `seek` salta a un segundo de la canción, al pulsar una línea.
    /// `shift` retrasa o adelanta la letra esos segundos.
    pub fn new(seek: impl Fn(f64) + 'static, shift: impl Fn(f64) + 'static) -> Panel {
        let (title, artist) = (label("", &["fuerte"]), label("", &["tenue"]));
        let names = column(1);
        names.set_hexpand(true);
        names.append(&label("LETRAS", &["rotulo"]));
        names.append(&title);
        names.append(&artist);
        let close = button(
            &Icon::new(icon::CLOSE, 16),
            "",
            &["control"],
            "Cerrar letras (l)",
        );
        close.set_valign(gtk::Align::Start);
        let header = line(8);
        header.add_css_class("cabecera");
        header.append(&names);
        header.append(&close);

        let shift = Rc::new(shift);
        let shift_label = label("", &["tenue"]);
        shift_label.set_hexpand(true);
        let shift_bar = line(6);
        shift_bar.add_css_class("ajuste");
        shift_bar.append(&shift_label);
        for (text, seconds, hint) in [
            ("−0,5 s", -0.5, "La letra va tarde: adelantarla"),
            ("+0,5 s", 0.5, "La letra va antes de tiempo: retrasarla"),
        ] {
            let nudge = gtk::Button::builder()
                .label(text)
                .css_classes(["orden"])
                .tooltip_text(hint)
                .focusable(false)
                .build();
            let shift = shift.clone();
            nudge.connect_clicked(move |_| shift(seconds));
            shift_bar.append(&nudge);
        }

        let content = column(5);
        content.set_margin_start(20);
        content.set_margin_end(16);
        let scroll = scroller(&content);
        let touched = Rc::new(Cell::new(None));
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
        let at = touched.clone();
        wheel.connect_scroll(move |_, _, _| {
            at.set(Some(Instant::now()));
            glib::Propagation::Proceed
        });
        scroll.add_controller(wheel);

        let root = column(0);
        root.add_css_class("cristal");
        root.set_width_request(300);
        // Que no le quite sitio a la portada.
        root.set_hexpand(false);
        root.append(&header);
        root.append(&scroll);
        root.append(&shift_bar);
        Panel {
            root,
            close,
            title,
            artist,
            scroll,
            content,
            shift_bar,
            shift_label,
            drawn: RefCell::new((String::new(), u8::MAX, 0)),
            lines: RefCell::default(),
            active: Cell::new(None),
            touched,
            timer: RefCell::default(),
            seek: Rc::new(seek),
        }
    }

    pub fn sync(&self, s: &Session) {
        let track = s.playing();
        self.title
            .set_text(track.map_or("Nada sonando", |t| &t.title));
        self.artist.set_text(track.map_or("", |t| &t.artist));
        let state = match &s.lyrics {
            LyricsState::Idle => 0,
            LyricsState::Loading => 1,
            LyricsState::Missing => 2,
            LyricsState::Failed(_) => 3,
            LyricsState::Ready(_) => 4,
        };
        let offset = match &s.lyrics {
            LyricsState::Ready(l) if !l.synced.is_empty() => Some(l.offset),
            _ => None,
        };
        self.shift_bar.set_visible(offset.is_some());
        let offset = offset.unwrap_or(0.0);
        self.shift_label
            .set_text(&format!("Desfase: {offset:+.1} s").replace('.', ","));
        let now = (s.lyrics_id.clone(), state, (offset * 100.0) as i64);
        if *self.drawn.borrow() != now {
            self.drawn.replace(now);
            self.redraw(&s.lyrics);
        }
    }

    fn redraw(&self, lyrics: &LyricsState) {
        while let Some(old) = self.content.first_child() {
            self.content.remove(&old);
        }
        self.lines.borrow_mut().clear();
        self.active.set(None);
        self.touched.set(None);
        self.scroll.vadjustment().set_value(0.0);
        self.set_padding(24);
        let text = |text: &str, classes: &[&str]| {
            let label = gtk::Label::builder()
                .label(text)
                .css_classes(classes)
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .xalign(0.0)
                .build();
            self.content.append(&label);
        };
        match lyrics {
            LyricsState::Idle => text("Pon una canción para ver su letra.", &["tenue"]),
            LyricsState::Loading => text("Buscando la letra…", &["tenue"]),
            LyricsState::Missing => text("No encontramos la letra de esta canción.", &["tenue"]),
            LyricsState::Failed(e) => text(&format!("No se pudo cargar la letra: {e}"), &["tenue"]),
            LyricsState::Ready(l) if l.is_instrumental => text("♪ Instrumental ♪", &["tenue"]),
            LyricsState::Ready(l) if l.synced.is_empty() => {
                text("Letra sin sincronizar", &["tenue"]);
                text(&l.plain, &["suave"]);
            }
            LyricsState::Ready(l) => {
                // Hueco para que la primera y la última puedan ir en el centro.
                self.set_padding(220);
                for (time, words) in l.lines() {
                    let label = gtk::Label::builder()
                        .label(if words.is_empty() { "♪" } else { &words })
                        .wrap(true)
                        .wrap_mode(gtk::pango::WrapMode::WordChar)
                        .xalign(0.0)
                        .build();
                    let line = gtk::Button::builder()
                        .child(&label)
                        .css_classes(["verso"])
                        .focusable(false)
                        .build();
                    let seek = self.seek.clone();
                    line.connect_clicked(move |_| seek(time));
                    self.content.append(&line);
                    self.lines.borrow_mut().push((time, line));
                }
            }
        }
    }

    fn set_padding(&self, size: i32) {
        self.content.set_margin_top(size);
        self.content.set_margin_bottom(size);
    }

    /// Marca la línea de ese segundo y se despierta justo para la siguiente.
    pub fn follow(self: &Rc<Self>, position: f64, is_playing: bool) {
        if let Some(timer) = self.timer.take() {
            timer.remove();
        }
        let position = position + AHEAD;
        let next = self
            .lines
            .borrow()
            .iter()
            .map(|(time, _)| *time)
            .find(|&time| time > position);
        self.highlight(position);
        // El reloj llega cada segundo: solo hace falta afinar entre dos.
        if let Some(wait) = next
            .map(|time| time - position)
            .filter(|&w| is_playing && w < 1.1)
        {
            let weak = Rc::downgrade(self);
            let timer = glib::timeout_add_local_once(Duration::from_secs_f64(wait), move || {
                if let Some(panel) = weak.upgrade() {
                    panel.timer.take();
                    panel.highlight(position + wait);
                }
            });
            self.timer.replace(Some(timer));
        }
    }

    fn highlight(&self, position: f64) {
        let lines = self.lines.borrow();
        let active = lines
            .iter()
            .rposition(|(time, _)| *time <= position + 0.001);
        if active == self.active.get() {
            return;
        }
        self.active.set(active);
        for (i, (_, line)) in lines.iter().enumerate() {
            toggle_class(line, "ahora", Some(i) == active);
            toggle_class(line, "pasado", active.is_some_and(|a| i < a));
        }
        let is_free = self.touched.get().is_none_or(|at| at.elapsed() > HANDS_OFF);
        if let Some(line) = active.filter(|_| is_free).map(|i| &lines[i].1)
            && let Some(bounds) = line.compute_bounds(&self.content)
        {
            // Recién dibujada aún no tiene tamaño: se centra en el próximo aviso.
            if line.height() == 0 {
                self.active.set(None);
                return;
            }
            let at = self.scroll.vadjustment();
            let middle = f64::from(bounds.y() + bounds.height() / 2.0)
                + f64::from(self.content.margin_top());
            at.set_value(middle - at.page_size() / 2.0);
        }
    }
}
