//! La ventana. `Session` decide; aquí se dibuja y se traducen clics y teclas.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use futures_channel::mpsc;
use futures_util::StreamExt;
use gtk::{
    Align, Orientation, gdk, gdk_pixbuf::Pixbuf, gio, glib, glib::BoxedAnyObject, prelude::*,
};
use menta_core::{
    Track, cover,
    player::Event,
    session::{Changed, LocalState, Session, TABS, Tab, Update},
    store::Store,
};

use crate::row::{Row, clock, label, show_like, toggle_class};

const SKULL: &str = include_str!("../../menta/art/calavera.txt");
const GENRES: [&str; 8] = [
    "vaporwave",
    "city pop",
    "italo disco",
    "dub",
    "jazz fusion",
    "shoegaze",
    "bossa nova",
    "synthwave",
];
const COVER: i32 = 196;
const SIDEBAR: i32 = COVER + 26;
/// Por debajo de este ancho, la barra lateral se queda en iconos.
const NARROW: i32 = 760;

struct Section {
    button: gtk::Button,
    name: gtk::Label,
    count: gtk::Label,
}

pub struct View {
    session: RefCell<Session>,
    tab: Cell<Tab>,
    /// Ids de lo que enseña la lista, para no rehacerla si no ha cambiado.
    shown: RefCell<Vec<String>>,
    /// Canción de la carátula puesta (o pedida).
    cover_id: RefCell<String>,
    is_ticking: Cell<bool>,
    notice_timer: RefCell<Option<glib::SourceId>>,
    rows: RefCell<Vec<(gtk::ListItem, Row)>>,

    pub window: gtk::ApplicationWindow,
    sidebar: gtk::Box,
    menu: gtk::Box,
    logo: gtk::Label,
    art: gtk::Stack,
    cover: gtk::Picture,
    sections: Vec<Section>,
    title: gtk::Label,
    detail: gtk::Label,
    entry: gtk::Entry,
    body: gtk::Stack,
    skull: gtk::Label,
    message: gtk::Label,
    genres: gtk::FlowBox,
    items: gio::ListStore,
    list: gtk::ListView,
    song: gtk::Label,
    artist: gtk::Label,
    like: gtk::Button,
    controls: gtk::Box,
    play: gtk::Button,
    now: gtk::Label,
    progress: gtk::Scale,
    end: gtk::Label,
    volume: gtk::Scale,
    volume_box: gtk::Box,
    notice: gtk::Label,
    notice_box: gtk::Revealer,
}

fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Vertical, spacing)
}

fn line(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Horizontal, spacing)
}

fn margins(widget: &impl IsA<gtk::Widget>, size: i32) {
    widget.set_margin_top(size);
    widget.set_margin_bottom(size);
    widget.set_margin_start(size);
    widget.set_margin_end(size);
}

fn icon_button(icon: &str, hint: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(hint)
        .valign(Align::Center)
        .focusable(false)
        .build()
}

fn skull(classes: &[&str]) -> gtk::Label {
    // Todas las líneas del mismo largo, para poder centrarlo.
    let width = SKULL.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    let art: Vec<String> = SKULL.lines().map(|l| format!("{l:<width$}")).collect();
    gtk::Label::builder()
        .label(art.join("\n"))
        .css_classes(classes)
        .halign(Align::Center)
        .valign(Align::Center)
        .build()
}

impl View {
    pub fn new(app: &gtk::Application, store: Store, silent: bool) -> Rc<View> {
        let (tx, mut updates) = mpsc::unbounded::<Update>();
        let session = Session::new(store, silent, move |update| {
            let _ = tx.unbounded_send(update);
        });
        let view = Rc::new(View::build(app, session));
        view.connect();
        view.sync();

        let weak = Rc::downgrade(&view);
        glib::spawn_future_local(async move {
            while let Some(update) = updates.next().await {
                let Some(view) = weak.upgrade() else { break };
                // Cada segundo solo cambia el reloj: no hay que repasar la lista.
                let is_clock = matches!(update, Update::Player(Event::Position(_)));
                let changed = view.session.borrow_mut().update(update);
                if is_clock {
                    view.sync_clock(&view.session.borrow());
                    continue;
                }
                view.sync();
                if changed == Changed::Discover && view.tab.get() == Tab::Discover {
                    view.list.scroll_to(0, gtk::ListScrollFlags::SELECT, None);
                }
            }
        });
        view
    }

    fn build(app: &gtk::Application, session: Session) -> View {
        // --- barra lateral
        let logo = gtk::Label::builder()
            .label("hierbabuena")
            .css_classes(["logo"])
            .build();
        let cover = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_shrink(true)
            .build();
        let art = gtk::Stack::builder()
            .css_classes(["caratula"])
            .overflow(gtk::Overflow::Hidden)
            .width_request(COVER)
            .height_request(COVER)
            .halign(Align::Center)
            .build();
        art.add_named(&skull(&["calavera"]), Some("dibujo"));
        art.add_named(&cover, Some("caratula"));

        let menu = column(3);
        let icons = [
            "system-search-symbolic",
            "view-list-symbolic",
            "starred-symbolic",
            "folder-music-symbolic",
        ];
        let sections: Vec<Section> = TABS
            .iter()
            .zip(icons)
            .enumerate()
            .map(|(i, ((_, name), icon))| {
                let content = line(11);
                content.append(&gtk::Image::from_icon_name(icon));
                let name = gtk::Label::builder()
                    .label(*name)
                    .xalign(0.0)
                    .hexpand(true)
                    .build();
                let count = label(&["cuenta"]);
                content.append(&name);
                content.append(&count);
                let button = gtk::Button::builder()
                    .child(&content)
                    .css_classes(["seccion"])
                    .tooltip_text(format!("{} (tecla {})", TABS[i].1, i + 1))
                    .focusable(false)
                    .build();
                menu.append(&button);
                Section {
                    button,
                    name,
                    count,
                }
            })
            .collect();

        let sidebar = column(14);
        sidebar.add_css_class("isla");
        // Sin esto hereda las ganas de crecer de sus botones.
        sidebar.set_hexpand(false);
        sidebar.set_width_request(SIDEBAR);
        for widget in [
            logo.upcast_ref::<gtk::Widget>(),
            art.upcast_ref(),
            menu.upcast_ref(),
        ] {
            widget.set_margin_start(12);
            widget.set_margin_end(12);
            sidebar.append(widget);
        }
        logo.set_margin_top(14);
        menu.set_margin_bottom(12);

        // --- contenido
        let (title, detail) = (label(&["titulo"]), label(&["detalle"]));
        let names = column(1);
        names.set_hexpand(true);
        names.append(&title);
        names.append(&detail);
        let entry = gtk::Entry::builder()
            .width_chars(18)
            .valign(Align::Center)
            .build();
        let chaos = gtk::Button::builder()
            .label("Caos")
            .tooltip_text("Un género al azar, y suena al instante (tecla c)")
            .css_classes(["caos"])
            .valign(Align::Center)
            .focusable(false)
            .action_name("win.caos")
            .build();
        let header = line(9);
        margins(&header, 14);
        header.set_margin_bottom(8);
        header.append(&names);
        header.append(&entry);
        header.append(&chaos);

        let items = gio::ListStore::new::<BoxedAnyObject>();
        let selection = gtk::SingleSelection::new(Some(items.clone()));
        let list = gtk::ListView::builder().model(&selection).build();
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            // La flotante se anima con cada segundo del reloj: mucha CPU para nada.
            .overlay_scrolling(false)
            .child(&list)
            .build();
        for (set, size) in [
            (gtk::Widget::set_margin_start as fn(&gtk::Widget, i32), 8),
            (gtk::Widget::set_margin_end, 8),
            (gtk::Widget::set_margin_bottom, 8),
        ] {
            set(scroll.upcast_ref(), size);
        }

        let big_skull = skull(&["calavera", "grande"]);
        let message = gtk::Label::builder()
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        let genres = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .max_children_per_line(4)
            .column_spacing(6)
            .row_spacing(6)
            .halign(Align::Center)
            .build();
        for genre in GENRES {
            let chip = gtk::Button::builder()
                .label(genre)
                .css_classes(["genero"])
                .build();
            genres.append(&chip);
        }
        let empty = column(18);
        empty.set_valign(Align::Center);
        margins(&empty, 14);
        empty.append(&big_skull);
        empty.append(&message);
        empty.append(&genres);

        // Con scroll propio: si la ventana es baja, no la obliga a crecer.
        let empty_scroll = gtk::ScrolledWindow::builder().child(&empty).build();
        let body = gtk::Stack::builder().vexpand(true).build();
        body.add_named(&empty_scroll, Some("vacio"));
        body.add_named(&scroll, Some("lista"));

        let content = column(0);
        content.add_css_class("isla");
        content.set_hexpand(true);
        content.append(&header);
        content.append(&body);

        // --- reproductor
        let (song, artist) = (label(&["cancion"]), label(&["detalle"]));
        let playing = column(2);
        playing.set_valign(Align::Center);
        playing.set_width_request(150);
        playing.append(&song);
        playing.append(&artist);
        song.set_max_width_chars(24);
        artist.set_max_width_chars(24);
        let like = gtk::Button::builder()
            .css_classes(["corazon"])
            .valign(Align::Center)
            .focusable(false)
            .action_name("win.me-gusta")
            .build();

        let controls = line(5);
        let previous = icon_button("media-skip-backward-symbolic", "Anterior (p)");
        let play = icon_button("media-playback-start-symbolic", "Pausa (espacio)");
        let next = icon_button("media-skip-forward-symbolic", "Siguiente (n)");
        play.add_css_class("tocar");
        for (button, action) in [
            (&previous, "win.anterior"),
            (&play, "win.pausa"),
            (&next, "win.siguiente"),
        ] {
            button.set_action_name(Some(action));
            controls.append(button);
        }

        let slider = |max: f64| {
            let scale = gtk::Scale::with_range(Orientation::Horizontal, 0.0, max, max / 100.0);
            scale.set_focusable(false);
            scale.set_valign(Align::Center);
            scale
        };
        let progress = slider(1.0);
        progress.set_hexpand(true);
        progress.set_width_request(80);
        let time = |align| {
            gtk::Label::builder()
                .xalign(align)
                .width_chars(5)
                .css_classes(["detalle"])
                .build()
        };
        let (now, end) = (time(1.0), time(0.0));
        let volume = slider(100.0);
        volume.set_width_request(90);
        volume.set_value(100.0);
        volume.set_tooltip_text(Some("Volumen (+ y -)"));
        let volume_box = line(6);
        volume_box.append(&gtk::Image::from_icon_name("audio-volume-high-symbolic"));
        volume_box.append(&volume);

        let bar = line(12);
        margins(&bar, 11);
        for widget in [
            playing.upcast_ref::<gtk::Widget>(),
            like.upcast_ref(),
            controls.upcast_ref(),
            now.upcast_ref(),
            progress.upcast_ref(),
            end.upcast_ref(),
            volume_box.upcast_ref(),
        ] {
            bar.append(widget);
        }
        let player = column(0);
        player.add_css_class("isla");
        player.append(&bar);

        // --- todo junto
        let top = line(9);
        top.set_vexpand(true);
        top.append(&sidebar);
        top.append(&content);
        let root = column(9);
        margins(&root, 9);
        root.append(&top);
        root.append(&player);

        let notice = gtk::Label::builder()
            .css_classes(["aviso"])
            .wrap(true)
            .build();
        let notice_box = gtk::Revealer::builder()
            .child(&notice)
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .halign(Align::Center)
            .valign(Align::End)
            .margin_bottom(86)
            .can_target(false)
            .build();
        let overlay = gtk::Overlay::builder().child(&root).build();
        overlay.add_overlay(&notice_box);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Hierbabuena")
            .default_width(1040)
            .default_height(660)
            .decorated(false)
            .child(&overlay)
            .build();

        View {
            session: RefCell::new(session),
            tab: Cell::new(Tab::Discover),
            shown: RefCell::default(),
            cover_id: RefCell::default(),
            is_ticking: Cell::new(false),
            notice_timer: RefCell::default(),
            rows: RefCell::default(),
            window,
            sidebar,
            menu,
            logo,
            art,
            cover,
            sections,
            title,
            detail,
            entry,
            body,
            skull: big_skull,
            message,
            genres,
            items,
            list,
            song,
            artist,
            like,
            controls,
            play,
            now,
            progress,
            end,
            volume,
            volume_box,
            notice,
            notice_box,
        }
    }

    // --- acciones -----------------------------------------------------------

    /// Cambia la sesión y redibuja lo que haga falta.
    fn act(self: &Rc<Self>, change: impl FnOnce(&mut Session)) {
        change(&mut self.session.borrow_mut());
        self.sync();
    }

    pub fn search(self: &Rc<Self>, genre: &str, autoplay: bool) {
        self.open(Tab::Discover);
        self.act(|s| s.search(genre, autoplay));
    }

    fn chaos(self: &Rc<Self>) {
        self.open(Tab::Discover);
        self.act(Session::chaos);
    }

    fn open(self: &Rc<Self>, tab: Tab) {
        self.tab.set(tab);
        self.session.borrow_mut().local_filter.clear();
        // Avisa de que ha cambiado: que no haya nada prestado.
        self.entry.set_text("");
        self.act(|s| {
            if tab == Tab::Local {
                s.load_local();
            }
        });
        let current = self.session.borrow().current;
        if let (Tab::Queue, Some(i)) = (tab, current) {
            self.list
                .scroll_to(i as u32, gtk::ListScrollFlags::SELECT, None);
        }
    }

    fn like_playing(self: &Rc<Self>) {
        let playing = self.session.borrow().playing().cloned();
        if let Some(track) = playing {
            self.act(|s| s.toggle_like(&track));
        }
    }

    /// Para `connect_*`: la ventana no se retiene a sí misma.
    fn handler(self: &Rc<Self>, run: impl Fn(&Rc<View>) + 'static) -> impl Fn() + 'static {
        let weak = Rc::downgrade(self);
        move || {
            if let Some(view) = weak.upgrade() {
                run(&view);
            }
        }
    }

    fn connect(self: &Rc<Self>) {
        for (name, run) in [
            ("caos", View::chaos as fn(&Rc<View>)),
            ("me-gusta", View::like_playing),
            ("anterior", |v| v.act(Session::previous)),
            ("siguiente", |v| v.act(Session::next)),
            ("pausa", |v| v.act(Session::toggle_pause)),
        ] {
            let action = gio::SimpleAction::new(name, None);
            let handler = self.handler(run);
            action.connect_activate(move |_, _| handler());
            self.window.add_action(&action);
        }
        for (section, (tab, _)) in self.sections.iter().zip(TABS) {
            let handler = self.handler(move |v| v.open(tab));
            section.button.connect_clicked(move |_| handler());
        }
        for (i, genre) in GENRES.into_iter().enumerate() {
            let chip = self.genres.child_at_index(i as i32).and_then(|c| c.child());
            if let Some(chip) = chip.and_downcast::<gtk::Button>() {
                let handler = self.handler(move |v| v.search(genre, false));
                chip.connect_clicked(move |_| handler());
            }
        }

        let handler = self.handler(|v| {
            let text = v.entry.text();
            if v.tab.get() != Tab::Local && !text.trim().is_empty() {
                v.search(text.trim(), false);
            }
            v.list.grab_focus();
        });
        self.entry.connect_activate(move |_| handler());
        let handler = self.handler(|v| {
            if v.tab.get() == Tab::Local {
                let text = v.entry.text();
                v.act(|s| s.local_filter = text.into());
            }
        });
        self.entry.connect_changed(move |_| handler());

        // `change-value` solo salta si lo mueve una persona.
        let weak = Rc::downgrade(self);
        self.progress.connect_change_value(move |_, _, part| {
            if let Some(view) = weak.upgrade() {
                view.act(|s| s.seek_to(part.clamp(0.0, 1.0)));
            }
            glib::Propagation::Proceed
        });
        let weak = Rc::downgrade(self);
        self.volume.connect_change_value(move |_, _, volume| {
            if let Some(view) = weak.upgrade() {
                view.act(|s| s.set_volume(volume));
            }
            glib::Propagation::Stop
        });

        self.connect_list();
        self.connect_keys();

        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            let weak = weak.clone();
            if let Some(surface) = window.surface() {
                surface.connect_layout(move |_, width, _| {
                    if let Some(view) = weak.upgrade() {
                        view.set_narrow(width < NARROW);
                    }
                });
            }
        });
    }

    fn connect_list(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.list.connect_activate(move |_, position| {
            if let Some(view) = weak.upgrade() {
                let tab = view.tab.get();
                view.act(|s| s.play(tab, position as usize));
            }
        });

        let factory = gtk::SignalListItemFactory::new();
        let weak = Rc::downgrade(self);
        factory.connect_setup(move |_, item| {
            let (Some(view), Some(item)) = (weak.upgrade(), item.downcast_ref::<gtk::ListItem>())
            else {
                return;
            };
            let row = Row::new();
            item.set_child(Some(&row.root));

            let (weak_view, weak_item) = (weak.clone(), item.downgrade());
            row.like.connect_clicked(move |_| {
                if let (Some(view), Some(item)) = (weak_view.upgrade(), weak_item.upgrade())
                    && let Some(track) = track_of(&item)
                {
                    view.act(|s| s.toggle_like(&track));
                }
            });
            let (weak_view, weak_item) = (weak.clone(), item.downgrade());
            row.queue.connect_clicked(move |_| {
                if let (Some(view), Some(item)) = (weak_view.upgrade(), weak_item.upgrade())
                    && let Some(track) = track_of(&item)
                {
                    let position = item.position() as usize;
                    match view.tab.get() {
                        Tab::Queue => view.act(|s| s.remove_from_queue(position)),
                        _ => view.act(|s| s.enqueue(track)),
                    }
                }
            });
            view.rows.borrow_mut().push((item.clone(), row));
        });
        let weak = Rc::downgrade(self);
        factory.connect_bind(move |_, item| {
            let (Some(view), Some(item)) = (weak.upgrade(), item.downcast_ref::<gtk::ListItem>())
            else {
                return;
            };
            let rows = view.rows.borrow();
            if let (Some((_, row)), Some(track)) =
                (rows.iter().find(|(i, _)| i == item), track_of(item))
            {
                row.show(&track, view.tab.get() == Tab::Queue);
                view.mark(&view.session.borrow(), item, row, &track);
            }
        });
        let weak = Rc::downgrade(self);
        factory.connect_teardown(move |_, item| {
            if let (Some(view), Some(item)) = (weak.upgrade(), item.downcast_ref::<gtk::ListItem>())
            {
                view.rows.borrow_mut().retain(|(i, _)| i != item);
            }
        });
        self.list.set_factory(Some(&factory));
    }

    /// Las mismas teclas que en la terminal, salvo mientras se escribe.
    fn connect_keys(self: &Rc<Self>) {
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            let Some(view) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            if modifiers.contains(gdk::ModifierType::CONTROL_MASK) && key == gdk::Key::q {
                view.window.close();
                return glib::Propagation::Stop;
            }
            let shortcut = gdk::ModifierType::CONTROL_MASK
                | gdk::ModifierType::ALT_MASK
                | gdk::ModifierType::SUPER_MASK;
            if modifiers.intersects(shortcut) {
                return glib::Propagation::Proceed;
            }
            let is_typing = gtk::prelude::GtkWindowExt::focus(&view.window)
                .is_some_and(|w| w.is::<gtk::Text>());
            if view.key(key, is_typing) {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.window.add_controller(keys);
    }

    /// Devuelve si la tecla era de Menta.
    fn key(self: &Rc<Self>, key: gdk::Key, is_typing: bool) -> bool {
        if is_typing {
            if key == gdk::Key::Escape {
                self.entry.set_text("");
                self.list.grab_focus();
            }
            return key == gdk::Key::Escape;
        }
        match key {
            gdk::Key::slash | gdk::Key::KP_Divide => {
                if matches!(self.tab.get(), Tab::Queue | Tab::Likes) {
                    self.open(Tab::Discover);
                }
                self.entry.grab_focus();
            }
            gdk::Key::c => self.chaos(),
            gdk::Key::m => self.like_playing(),
            gdk::Key::n => self.act(Session::next),
            gdk::Key::p => self.act(Session::previous),
            gdk::Key::space => self.act(Session::toggle_pause),
            gdk::Key::Left => self.act(|s| s.seek(-10)),
            gdk::Key::Right => self.act(|s| s.seek(10)),
            gdk::Key::plus | gdk::Key::KP_Add => self.act(|s| s.set_volume(s.volume + 5.0)),
            gdk::Key::minus | gdk::Key::KP_Subtract => self.act(|s| s.set_volume(s.volume - 5.0)),
            _ => match key.to_unicode() {
                Some(n @ '1'..='4') => self.open(TABS[n as usize - '1' as usize].0),
                _ => return false,
            },
        }
        true
    }

    fn set_narrow(&self, is_narrow: bool) {
        if self.logo.is_visible() != is_narrow {
            return;
        }
        self.logo.set_visible(!is_narrow);
        self.art
            .set_visible(!is_narrow && !self.cover_id.borrow().is_empty());
        for section in &self.sections {
            section.name.set_visible(!is_narrow);
            section.count.set_visible(!is_narrow);
        }
        self.volume_box.set_visible(!is_narrow);
        // El hueco que deja el nombre al esconderse.
        self.menu.set_margin_top(if is_narrow { 12 } else { 0 });
        self.sidebar
            .set_width_request(if is_narrow { -1 } else { SIDEBAR });
    }

    // --- dibujar ------------------------------------------------------------

    fn sync(self: &Rc<Self>) {
        let notice = std::mem::take(&mut self.session.borrow_mut().notice);
        if !notice.is_empty() {
            self.show_notice(&notice);
        }
        let session = self.session.borrow();
        self.sync_header(&session);
        self.sync_list(&session);
        self.sync_player(&session);
        self.sync_cover(&session);
        if session.is_playing() && !self.is_ticking.replace(true) {
            self.start_clock();
        }
    }

    /// Un aviso por segundo, solo mientras suena.
    fn start_clock(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::timeout_add_seconds_local(1, move || {
            let Some(view) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let mut session = view.session.borrow_mut();
            if session.is_playing() {
                session.tick();
                glib::ControlFlow::Continue
            } else {
                view.is_ticking.set(false);
                glib::ControlFlow::Break
            }
        });
    }

    fn show_notice(self: &Rc<Self>, text: &str) {
        self.notice.set_text(text);
        self.notice_box.set_reveal_child(true);
        let weak = Rc::downgrade(self);
        let timer = glib::timeout_add_local_once(Duration::from_secs(4), move || {
            if let Some(view) = weak.upgrade() {
                view.notice_timer.take();
                view.notice_box.set_reveal_child(false);
            }
        });
        if let Some(old) = self.notice_timer.replace(Some(timer)) {
            old.remove();
        }
    }

    fn sync_header(&self, s: &Session) {
        let tab = self.tab.get();
        for (section, (this, _)) in self.sections.iter().zip(TABS) {
            toggle_class(&section.button, "abierta", this == tab);
            let count = match this {
                Tab::Queue => s.queue.len(),
                Tab::Likes => s.likes.len(),
                _ => 0,
            };
            section.count.set_text(&if count > 0 {
                count.to_string()
            } else {
                String::new()
            });
        }
        let total = s.tracks(tab).len();
        let songs = if total == 1 {
            "1 canción".into()
        } else {
            format!("{total} canciones")
        };
        let (title, detail) = match tab {
            Tab::Discover if s.genre.is_empty() => {
                ("Descubrir", "Música que casi nadie ha oído".into())
            }
            Tab::Discover if s.is_searching => (s.genre.as_str(), "Buscando…".into()),
            Tab::Discover => (s.genre.as_str(), format!("{songs} por descubrir")),
            Tab::Queue => ("Cola", songs),
            Tab::Likes => ("Me gusta", songs),
            Tab::Local => ("Mi música", songs),
        };
        self.title.set_text(title);
        self.detail.set_text(&detail);
        self.entry.set_placeholder_text(Some(if tab == Tab::Local {
            "Filtrar"
        } else {
            "Buscar un género"
        }));
    }

    fn sync_list(&self, s: &Session) {
        let tab = self.tab.get();
        let tracks = s.tracks(tab);
        let is_busy = tab == Tab::Discover && s.is_searching;
        let is_empty = tracks.is_empty() || is_busy;
        if is_empty {
            let is_start = tab == Tab::Discover && !is_busy;
            self.skull.set_visible(tab == Tab::Discover);
            self.genres.set_visible(is_start);
            self.message.set_text(match tab {
                Tab::Discover if is_busy => "Rebuscando en lo que casi nadie escucha…",
                Tab::Discover => "Elige un género, escribe el tuyo o deja que decida el Caos",
                Tab::Queue => "La cola está vacía. Pulsa + en una canción para añadirla",
                Tab::Likes => "Aquí aparecerán las canciones que marques con ♡",
                Tab::Local if s.local_state != LocalState::Ready => "Leyendo tu música…",
                Tab::Local if !s.local_filter.is_empty() => "Ninguna canción coincide",
                Tab::Local => "No hay canciones en tu carpeta Música",
            });
        }
        self.body
            .set_visible_child_name(if is_empty { "vacio" } else { "lista" });

        let same = {
            let shown = self.shown.borrow();
            shown.len() == tracks.len() && shown.iter().zip(&tracks).all(|(id, t)| *id == t.id)
        };
        if same {
            for (item, row) in self.rows.borrow().iter() {
                if let Some(track) = track_of(item) {
                    row.show(&track, tab == Tab::Queue);
                    self.mark(s, item, row, &track);
                }
            }
        } else {
            self.shown
                .replace(tracks.iter().map(|t| t.id.clone()).collect());
            let objects: Vec<_> = tracks
                .into_iter()
                .map(|t| BoxedAnyObject::new(t.clone()))
                .collect();
            self.items.splice(0, self.items.n_items(), &objects);
        }
    }

    fn mark(&self, s: &Session, item: &gtk::ListItem, row: &Row, track: &Track) {
        // En la cola puede haber repetidas: manda la posición.
        let is_playing = match self.tab.get() {
            Tab::Queue => s.current == Some(item.position() as usize),
            _ => s.playing().is_some_and(|t| t.id == track.id),
        };
        row.mark(is_playing, s.liked.contains(&track.id));
    }

    fn sync_player(&self, s: &Session) {
        let track = s.playing();
        self.song
            .set_text(track.map_or("Nada sonando", |t| &t.title));
        self.artist.set_text(track.map_or("", |t| &t.artist));
        self.artist
            .set_visible(track.is_some_and(|t| !t.artist.is_empty()));
        self.window.set_title(Some(&match track {
            Some(t) => format!("{} — Hierbabuena", t.title),
            None => "Hierbabuena".into(),
        }));
        for widget in [
            self.like.upcast_ref::<gtk::Widget>(),
            self.controls.upcast_ref(),
            self.progress.upcast_ref(),
        ] {
            widget.set_sensitive(track.is_some());
        }
        show_like(&self.like, track.is_some_and(|t| s.liked.contains(&t.id)));
        self.play.set_icon_name(if s.is_playing() {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        });
        let duration = if track.is_some() { s.duration } else { 0.0 };
        self.end.set_text(&clock(duration as u32));
        self.volume.set_value(s.volume);
        self.sync_clock(s);
    }

    fn sync_clock(&self, s: &Session) {
        self.now.set_text(&clock(s.position as u32));
        let part = if s.duration > 0.0 {
            s.position / s.duration
        } else {
            0.0
        };
        self.progress.set_value(part);
    }

    fn sync_cover(self: &Rc<Self>, s: &Session) {
        let Some(track) = s.playing() else {
            self.cover_id.borrow_mut().clear();
            self.art.set_visible(false);
            return;
        };
        if *self.cover_id.borrow() == track.id {
            return;
        }
        self.cover_id.replace(track.id.clone());
        self.art.set_visible(self.logo.is_visible());
        let (weak, track) = (Rc::downgrade(self), track.clone());
        glib::spawn_future_local(async move {
            let id = track.id.clone();
            let image = gio::spawn_blocking(move || cover::load(&track))
                .await
                .ok()
                .flatten();
            if let Some(view) = weak.upgrade()
                && *view.cover_id.borrow() == id
            {
                view.show_cover(image);
            }
        });
    }

    fn show_cover(&self, image: Option<Vec<u8>>) {
        // Se reduce al leerla: a tamaño completo puede pesar decenas de MB.
        let size = COVER * self.window.scale_factor();
        let picture = image.and_then(|bytes| {
            let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes));
            Pixbuf::from_stream_at_scale(&stream, size, size, true, gio::Cancellable::NONE).ok()
        });
        self.art.set_visible_child_name(if picture.is_some() {
            "caratula"
        } else {
            "dibujo"
        });
        self.cover
            .set_paintable(picture.map(|p| gdk::Texture::for_pixbuf(&p)).as_ref());
    }
}

fn track_of(item: &gtk::ListItem) -> Option<Track> {
    let object = item.item().and_downcast::<BoxedAnyObject>()?;
    let track = object.borrow::<Track>().clone();
    Some(track)
}
