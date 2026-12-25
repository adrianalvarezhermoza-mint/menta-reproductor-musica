//! La ventana. `Session` decide; aquí se dibuja y se traducen clics y teclas.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use futures_channel::mpsc;
use futures_util::StreamExt;
use gtk::{Align, Orientation, gdk, gio, glib, glib::BoxedAnyObject, prelude::*};
use menta_core::{
    Track, cover,
    player::Event,
    sections::SectionId,
    session::{Changed, LocalState, Session, Sort, Tab, Update},
    store::Store,
};

use crate::{
    backdrop::Backdrop,
    covers::{self, Covers},
    home::{Act, Action, Home, shuffle_button},
    icon::{self, Icon},
    lyrics::Panel,
    more::MoreView,
    row::{Row, show_like},
    theme::{self, Base, Style, Theme},
    ui::{
        any_hue, ascii, button, clock, column, hour, label, line, margins, scroller, set_ascii,
        toggle_class,
    },
};

const SKULL: &str = include_str!("../../menta/art/calavera.txt");
const HELLO: &str = include_str!("../assets/hola.txt");
const LOGO: &[u8] = include_bytes!("../assets/icono.png");
const ART_LIKES: &str = include_str!("../assets/favoritos.txt");
const ART_LISTS: &str = include_str!("../assets/lista.txt");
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
/// Por debajo de este ancho, la barra lateral se queda en iconos.
const NARROW: i32 = 860;
/// Por debajo de este alto, el logotipo encoge y se esconde el dibujo.
const LOW: i32 = 700;
const NOW_COVER: i32 = 48;
/// Carátula grande de la barra lateral, y su tamaño en ventanas bajas.
const DOCK_COVER: i32 = 190;
const DOCK_COVER_LOW: i32 = 140;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Search,
    Library,
    Cyber,
    More,
}

const SORTS: [(Sort, &str); 3] = [
    (Sort::Recent, "Recientes"),
    (Sort::Title, "Título"),
    (Sort::Artist, "Artista"),
];

const NAV: [(Page, &str, &str); 3] = [
    (Page::Home, "Inicio", icon::HOME),
    (Page::Search, "Buscar", icon::SEARCH),
    (Page::Library, "Biblioteca", icon::LIBRARY),
];
const SHELVES: [(Tab, &str); 3] = [
    (Tab::Likes, "Favoritos"),
    (Tab::Local, "Mi música"),
    (Tab::Queue, "Cola"),
];

struct NavItem {
    button: gtk::Button,
    name: gtk::Label,
}

pub struct View {
    session: RefCell<Session>,
    covers: Rc<Covers>,
    style: Style,
    theme: Cell<Theme>,
    cover_color: Cell<Option<[u8; 3]>>,
    page: Cell<Page>,
    /// Lista abierta en Buscar o Biblioteca.
    tab: Cell<Tab>,
    /// Ids de lo que enseña la lista, para no rehacerla si no ha cambiado.
    shown: RefCell<Vec<String>>,
    /// Canción de la carátula del reproductor.
    cover_id: RefCell<String>,
    is_ticking: Cell<bool>,
    is_narrow: Cell<bool>,
    height: Cell<i32>,
    shows_dock: Cell<bool>,
    is_solid: Cell<bool>,
    notice_timer: RefCell<Option<glib::SourceId>>,
    rows: RefCell<Vec<(gtk::ListItem, Row)>>,

    pub window: gtk::ApplicationWindow,
    sheet: gtk::Box,
    // Barra lateral
    sidebar: gtk::Box,
    logo: gtk::Box,
    logo_icon: gtk::Image,
    hello: gtk::Label,
    nav: Vec<NavItem>,
    likes_count: gtk::Label,
    tastes_box: gtk::Box,
    tastes: gtk::Label,
    tastes_entry: gtk::Entry,
    tastes_editor: gtk::Popover,
    dock: gtk::Box,
    dock_cover: gtk::Overlay,
    dock_picture: gtk::Picture,
    dock_source: gtk::Label,
    theme_options: Vec<(&'static str, gtk::Button)>,
    personalize: gtk::MenuButton,
    personalize_text: gtk::Label,
    swatch: gtk::Box,
    surprise: gtk::Button,
    surprise_text: gtk::Label,
    surprise_hint: gtk::Label,
    glass: gtk::Switch,
    glass_hint: gtk::Label,
    // Contenido
    pages: gtk::Stack,
    home: Home,
    more: MoreView,
    kicker: gtk::Label,
    play_all: gtk::Button,
    random: gtk::Button,
    sorts: gtk::Box,
    title: gtk::Label,
    detail: gtk::Label,
    entry: gtk::Entry,
    shelves: gtk::Box,
    body: gtk::Stack,
    skull: gtk::Label,
    card: gtk::Box,
    facts: gtk::Label,
    big_heart: Icon,
    message: gtk::Label,
    genres: gtk::FlowBox,
    items: gio::ListStore,
    list: gtk::ListView,
    lyrics: Rc<Panel>,
    // Reproductor
    now_cover: gtk::Overlay,
    now_picture: gtk::Picture,
    song: gtk::Label,
    artist: gtk::Label,
    like: gtk::Button,
    heart: Icon,
    controls: gtk::Box,
    play: Icon,
    now: gtk::Label,
    progress: gtk::Scale,
    end: gtk::Label,
    shuffle: gtk::Button,
    lyrics_button: gtk::Button,
    eye: Icon,
    eye_button: gtk::Button,
    speaker: Icon,
    volume: gtk::Scale,
    volume_box: gtk::Box,
    notice: gtk::Label,
    notice_box: gtk::Revealer,
}

/// Para las señales: hace algo con la ventana, si sigue abierta.
type Later = Rc<RefCell<std::rc::Weak<View>>>;

fn later(slot: &Later, run: impl Fn(&Rc<View>) + 'static) -> impl Fn() + 'static {
    let slot = slot.clone();
    move || {
        let view = slot.borrow().upgrade();
        if let Some(view) = view {
            run(&view);
        }
    }
}

fn on_click(button: &gtk::Button, slot: &Later, run: impl Fn(&Rc<View>) + 'static) {
    let run = later(slot, run);
    button.connect_clicked(move |_| run());
}

fn slider(max: f64) -> gtk::Scale {
    let scale = gtk::Scale::with_range(Orientation::Horizontal, 0.0, max, max / 100.0);
    scale.set_focusable(false);
    scale.set_valign(Align::Center);
    scale
}

impl View {
    pub fn new(app: &gtk::Application, store: Store, silent: bool) -> Rc<View> {
        let (tx, mut updates) = mpsc::unbounded::<Update>();
        let session = Session::new(store, silent, move |update| {
            let _ = tx.unbounded_send(update);
        });
        let slot = Later::default();
        let view = Rc::new(View::build(app, session, &slot));
        slot.replace(Rc::downgrade(&view));
        view.connect();
        view.style
            .apply(view.theme.get(), None, view.is_solid.get());
        if view
            .session
            .borrow()
            .setting("letras")
            .is_some_and(|v| v == "si")
        {
            view.lyrics.root.set_visible(true);
        }
        view.act(|s| s.load_home(hour(), false));
        gio::spawn_blocking(cover::clean_cache);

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

    fn build(app: &gtk::Application, session: Session, slot: &Later) -> View {
        let style = Style::install();
        let theme = session
            .setting("tema")
            .and_then(|t| Theme::parse(&t))
            .unwrap_or(theme::DEFAULT);

        let is_solid = session.setting("transparencia").is_some_and(|v| v == "no");
        let shows_dock = session.setting("caratula").is_none_or(|v| v != "no");

        // --- barra lateral
        let logo_icon = gtk::Image::from_paintable(
            gdk::Texture::from_bytes(&glib::Bytes::from_static(LOGO))
                .ok()
                .as_ref(),
        );
        logo_icon.add_css_class("icono-app");
        logo_icon.set_overflow(gtk::Overflow::Hidden);
        logo_icon.set_halign(Align::Center);
        let hello = ascii(HELLO, &["arte"]);
        let logo = column(7);
        logo.append(&logo_icon);
        logo.append(
            &gtk::Label::builder()
                .label("Menta")
                .css_classes(["logo"])
                .build(),
        );
        logo.append(&hello);

        // La tarjeta «Sonando desde…» ocupa el sitio del logo mientras hay música.
        let (dock_cover, dock_picture) = covers::placeholder(DOCK_COVER);
        let dock_source = label("", &["tenue"]);
        let dot = gtk::Box::builder()
            .css_classes(["punto"])
            .valign(Align::Center)
            .build();
        let dock_title = line(6);
        dock_title.set_margin_start(4);
        dock_title.append(&dot);
        dock_title.append(&dock_source);
        let dock = column(6);
        dock.add_css_class("sonando");
        dock.set_visible(false);
        dock.append(&dock_title);
        dock.append(&dock_cover);

        let menu = column(4);
        let likes_count = label("", &["tenue"]);
        let nav = NAV
            .iter()
            .enumerate()
            .map(|(i, &(page, name, path))| {
                let content = line(12);
                content.append(&Icon::new(path, 20));
                let name = gtk::Label::builder()
                    .label(name)
                    .xalign(0.0)
                    .hexpand(true)
                    .build();
                content.append(&name);
                if page == Page::Library {
                    content.append(&likes_count);
                }
                let button = gtk::Button::builder()
                    .child(&content)
                    .css_classes(["nav"])
                    .tooltip_text(format!("{} (tecla {})", NAV[i].1, i + 1))
                    .focusable(false)
                    .build();
                on_click(&button, slot, move |v| v.go(page));
                menu.append(&button);
                NavItem { button, name }
            })
            .collect();

        let tastes = gtk::Label::builder()
            .css_classes(["tenue"])
            .xalign(0.0)
            .wrap(true)
            .lines(2)
            .max_width_chars(1)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let tastes_box = column(4);
        tastes_box.add_css_class("gustos");
        tastes_box.append(&label("Tus gustos", &["fuerte"]));
        tastes_box.append(&tastes);
        let tastes_entry = gtk::Entry::builder()
            .placeholder_text("city pop, dub, shoegaze")
            .width_chars(28)
            .build();
        let form = column(8);
        form.append(&label("Tus géneros, separados por comas", &["fuerte"]));
        form.append(&tastes_entry);
        form.append(&label(
            "Intro guarda. Vacío: los deduzco de tus ♥.",
            &["tenue"],
        ));
        let tastes_editor = gtk::Popover::builder()
            .child(&form)
            .position(gtk::PositionType::Top)
            .build();
        let edit = gtk::MenuButton::builder()
            .child(&gtk::Label::new(Some("Editar")))
            .css_classes(["editar"])
            .halign(Align::Start)
            .popover(&tastes_editor)
            .focusable(false)
            .build();
        tastes_box.append(&edit);

        let options = column(2);
        options.set_width_request(256);
        let caption = label("TEMA", &["rotulo-menor"]);
        caption.set_margin_bottom(6);
        options.append(&caption);
        let mut theme_options = Vec::new();
        for (name, text) in [
            ("menta", "Claro Menta"),
            ("oscuro", "Oscuro Premium"),
            ("neon", "Neón Medio"),
            ("sistema", "Como el escritorio"),
        ] {
            let content = line(12);
            let sample = gtk::Box::builder()
                .css_classes(["muestra", "grande", name])
                .valign(Align::Center)
                .build();
            content.append(&sample);
            content.append(&label(text, &[]));
            let option = gtk::Button::builder()
                .child(&content)
                .css_classes(["opcion"])
                .focusable(false)
                .build();
            on_click(&option, slot, move |v| v.choose_theme(name));
            options.append(&option);
            theme_options.push((name, option));
        }
        let surprise = button(&Icon::new(icon::SPARK, 16), "", &["sorpresa"], "");
        surprise.set_margin_top(6);
        let surprise_text = gtk::Label::new(None);
        if let Some(content) = surprise.child().and_downcast::<gtk::Box>() {
            content.append(&surprise_text);
        }
        on_click(&surprise, slot, |v| v.choose_theme("sorpresa"));
        options.append(&surprise);
        let surprise_hint = label("", &["tenue"]);
        surprise_hint.set_xalign(0.5);
        surprise_hint.set_margin_top(6);
        options.append(&surprise_hint);
        let glass = gtk::Switch::builder()
            .active(!is_solid)
            .valign(Align::Center)
            .focusable(false)
            .build();
        let names = column(1);
        names.set_hexpand(true);
        names.append(&label("Transparencia", &["fuerte"]));
        let glass_hint = label("", &["tenue"]);
        names.append(&glass_hint);
        let row = line(12);
        row.add_css_class("interruptor");
        row.append(&names);
        row.append(&glass);
        options.append(&row);
        let themes = gtk::Popover::builder()
            .child(&options)
            .position(gtk::PositionType::Top)
            .build();
        let personalize_text = label("Personalizar", &[]);
        let content = line(12);
        content.append(&Icon::new(icon::PALETTE, 20));
        content.append(&personalize_text);
        personalize_text.set_hexpand(true);
        let swatch = gtk::Box::builder()
            .css_classes(["muestra"])
            .valign(Align::Center)
            .build();
        content.append(&swatch);
        let personalize = gtk::MenuButton::builder()
            .child(&content)
            .popover(&themes)
            .focusable(false)
            .tooltip_text("Colores de la ventana")
            .build();

        let foot = column(8);
        foot.set_valign(Align::End);
        foot.set_vexpand(true);
        foot.append(&tastes_box);
        foot.append(&personalize);
        let sidebar = column(18);
        margins(&sidebar, 15);
        sidebar.append(&logo);
        sidebar.append(&dock);
        sidebar.append(&menu);
        sidebar.append(&foot);
        let sidebar_card = column(0);
        sidebar_card.add_css_class("cristal");
        // Sin esto hereda las ganas de crecer de sus botones.
        sidebar_card.set_hexpand(false);
        sidebar_card.append(&sidebar);

        // --- portada
        let run = slot.clone();
        let act: Act = Rc::new(move |action| {
            let view = run.borrow().upgrade();
            if let Some(view) = view {
                view.home_action(action);
            }
        });
        let home = Home::new(act.clone());
        let more = MoreView::new(&act);

        // --- Buscar y Biblioteca
        let kicker = label("Tu Biblioteca", &["acento", "medio"]);
        let (title, detail) = (label("", &["titulo"]), label("", &["tenue"]));
        let names = column(2);
        names.set_hexpand(true);
        names.append(&kicker);
        names.append(&title);
        names.append(&detail);
        let random = shuffle_button();
        random.set_valign(Align::End);
        on_click(&random, slot, View::play_list_shuffled);
        let play_all = button(
            &Icon::filled(icon::PLAY, 15),
            "Reproducir",
            &["principal"],
            "Reproducir la lista desde el principio",
        );
        play_all.set_valign(Align::End);
        on_click(&play_all, slot, |v| v.act(|s| s.play(v.tab.get(), 0)));
        let heading = line(9);
        heading.append(&names);
        heading.append(&random);
        heading.append(&play_all);

        let shelves = line(4);
        for (tab, _) in SHELVES {
            let shelf = gtk::Button::builder()
                .css_classes(["pestana"])
                .focusable(false)
                .build();
            on_click(&shelf, slot, move |v| v.open(tab));
            shelves.append(&shelf);
        }

        let entry = gtk::Entry::builder()
            .valign(Align::Center)
            .primary_icon_name("system-search-symbolic")
            .primary_icon_activatable(false)
            .build();
        let sorts = line(4);
        for (sort, name) in SORTS {
            let button = gtk::Button::builder()
                .label(name)
                .css_classes(["orden"])
                .valign(Align::Center)
                .focusable(false)
                .build();
            on_click(&button, slot, move |v| v.act(|s| s.library_sort = sort));
            sorts.append(&button);
        }
        let tools = line(8);
        tools.append(&entry);
        tools.append(&sorts);
        let header = column(14);
        margins(&header, 22);
        header.set_margin_start(32);
        header.set_margin_bottom(10);
        header.append(&heading);
        header.append(&shelves);
        header.append(&tools);

        let items = gio::ListStore::new::<BoxedAnyObject>();
        let selection = gtk::SingleSelection::new(Some(items.clone()));
        let list = gtk::ListView::builder().model(&selection).build();
        let list_scroll = scroller(&list);
        list_scroll.set_margin_start(14);
        list_scroll.set_margin_end(8);
        list_scroll.set_margin_bottom(8);

        let skull = ascii(SKULL, &["calavera"]);
        let message = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .max_width_chars(40)
            .css_classes(["suave"])
            .build();
        let genres = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .max_children_per_line(8)
            .column_spacing(6)
            .row_spacing(6)
            .halign(Align::Start)
            .build();
        for genre in GENRES {
            let chip = gtk::Button::builder()
                .label(genre)
                .css_classes(["pildora"])
                .build();
            on_click(&chip, slot, move |v| v.search(genre, false));
            genres.append(&chip);
        }
        let facts = gtk::Label::builder()
            .css_classes(["ficha"])
            .xalign(0.0)
            .use_markup(true)
            .build();
        let colors = line(0);
        for i in 0..7 {
            let color = gtk::Box::builder()
                .css_classes(["color", &format!("c{i}")])
                .build();
            colors.append(&color);
        }
        let card = column(8);
        card.set_valign(Align::Center);
        card.append(&facts);
        card.append(&colors);
        let side = column(12);
        side.set_valign(Align::Center);
        let big_heart = Icon::new(icon::HEART, 32);
        big_heart.set_halign(Align::Start);
        big_heart.add_css_class("acento");
        side.append(&card);
        side.append(&big_heart);
        side.append(&message);
        let scene = line(32);
        scene.append(&skull);
        scene.append(&side);
        let empty = column(18);
        margins(&empty, 14);
        empty.set_margin_start(32);
        empty.append(&scene);
        empty.append(&genres);
        let body = gtk::Stack::builder().vexpand(true).build();
        // Con scroll propio: si la ventana es baja, no la obliga a crecer.
        body.add_named(&scroller(&empty), Some("vacio"));
        body.add_named(&list_scroll, Some("lista"));
        let lists = column(0);
        lists.append(&header);
        lists.append(&body);

        let pages = gtk::Stack::builder()
            .hexpand(true)
            .hhomogeneous(false)
            .build();
        for (child, name) in [
            (home.root.upcast_ref::<gtk::Widget>(), "inicio"),
            (lists.upcast_ref(), "listas"),
        ] {
            let glass = column(0);
            glass.add_css_class("cristal");
            glass.append(child);
            pages.add_named(&glass, Some(name));
        }
        pages.add_named(&home.cyber, Some("cyber"));
        pages.add_named(&more.root, Some("mas"));

        let seek = slot.clone();
        let shift = slot.clone();
        let lyrics = Rc::new(Panel::new(
            move |time| {
                let view = seek.borrow().upgrade();
                if let Some(view) = view {
                    view.act(|s| s.seek_seconds(time));
                }
            },
            move |seconds| {
                let view = shift.borrow().upgrade();
                if let Some(view) = view {
                    view.act(|s| s.shift_lyrics(seconds));
                }
            },
        ));
        lyrics.root.set_visible(false);
        on_click(&lyrics.close, slot, View::toggle_lyrics);

        // --- reproductor
        let (now_cover, now_picture) = covers::placeholder(NOW_COVER);
        now_cover.set_visible(false);
        let (song, artist) = (label("", &["fuerte"]), label("", &["tenue"]));
        let names = column(1);
        names.set_valign(Align::Center);
        names.append(&song);
        names.append(&artist);
        let heart = Icon::new(icon::HEART, 18);
        let like = button(&heart, "", &["corazon"], "");
        on_click(&like, slot, View::like_playing);
        let left = line(12);
        left.append(&now_cover);
        left.append(&names);
        left.append(&like);

        let previous = button(
            &Icon::filled(icon::PREVIOUS, 18),
            "",
            &["control"],
            "Anterior (p)",
        );
        on_click(&previous, slot, |v| v.act(Session::previous));
        let play = Icon::filled(icon::PLAY, 18);
        let play_button = button(&play, "", &["tocar"], "Pausa (espacio)");
        on_click(&play_button, slot, |v| v.act(Session::toggle_pause));
        let next = button(
            &Icon::filled(icon::NEXT, 18),
            "",
            &["control"],
            "Siguiente (n)",
        );
        on_click(&next, slot, |v| v.act(Session::next));
        let controls = line(14);
        controls.set_halign(Align::Center);
        for control in [&previous, &play_button, &next] {
            controls.append(control);
        }
        let time = |align| {
            gtk::Label::builder()
                .xalign(align)
                .width_chars(5)
                .css_classes(["tiempo"])
                .build()
        };
        let (now, end) = (time(1.0), time(0.0));
        let progress = slider(1.0);
        progress.set_hexpand(true);
        progress.set_width_request(120);
        let bar = line(6);
        bar.append(&now);
        bar.append(&progress);
        bar.append(&end);
        let middle = column(2);
        middle.set_hexpand(true);
        middle.set_valign(Align::Center);
        middle.append(&controls);
        middle.append(&bar);

        let shuffle = button(
            &Icon::new(icon::SHUFFLE, 18),
            "",
            &["control"],
            "Aleatorio (r)",
        );
        on_click(&shuffle, slot, View::shuffle);
        let lyrics_button = button(&Icon::new(icon::LYRICS, 18), "", &["control"], "Letras (l)");
        on_click(&lyrics_button, slot, View::toggle_lyrics);
        let eye = Icon::new(icon::EYE, 18);
        let eye_button = button(&eye, "", &["control"], "Carátula grande (v)");
        on_click(&eye_button, slot, View::toggle_dock);
        let volume = slider(100.0);
        volume.set_width_request(90);
        volume.set_tooltip_text(Some("Volumen (+ y -)"));
        let volume_box = line(6);
        let speaker = Icon::new(icon::VOLUME, 18);
        let mute = button(&speaker, "", &["control"], "Silenciar");
        on_click(&mute, slot, |v| {
            v.act(|s| s.set_volume(if s.volume > 0.0 { 0.0 } else { 70.0 }))
        });
        volume_box.append(&mute);
        volume_box.append(&volume);
        let right = line(6);
        right.set_halign(Align::End);
        right.append(&eye_button);
        right.append(&shuffle);
        right.append(&lyrics_button);
        right.append(&volume_box);

        song.set_max_width_chars(24);
        artist.set_max_width_chars(24);
        let player = gtk::CenterBox::new();
        player.set_start_widget(Some(&left));
        player.set_center_widget(Some(&middle));
        player.set_end_widget(Some(&right));
        margins(&player, 12);
        player.set_margin_start(16);
        player.set_margin_end(16);
        let player_card = column(0);
        player_card.add_css_class("cristal");
        player_card.append(&player);

        // --- todo junto
        let top = line(8);
        top.set_vexpand(true);
        top.append(&sidebar_card);
        top.append(&pages);
        top.append(&lyrics.root);
        let content = column(8);
        margins(&content, 8);
        content.append(&top);
        content.append(&player_card);
        let sheet = column(0);
        sheet.add_css_class("lamina");

        let notice = gtk::Label::builder()
            .css_classes(["aviso"])
            .wrap(true)
            .build();
        let notice_box = gtk::Revealer::builder()
            .child(&notice)
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .halign(Align::Center)
            .valign(Align::End)
            .margin_bottom(108)
            .can_target(false)
            .build();
        let overlay = gtk::Overlay::builder()
            .child(&Backdrop::new(&sheet))
            .build();
        // Encima y no dentro: el reloj obligaría a dibujar el fondo cada segundo.
        overlay.add_overlay(&content);
        overlay.set_measure_overlay(&content, true);
        overlay.add_overlay(&notice_box);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Hierbabuena")
            .default_width(1180)
            .default_height(720)
            .decorated(false)
            .child(&overlay)
            .build();

        View {
            session: RefCell::new(session),
            covers: Rc::default(),
            style,
            theme: Cell::new(theme),
            cover_color: Cell::new(None),
            page: Cell::new(Page::Home),
            tab: Cell::new(Tab::Discover),
            shown: RefCell::default(),
            cover_id: RefCell::default(),
            is_ticking: Cell::new(false),
            is_narrow: Cell::new(false),
            height: Cell::new(0),
            shows_dock: Cell::new(shows_dock),
            is_solid: Cell::new(is_solid),
            notice_timer: RefCell::default(),
            rows: RefCell::default(),
            window,
            sheet,
            sidebar: sidebar_card,
            logo,
            logo_icon,
            hello,
            nav,
            likes_count,
            tastes_box,
            tastes,
            tastes_entry,
            tastes_editor,
            dock,
            dock_cover,
            dock_picture,
            dock_source,
            theme_options,
            personalize,
            personalize_text,
            swatch,
            surprise,
            surprise_text,
            surprise_hint,
            glass,
            glass_hint,
            pages,
            home,
            more,
            kicker,
            play_all,
            random,
            sorts,
            title,
            detail,
            entry,
            shelves,
            body,
            skull,
            card,
            facts,
            big_heart,
            message,
            genres,
            items,
            list,
            lyrics,
            now_cover,
            now_picture,
            song,
            artist,
            like,
            heart,
            controls,
            play,
            now,
            progress,
            end,
            shuffle,
            lyrics_button,
            eye,
            eye_button,
            speaker,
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

    fn go(self: &Rc<Self>, page: Page) {
        match page {
            Page::Search => self.open(Tab::Discover),
            Page::Library if self.tab.get() == Tab::Discover => self.open(Tab::Likes),
            Page::Library => self.open(self.tab.get()),
            Page::Home | Page::Cyber | Page::More => {
                self.page.set(page);
                self.act(|s| {
                    if page == Page::Cyber {
                        s.load_section(SectionId::Cyber, hour(), false);
                    }
                });
            }
        }
    }

    fn open(self: &Rc<Self>, tab: Tab) {
        self.page.set(if tab == Tab::Discover {
            Page::Search
        } else {
            Page::Library
        });
        self.tab.set(tab);
        self.session.borrow_mut().library_filter.clear();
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

    pub fn search(self: &Rc<Self>, genre: &str, autoplay: bool) {
        self.open(Tab::Discover);
        self.act(|s| s.search(genre, autoplay));
    }

    fn go_back(self: &Rc<Self>) {
        let is_cyber = self.session.borrow().more.id == Some(SectionId::Cyber);
        self.go(if self.page.get() == Page::More && is_cyber {
            Page::Cyber
        } else {
            Page::Home
        });
    }

    /// Desde la portada se queda en ella; en las listas, enseña lo que encuentra.
    fn chaos(self: &Rc<Self>) {
        if self.page.get() == Page::Home {
            return self.act(Session::dive);
        }
        self.open(Tab::Discover);
        self.act(Session::chaos);
    }

    fn home_action(self: &Rc<Self>, action: Action) {
        match action {
            Action::Play(id, i) => {
                // Pulsar la que ya suena la pausa o la sigue.
                let is_current = {
                    let s = self.session.borrow();
                    let pressed = s.sections[id as usize].tracks.get(i).map(|t| &t.id);
                    pressed.is_some() && pressed == s.playing().map(|t| &t.id)
                };
                self.act(|s| {
                    if is_current {
                        s.toggle_pause()
                    } else {
                        s.play_section(id, i)
                    }
                });
            }
            Action::Shuffle(id) => {
                self.act(|s| s.play_shuffled(s.sections[id as usize].tracks.clone()))
            }
            Action::More(id) => {
                self.page.set(Page::More);
                self.act(|s| s.open_more(id, hour()));
            }
            Action::PlayMore(i) => {
                let is_current = {
                    let s = self.session.borrow();
                    let pressed = s.more.tracks.get(i).map(|t| &t.id);
                    pressed.is_some() && pressed == s.playing().map(|t| &t.id)
                };
                self.act(|s| {
                    if is_current {
                        s.toggle_pause()
                    } else {
                        s.play_more(i)
                    }
                });
            }
            Action::ShuffleMore => self.act(|s| s.play_shuffled(s.more.tracks.clone())),
            Action::LoadMore => self.act(|s| s.load_more(hour())),
            Action::Back => self.go_back(),
            Action::Tune(i) => self.act(|s| s.tune(i)),
            Action::Chaos => self.act(Session::dive),
            Action::Refresh => self.act(|s| s.load_home(hour(), true)),
            Action::OpenCyber => self.go(Page::Cyber),
            Action::CloseCyber => self.go(Page::Home),
        }
    }

    fn like_playing(self: &Rc<Self>) {
        let playing = self.session.borrow().playing().cloned();
        if let Some(track) = playing {
            self.act(|s| s.toggle_like(&track));
        }
    }

    fn visible_tracks(&self) -> Vec<Track> {
        match self.page.get() {
            Page::Home | Page::Cyber => return Vec::new(),
            Page::More => return self.session.borrow().more.tracks.clone(),
            Page::Search | Page::Library => {}
        }
        self.session
            .borrow()
            .tracks(self.tab.get())
            .into_iter()
            .cloned()
            .collect()
    }

    fn play_list_shuffled(self: &Rc<Self>) {
        let tracks = self.visible_tracks();
        self.act(|s| s.play_shuffled(tracks));
    }

    /// Si no suena nada, empieza la lista abierta en orden aleatorio.
    fn shuffle(self: &Rc<Self>) {
        let tracks = self.visible_tracks();
        if self.session.borrow().current.is_none() && !tracks.is_empty() {
            self.act(|s| s.play_shuffled(tracks));
        } else {
            self.act(Session::toggle_shuffle);
        }
    }

    fn toggle_lyrics(self: &Rc<Self>) {
        let is_open = !self.lyrics.root.get_visible();
        self.lyrics.root.set_visible(is_open);
        self.make_room();
        self.act(|s| s.set_setting("letras", if is_open { "si" } else { "no" }));
    }

    fn toggle_dock(self: &Rc<Self>) {
        let shows = !self.shows_dock.get();
        self.shows_dock.set(shows);
        self.act(|s| s.set_setting("caratula", if shows { "si" } else { "no" }));
    }

    /// Guarda los géneros escritos y pide una portada a su medida.
    fn save_tastes(self: &Rc<Self>) {
        let text = self.tastes_entry.text();
        self.tastes_editor.popdown();
        self.act(|s| {
            s.set_setting("gustos", text.trim());
            s.load_home(hour(), true);
        });
    }

    fn choose_theme(self: &Rc<Self>, name: &str) {
        let theme = match Theme::parse(name) {
            Some(theme) => theme,
            None => Theme::Surprise(any_hue(), self.theme.get().base()),
        };
        self.theme.set(theme);
        self.style
            .apply(theme, self.cover_color.get(), self.is_solid.get());
        self.act(|s| s.set_setting("tema", &theme.name()));
    }

    // --- señales ------------------------------------------------------------

    fn connect(self: &Rc<Self>) {
        let slot = Later::default();
        slot.replace(Rc::downgrade(self));

        let handler = later(&slot, |v| {
            let text = v.entry.text();
            if v.tab.get() == Tab::Discover && !text.trim().is_empty() {
                v.search(text.trim(), false);
            }
            v.list.grab_focus();
        });
        self.entry.connect_activate(move |_| handler());
        let handler = later(&slot, |v| {
            if v.tab.get() != Tab::Discover {
                let text = v.entry.text();
                v.act(|s| s.library_filter = text.into());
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

        let handler = later(&slot, View::save_tastes);
        self.tastes_entry.connect_activate(move |_| handler());
        let handler = later(&slot, |v| {
            let tastes = v.session.borrow().tastes().join(", ");
            v.tastes_entry.set_text(&tastes);
            v.tastes_entry.grab_focus();
        });
        self.tastes_editor.connect_show(move |_| handler());

        let weak = Rc::downgrade(self);
        self.glass.connect_active_notify(move |glass| {
            if let Some(view) = weak.upgrade() {
                view.is_solid.set(!glass.is_active());
                view.style.apply(
                    view.theme.get(),
                    view.cover_color.get(),
                    view.is_solid.get(),
                );
                let value = if glass.is_active() { "si" } else { "no" };
                view.act(|s| s.set_setting("transparencia", value));
            }
        });

        self.connect_list();
        self.connect_keys();

        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            let weak = weak.clone();
            if let Some(surface) = window.surface() {
                surface.connect_layout(move |_, width, height| {
                    if let Some(view) = weak.upgrade() {
                        view.fit(width, height);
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
                row.show(&track, view.tab.get() == Tab::Queue, &view.covers);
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
        if self.tastes_editor.is_visible() {
            return false;
        }
        if is_typing {
            if key == gdk::Key::Escape {
                self.entry.set_text("");
                self.list.grab_focus();
            }
            return key == gdk::Key::Escape;
        }
        match key {
            gdk::Key::slash | gdk::Key::KP_Divide => {
                let can_filter = matches!(self.tab.get(), Tab::Local | Tab::Likes);
                if self.page.get() != Page::Library || !can_filter {
                    self.open(Tab::Discover);
                }
                self.entry.grab_focus();
            }
            gdk::Key::Escape if matches!(self.page.get(), Page::Cyber | Page::More) => {
                self.go_back()
            }
            gdk::Key::c => self.chaos(),
            gdk::Key::l => self.toggle_lyrics(),
            gdk::Key::m => self.like_playing(),
            gdk::Key::r => self.shuffle(),
            gdk::Key::v => self.toggle_dock(),
            gdk::Key::n => self.act(Session::next),
            gdk::Key::p => self.act(Session::previous),
            gdk::Key::space => self.act(Session::toggle_pause),
            gdk::Key::Left => self.act(|s| s.seek(-10)),
            gdk::Key::Right => self.act(|s| s.seek(10)),
            gdk::Key::plus | gdk::Key::KP_Add => self.act(|s| s.set_volume(s.volume + 5.0)),
            gdk::Key::minus | gdk::Key::KP_Subtract => self.act(|s| s.set_volume(s.volume - 5.0)),
            gdk::Key::_1 => self.go(Page::Home),
            gdk::Key::_2 => self.go(Page::Search),
            gdk::Key::_3 => self.open(Tab::Likes),
            gdk::Key::_4 => self.open(Tab::Local),
            gdk::Key::_5 => self.open(Tab::Queue),
            _ => return false,
        }
        true
    }

    /// Se acomoda al hueco que le dé Sway.
    fn fit(&self, width: i32, height: i32) {
        self.height.set(height);
        let logo = if height < LOW { 64 } else { 112 };
        self.logo_icon.set_pixel_size(logo);
        self.hello.set_visible(height >= LOW);
        self.tastes_box
            .set_visible(height >= 560 && !self.is_narrow.get());
        self.arrange_dock();
        self.home.set_wide(width >= 1500);

        let is_narrow = width < NARROW;
        if self.is_narrow.replace(is_narrow) == is_narrow && self.sidebar.width_request() != -1 {
            return;
        }
        self.arrange_dock();
        for item in &self.nav {
            item.name.set_visible(!is_narrow);
            if let Some(content) = item.button.child() {
                content.set_halign(if is_narrow {
                    Align::Center
                } else {
                    Align::Fill
                });
            }
        }
        self.likes_count.set_visible(!is_narrow);
        self.personalize_text.set_visible(!is_narrow);
        self.swatch.set_visible(!is_narrow);
        self.tastes_box.set_visible(!is_narrow);
        self.volume_box.set_visible(!is_narrow);
        self.sidebar
            .set_width_request(if is_narrow { 0 } else { 240 });
        self.home.set_narrow(is_narrow);
        self.make_room();
        self.personalize.queue_resize();
    }

    /// La carátula grande o el logo: los dos no caben.
    fn arrange_dock(&self) {
        let (is_narrow, height) = (self.is_narrow.get(), self.height.get());
        let has_track = self.now_cover.get_visible();
        let shows = self.shows_dock.get() && has_track && !is_narrow && height >= 600;
        let size = if height < LOW {
            DOCK_COVER_LOW
        } else {
            DOCK_COVER
        };
        if let Some(back) = self.dock_cover.child() {
            back.set_size_request(size, size);
        }
        self.dock.set_visible(shows);
        self.logo.set_visible(!shows && !is_narrow);
    }

    /// En estrecho no caben las letras y la lista a la vez.
    fn make_room(&self) {
        let is_open = self.lyrics.root.get_visible();
        self.pages.set_visible(!(is_open && self.is_narrow.get()));
        self.lyrics.root.set_hexpand(self.is_narrow.get());
    }

    // --- dibujar ------------------------------------------------------------

    fn sync(self: &Rc<Self>) {
        let notice = std::mem::take(&mut self.session.borrow_mut().notice);
        if !notice.is_empty() {
            self.show_notice(&notice);
        }
        if self.lyrics.root.get_visible() {
            self.session.borrow_mut().load_lyrics();
        }
        let session = self.session.borrow();
        let page = self.page.get();
        self.pages.set_visible_child_name(match page {
            Page::Home => "inicio",
            Page::Cyber => "cyber",
            Page::More => "mas",
            Page::Search | Page::Library => "listas",
        });
        self.sync_sidebar(&session);
        if matches!(page, Page::Home | Page::Cyber) {
            self.home.sync(&session, &self.covers);
        } else if page == Page::More {
            self.more.sync(&session, &self.covers);
        } else {
            self.sync_header(&session);
            self.sync_list(&session);
        }
        self.sync_player(&session);
        self.sync_cover(&session);
        if self.lyrics.root.get_visible() {
            self.lyrics.sync(&session);
        }
        self.sync_clock(&session);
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

    fn sync_sidebar(&self, s: &Session) {
        let page = if matches!(self.page.get(), Page::Cyber | Page::More) {
            Page::Home
        } else {
            self.page.get()
        };
        for (item, (this, ..)) in self.nav.iter().zip(NAV) {
            toggle_class(&item.button, "abierta", this == page);
        }
        let likes = s.likes.len();
        self.likes_count.set_text(&if likes > 0 {
            likes.to_string()
        } else {
            String::new()
        });
        let tastes = s.tastes();
        self.tastes.set_text(&if tastes.is_empty() {
            "Marca canciones con ♥ y aprenderé qué géneros te van.".into()
        } else {
            tastes.join(" · ")
        });
        let theme = self.theme.get().name();
        for (name, option) in &self.theme_options {
            toggle_class(option, "puesta", theme.starts_with(name));
        }
        let is_surprise = matches!(self.theme.get(), Theme::Surprise(..));
        toggle_class(&self.surprise, "puesta", is_surprise);
        self.surprise_text.set_text(if is_surprise {
            "¡Otra sorpresa!"
        } else {
            "Sorpresa"
        });
        self.surprise_hint.set_text(match self.theme.get().base() {
            Base::Light => "Colores pastel claros al azar.",
            Base::Mid => "Tonos medios al azar con acento eléctrico.",
            Base::Dark => "Colores oscuros al azar: neón, cyberpunk…",
        });
        self.glass_hint.set_text(if self.is_solid.get() {
            "Colores sólidos y planos."
        } else {
            "Paneles translúcidos."
        });
    }

    fn sync_header(&self, s: &Session) {
        let tab = self.tab.get();
        let is_library = tab != Tab::Discover;
        self.kicker.set_visible(is_library);
        self.shelves.set_visible(is_library);
        let mut shelf = self.shelves.first_child().and_downcast::<gtk::Button>();
        for (this, name) in SHELVES {
            let Some(button) = shelf else { break };
            let count = match this {
                Tab::Likes => s.likes.len(),
                Tab::Local => s.local.len(),
                _ => s.queue.len(),
            };
            button.set_label(&if count > 0 {
                format!("{name}  {count}")
            } else {
                name.into()
            });
            toggle_class(&button, "puesta", this == tab);
            shelf = button.next_sibling().and_downcast();
        }
        let total = s.tracks(tab).len();
        let songs = if total == 1 {
            "1 canción".into()
        } else {
            format!("{total} canciones")
        };
        let (title, detail) = match tab {
            Tab::Discover if s.genre.is_empty() && !s.is_searching => {
                ("Buscar", "Música que casi nadie ha oído.".into())
            }
            Tab::Discover if s.is_searching => (s.genre.as_str(), "Buscando…".into()),
            Tab::Discover => (s.genre.as_str(), format!("{songs} por descubrir")),
            Tab::Likes => (
                "Favoritos",
                "Guardado solo en este equipo, sin cuentas.".into(),
            ),
            Tab::Local => ("Mi música", format!("{songs} de tu carpeta Música.")),
            Tab::Queue => ("Cola", songs),
        };
        self.title.set_text(title);
        self.detail.set_text(&detail);
        self.play_all.set_visible(is_library);
        self.play_all.set_sensitive(total > 0);
        self.random.set_visible(total > 0);

        // Con la lista vacía no hay nada que filtrar, salvo que sea por el filtro.
        let can_filter =
            matches!(tab, Tab::Likes | Tab::Local) && (total > 0 || !s.library_filter.is_empty());
        self.sorts.set_visible(can_filter);
        self.entry.set_visible(!is_library || can_filter);
        toggle_class(&self.entry, "buscador", !is_library);
        self.entry
            .set_width_request(if is_library || self.is_narrow.get() {
                190
            } else {
                480
            });
        self.entry.set_placeholder_text(Some(if is_library {
            "Filtrar…"
        } else {
            "Género, artista o canción…"
        }));
        let mut button = self.sorts.first_child();
        for (sort, _) in SORTS {
            let Some(this) = button else { break };
            // La carpeta no guarda fechas: de entrada va por artista.
            let is_folder = tab == Tab::Local;
            this.set_visible(!(is_folder && sort == Sort::Recent));
            let chosen = match s.library_sort {
                Sort::Recent if is_folder => Sort::Artist,
                chosen => chosen,
            };
            toggle_class(&this, "puesta", sort == chosen);
            button = this.next_sibling();
        }
    }

    /// La ficha de Buscar, al estilo de fastfetch.
    fn facts(&self, s: &Session) -> String {
        let likes = format!("{} favoritos, {} en la cola", s.likes.len(), s.queue.len());
        let rows = [
            ("Versión", env!("CARGO_PKG_VERSION")),
            ("Motor", "Rust · GTK 4"),
            ("Audio", "mpv (completo)"),
            ("Datos", "Audius"),
            ("Letras", "LRCLIB"),
            ("Tema", self.theme.get().label()),
            ("Biblioteca", likes.as_str()),
        ];
        let mut text = format!("<b>menta@escritorio</b>\n{}", "-".repeat(20));
        for (name, value) in rows {
            text.push_str(&format!("\n<b>{name}</b>: {value}"));
        }
        text
    }

    fn sync_list(&self, s: &Session) {
        let tab = self.tab.get();
        let tracks = s.tracks(tab);
        let is_busy = tab == Tab::Discover && s.is_searching;
        let is_empty = tracks.is_empty() || is_busy;
        if is_empty {
            let is_idle = tab == Tab::Discover && !is_busy;
            set_ascii(
                &self.skull,
                match tab {
                    Tab::Discover => SKULL,
                    Tab::Likes => ART_LIKES,
                    _ => ART_LISTS,
                },
            );
            self.card.set_visible(is_idle);
            self.facts.set_markup(&self.facts(s));
            self.big_heart.set_visible(tab == Tab::Likes);
            self.genres.set_visible(is_idle);
            self.message.set_text(match tab {
                Tab::Discover if is_busy => "Rebuscando en lo que casi nadie escucha…",
                Tab::Discover => "Escribe y pulsa Intro, o elige un género:",
                Tab::Queue => "La cola está vacía. Pulsa + en una canción para añadirla.",
                Tab::Likes | Tab::Local if !s.library_filter.is_empty() => {
                    "Ninguna canción coincide."
                }
                Tab::Likes => {
                    "Aún no has guardado canciones. Pulsa el corazón en el reproductor o en \
                     cualquier lista y aparecerán aquí."
                }
                Tab::Local if s.local_state != LocalState::Ready => "Leyendo tu música…",
                Tab::Local => "No hay canciones en tu carpeta Música.",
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
                    row.show(&track, tab == Tab::Queue, &self.covers);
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
        row.mark(
            item.position(),
            is_playing,
            s.is_playing(),
            s.liked.contains(&track.id),
        );
    }

    fn sync_player(&self, s: &Session) {
        let track = s.playing();
        self.song
            .set_text(track.map_or("Elige una canción para empezar", |t| &t.title));
        self.song
            .set_max_width_chars(if track.is_some() { 24 } else { 32 });
        self.artist.set_text(track.map_or("", |t| &t.artist));
        self.artist
            .set_visible(track.is_some_and(|t| !t.artist.is_empty()));
        self.now_cover.set_visible(track.is_some());
        self.like.set_visible(track.is_some());
        self.arrange_dock();
        self.dock_source
            .set_text(if track.is_some_and(Track::is_local) {
                "Sonando desde tu música"
            } else {
                "Sonando desde Audius"
            });
        toggle_class(&self.dock, "pausa", !s.is_playing());
        self.eye_button
            .set_visible(track.is_some() && !self.is_narrow.get());
        toggle_class(&self.eye_button, "puesto", !self.shows_dock.get());
        self.eye.set(
            if self.shows_dock.get() {
                icon::EYE
            } else {
                icon::EYE_OFF
            },
            false,
        );
        self.speaker.set(
            if s.volume > 0.0 {
                icon::VOLUME
            } else {
                icon::MUTED
            },
            false,
        );
        self.window.set_title(Some(&match track {
            Some(t) => format!("{} — Hierbabuena", t.title),
            None => "Hierbabuena".into(),
        }));
        for widget in [
            self.controls.upcast_ref::<gtk::Widget>(),
            self.progress.upcast_ref(),
        ] {
            widget.set_sensitive(track.is_some());
        }
        show_like(
            &self.like,
            &self.heart,
            track.is_some_and(|t| s.liked.contains(&t.id)),
        );
        self.play.set(
            if s.is_playing() {
                icon::PAUSE
            } else {
                icon::PLAY
            },
            true,
        );
        let duration = if track.is_some() { s.duration } else { 0.0 };
        self.end.set_text(&clock(duration as u32));
        self.volume.set_value(s.volume);
        toggle_class(&self.shuffle, "puesto", s.is_shuffled);
        toggle_class(
            &self.lyrics_button,
            "puesto",
            self.lyrics.root.get_visible(),
        );
        toggle_class(&self.sheet, "suena", track.is_some());
    }

    fn sync_clock(&self, s: &Session) {
        let now = s.now();
        self.now.set_text(&clock(now as u32));
        let part = if s.duration > 0.0 {
            now / s.duration
        } else {
            0.0
        };
        self.progress.set_value(part);
        if self.lyrics.root.get_visible() {
            self.lyrics.follow(now, s.is_playing());
        }
    }

    fn sync_cover(self: &Rc<Self>, s: &Session) {
        let Some(track) = s.playing() else {
            self.cover_id.borrow_mut().clear();
            return;
        };
        if *self.cover_id.borrow() == track.id {
            return;
        }
        self.cover_id.replace(track.id.clone());
        self.covers.show(track, DOCK_COVER, &self.dock_picture);
        let weak = Rc::downgrade(self);
        self.covers
            .show_with_color(track, NOW_COVER, &self.now_picture, move |color| {
                if let Some(view) = weak.upgrade() {
                    view.cover_color.set(color);
                    view.style
                        .apply(view.theme.get(), color, view.is_solid.get());
                }
            });
    }
}

fn track_of(item: &gtk::ListItem) -> Option<Track> {
    let object = item.item().and_downcast::<BoxedAnyObject>()?;
    let track = object.borrow::<Track>().clone();
    Some(track)
}
