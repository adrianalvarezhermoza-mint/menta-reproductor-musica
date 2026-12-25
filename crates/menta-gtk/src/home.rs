//! La portada: filas de tarjetas, CyberMint y las cuatro emisoras.
use std::{cell::RefCell, rc::Rc};

use gtk::{Align, prelude::*};
use menta_core::{
    sections::{HOME, STATIONS, SectionId, Status},
    session::Session,
};

use crate::{
    covers::{self, Covers},
    icon::{self, Icon},
    ui::{button, column, label, line, margins, scroller, toggle_class},
};

const COVER: i32 = 156;

const BOOT: [(&str, &str); 6] = [
    ("menta@cybermint:~$ ", "sudo salir-de-la-rutina"),
    ("[sudo] contraseña para menta: ", "********"),
    ("> cargando sintetizadores analógicos ", "........ OK"),
    ("> calibrando bola de espejos ", "............. OK"),
    ("> vocoder en modo robot ", "................. OK"),
    ("> rutina ", "................................ ELIMINADA"),
];

/// Lo que se puede pedir desde la portada.
pub enum Action {
    Play(SectionId, usize),
    Shuffle(SectionId),
    More(SectionId),
    Tune(usize),
    Chaos,
    Refresh,
    OpenCyber,
    CloseCyber,
}

type Act = Rc<dyn Fn(Action)>;

struct Card {
    id: String,
    button: gtk::Button,
    badge: Icon,
}

/// Una sección con su carrusel.
struct Shelf {
    id: SectionId,
    root: gtk::Box,
    description: gtk::Label,
    cards: gtk::Box,
    scroll: gtk::ScrolledWindow,
    message: gtk::Label,
    shown: RefCell<Vec<Card>>,
    act: Act,
}

struct StationCard {
    button: Icon,
    on_air: gtk::Label,
    bars: Icon,
}

pub struct Home {
    pub root: gtk::ScrolledWindow,
    pub cyber: gtk::Box,
    buttons: gtk::Box,
    greeting: gtk::Label,
    shelves: Vec<Shelf>,
    stations: Vec<StationCard>,
    refresh: gtk::Button,
}

fn osd(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .css_classes(["pantalla"])
        .build()
}

fn dot() -> gtk::Box {
    gtk::Box::builder()
        .css_classes(["punto"])
        .valign(Align::Center)
        .build()
}

impl Shelf {
    fn new(id: SectionId, act: &Act) -> Shelf {
        let title = line(10);
        if id == SectionId::Vhs {
            let play = line(6);
            play.add_css_class("play-osd");
            play.set_valign(Align::Center);
            play.append(&dot());
            play.append(&osd("PLAY ▸"));
            title.append(&play);
        }
        let name = match id {
            SectionId::Vhs => id.title().to_uppercase(),
            SectionId::Cyber => format!("> {} █", id.title().to_uppercase()),
            _ => id.title().into(),
        };
        title.append(&label(&name, &["titulo-fila"]));
        let description = label("", &["tenue"]);
        let names = column(2);
        names.set_hexpand(true);
        names.append(&title);
        names.append(&description);

        let shuffle = if id == SectionId::Vhs {
            let tape = column(3);
            let window = line(0);
            window.add_css_class("cinta");
            window.append(&gtk::Label::new(Some("◎ ◎")));
            tape.append(&window);
            tape.append(&osd("▶ T-120 · RANDOM"));
            gtk::Button::builder()
                .child(&tape)
                .css_classes(["casete"])
                .tooltip_text("Reproducir esta cinta en aleatorio")
                .focusable(false)
                .build()
        } else {
            let icon = Icon::new(icon::SHUFFLE, 15);
            button(
                &icon,
                "Aleatoria",
                &["pildora", "fuerte"],
                "Reproducir esta lista en aleatorio",
            )
        };
        shuffle.set_valign(Align::Center);
        let run = act.clone();
        shuffle.connect_clicked(move |_| run(Action::Shuffle(id)));

        let cards = line(4);
        let scroll = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hscrollbar_policy(gtk::PolicyType::External)
            .child(&cards)
            .build();
        // La rueda vertical es de la portada, no del carrusel.
        for controller in scroll
            .observe_controllers()
            .iter::<gtk::glib::Object>()
            .flatten()
        {
            if let Ok(wheel) = controller.downcast::<gtk::EventControllerScroll>() {
                wheel.set_flags(gtk::EventControllerScrollFlags::HORIZONTAL);
            }
        }
        let arrows = line(4);
        arrows.set_valign(Align::Center);
        for (path, direction, hint) in [
            (icon::LEFT, -1.0, "Anteriores"),
            (icon::RIGHT, 1.0, "Siguientes"),
        ] {
            let arrow = button(&Icon::new(path, 15), "", &["redondo"], hint);
            let scroll = scroll.clone();
            arrow.connect_clicked(move |_| {
                let at = scroll.hadjustment();
                at.set_value(at.value() + direction * at.page_size() * 0.85);
            });
            arrows.append(&arrow);
        }

        let header = line(12);
        header.set_margin_start(10);
        header.set_margin_end(10);
        header.append(&names);
        header.append(&shuffle);
        header.append(&arrows);

        let message = gtk::Label::builder()
            .css_classes(["mensaje"])
            .xalign(0.0)
            .wrap(true)
            .margin_start(10)
            .margin_end(10)
            .build();
        let root = column(8);
        root.append(&header);
        root.append(&message);
        root.append(&scroll);
        if id == SectionId::Vhs {
            root.add_css_class("vhs");
            let foot = line(0);
            foot.set_margin_start(10);
            foot.set_margin_end(10);
            let rewind = osd("◀◀ REW · ▶ PLAY · FF ▶▶");
            rewind.set_hexpand(true);
            rewind.set_halign(Align::Start);
            foot.append(&rewind);
            foot.append(&osd("SP 1987"));
            root.append(&foot);
        }
        Shelf {
            id,
            root,
            description,
            cards,
            scroll,
            message,
            shown: RefCell::default(),
            act: act.clone(),
        }
    }

    fn sync(&self, s: &Session, covers: &Rc<Covers>) {
        let section = &s.sections[self.id as usize];
        self.description.set_text(&section.description);
        let message = match &section.status {
            Status::Failed(e) => e.as_str(),
            Status::Ready if section.tracks.is_empty() => {
                "No encontramos canciones nuevas para esta lista. Prueba a refrescar."
            }
            Status::Loading if section.tracks.is_empty() => "Buscando…",
            _ => "",
        };
        self.message.set_text(message);
        self.message.set_visible(!message.is_empty());
        self.scroll.set_visible(!section.tracks.is_empty());

        let same = {
            let shown = self.shown.borrow();
            shown.len() == section.tracks.len()
                && shown
                    .iter()
                    .zip(&section.tracks)
                    .all(|(card, t)| card.id == t.id)
        };
        if !same {
            self.fill(s, covers);
        }
        let playing = s.playing().map(|t| t.id.as_str());
        for card in self.shown.borrow().iter() {
            let is_active = playing == Some(card.id.as_str());
            toggle_class(&card.button, "activa", is_active);
            let path = if is_active && s.is_playing() {
                icon::PAUSE
            } else {
                icon::PLAY
            };
            card.badge.set(path, true);
        }
    }

    fn fill(&self, s: &Session, covers: &Rc<Covers>) {
        while let Some(old) = self.cards.first_child() {
            self.cards.remove(&old);
        }
        let mut shown = Vec::new();
        for (i, track) in s.sections[self.id as usize].tracks.iter().enumerate() {
            let (cover, picture) = covers::placeholder(COVER);
            covers.show(track, COVER, &picture);
            let badge = Icon::filled(icon::PLAY, 17);
            let circle = gtk::CenterBox::builder()
                .css_classes(["insignia"])
                .halign(Align::End)
                .valign(Align::End)
                .can_target(false)
                .build();
            circle.set_center_widget(Some(&badge));
            cover.add_overlay(&circle);

            let content = column(1);
            content.append(&cover);
            let (title, artist) = (
                label(&track.title, &["nombre"]),
                label(&track.artist, &["tenue"]),
            );
            title.set_margin_top(9);
            for text in [&title, &artist] {
                text.set_max_width_chars(1);
                text.set_hexpand(true);
                text.set_halign(Align::Fill);
                content.append(text);
            }
            let button = gtk::Button::builder()
                .child(&content)
                .css_classes(["tarjeta"])
                .tooltip_text(format!(
                    "{} — {} · {} escuchas",
                    track.title, track.artist, track.plays
                ))
                .build();
            let (act, id) = (self.act.clone(), self.id);
            button.connect_clicked(move |_| act(Action::Play(id, i)));
            self.cards.append(&button);
            shown.push(Card {
                id: track.id.clone(),
                button,
                badge,
            });
        }
        let more = gtk::Button::builder()
            .label("[ VER MÁS ]")
            .css_classes(["ver-mas"])
            .width_request(COVER)
            .height_request(COVER)
            .valign(Align::Start)
            .margin_top(10)
            .margin_start(10)
            .margin_end(10)
            .build();
        let (act, id) = (self.act.clone(), self.id);
        more.connect_clicked(move |_| act(Action::More(id)));
        self.cards.append(&more);
        self.scroll.hadjustment().set_value(0.0);
        self.shown.replace(shown);
    }
}

fn station_card(index: usize, act: &Act) -> (gtk::Overlay, StationCard) {
    let station = &STATIONS[index];
    let top = line(8);
    let dial = label(
        &format!("CH 0{} · {} FM", index + 1, station.frequency),
        &["dial"],
    );
    dial.set_hexpand(true);
    let on_air = gtk::Label::builder()
        .css_classes(["dial", "acento"])
        .build();
    let bars = Icon::new(icon::BARS, 18);
    bars.add_css_class("ecualizador");
    top.append(&dial);
    top.append(&on_air);
    top.append(&bars);

    let suffix = if station.id == "lane" { " ☮" } else { "" };
    let name = label(&format!("{}{suffix}", station.name), &["emisora"]);
    name.set_margin_top(10);
    let tagline = label(station.tagline, &["lema"]);

    // De dos en dos: en una sola fila se cortarían.
    let tags = column(5);
    tags.set_hexpand(true);
    tags.set_valign(Align::End);
    for pair in station.tags.chunks(2) {
        let row = line(5);
        for tag in pair {
            row.append(&label(tag, &["etiqueta"]));
        }
        tags.append(&row);
    }
    let icon = Icon::filled(icon::PLAY, 20);
    let tune = button(
        &icon,
        "",
        &["sintonizar"],
        &format!("Sintonizar {}", station.name),
    );
    tune.set_valign(Align::End);
    let act = act.clone();
    tune.connect_clicked(move |_| act(Action::Tune(index)));
    let bottom = line(12);
    bottom.set_vexpand(true);
    bottom.append(&tags);
    bottom.append(&tune);

    let content = column(2);
    margins(&content, 20);
    content.set_height_request(168);
    content.append(&top);
    content.append(&name);
    content.append(&tagline);
    content.append(&bottom);

    // El adorno no obliga a crecer a la tarjeta.
    let (mark, size) = match station.id {
        "lofi" => ("~zZ", 62),
        "lane" => ("☮", 130),
        "lights" => ("", 10),
        _ => ("♫", 110),
    };
    let mark = gtk::Label::builder()
        .label(format!("<span size='{}'>{mark}</span>", size * 1024))
        .use_markup(true)
        .css_classes(["adorno"])
        .halign(Align::End)
        .valign(Align::End)
        .can_target(false)
        .build();
    let card = gtk::Overlay::builder()
        .css_classes(["nts", station.id])
        .overflow(gtk::Overflow::Hidden)
        .hexpand(true)
        .child(&content)
        .build();
    if station.id == "lane" {
        let strip = gtk::Label::builder()
            .label("☮  ✿  ".repeat(24))
            .css_classes(["cenefa"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .margin_start(20)
            .margin_end(20)
            .margin_bottom(5)
            .valign(Align::End)
            .can_target(false)
            .build();
        card.add_overlay(&strip);
    }
    card.add_overlay(&mark);
    card.set_clip_overlay(&mark, true);
    (
        card,
        StationCard {
            button: icon,
            on_air,
            bars,
        },
    )
}

impl Home {
    pub fn new(act: Act) -> Home {
        let on_click = |button: &gtk::Button, make: fn() -> Action| {
            let act = act.clone();
            button.connect_clicked(move |_| act(make()));
        };
        let greeting = gtk::Label::builder()
            .label("Buenas hermanooooo!")
            .css_classes(["saludo"])
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let routine = gtk::Button::builder()
            .label("> Salir de la rutina")
            .css_classes(["rutina"])
            .tooltip_text("Abre TERMINAL SUDO CYBERMINT: synth-disco y nu-disco")
            .focusable(false)
            .build();
        on_click(&routine, || Action::OpenCyber);
        let chaos = button(
            &Icon::new(icon::DICE, 16),
            "Botón del Caos",
            &["caos"],
            "Un género al azar, y suena al instante (c)",
        );
        on_click(&chaos, || Action::Chaos);
        let refresh = button(
            &Icon::new(icon::SPARK, 16),
            "Nuevas recomendaciones",
            &["pildora"],
            "Otra tanda para cada sección",
        );
        on_click(&refresh, || Action::Refresh);
        let buttons = line(8);
        buttons.append(&routine);
        buttons.append(&chaos);
        buttons.append(&refresh);
        let header = column(14);
        header.set_margin_start(10);
        header.append(&greeting);
        header.append(&buttons);

        let page = column(34);
        margins(&page, 22);
        page.append(&header);
        let mut shelves: Vec<Shelf> = HOME.iter().map(|&id| Shelf::new(id, &act)).collect();
        for shelf in &shelves {
            page.append(&shelf.root);
        }

        // --- emisoras
        let title = line(10);
        title.append(&dot());
        title.append(&label("NTS CHANNELS", &["titulo-fila", "mono"]));
        let note = label("Todo suena completo desde Audius.", &["tenue"]);
        note.set_hexpand(true);
        note.set_xalign(1.0);
        title.append(&note);
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(12)
            .row_spacing(12)
            .build();
        let mut stations = Vec::new();
        for i in 0..STATIONS.len() {
            let (card, station) = station_card(i, &act);
            grid.attach(&card, i as i32 % 2, i as i32 / 2, 1, 1);
            stations.push(station);
        }
        let channels = column(12);
        channels.set_margin_start(10);
        channels.set_margin_end(10);
        channels.append(&title);
        channels.append(&grid);
        page.append(&channels);

        // --- CyberMint
        let exit = gtk::Button::builder()
            .label("← EXIT")
            .css_classes(["pantalla"])
            .halign(Align::Start)
            .focusable(false)
            .build();
        on_click(&exit, || Action::CloseCyber);
        let boot = gtk::Label::builder()
            .label(
                BOOT.map(|(a, b)| {
                    format!(
                        "{}<span foreground='#39ff6a'>{b}</span>",
                        gtk::glib::markup_escape_text(a)
                    )
                })
                .join("\n"),
            )
            .use_markup(true)
            .xalign(0.0)
            .css_classes(["arranque"])
            .build();
        let script = gtk::Button::builder()
            .label("▶ ./REPRODUCIR_TODO.SH")
            .css_classes(["script"])
            .focusable(false)
            .build();
        on_click(&script, || Action::Play(SectionId::Cyber, 0));
        let run = line(12);
        run.append(&script);
        run.append(&label(
            "nu disco · italo disco · space disco… y sus vecinos",
            &["arranque"],
        ));
        let tracks = Shelf::new(SectionId::Cyber, &act);
        let top = column(14);
        top.set_margin_start(10);
        top.append(&exit);
        top.append(&label("TERMINAL SUDO CYBERMINT █", &["grande"]));
        top.append(&boot);
        top.append(&run);
        let terminal = column(24);
        margins(&terminal, 22);
        terminal.append(&top);
        terminal.append(&tracks.root);
        shelves.push(tracks);
        let cyber = column(0);
        cyber.add_css_class("cyber");
        cyber.append(&scroller(&terminal));

        Home {
            root: scroller(&page),
            cyber,
            buttons,
            greeting,
            shelves,
            stations,
            refresh,
        }
    }

    /// En una ventana estrecha los botones van uno debajo de otro.
    pub fn set_narrow(&self, is_narrow: bool) {
        self.buttons.set_orientation(if is_narrow {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        });
        self.buttons.set_halign(Align::Start);
        self.greeting.set_ellipsize(gtk::pango::EllipsizeMode::End);
    }

    pub fn sync(&self, s: &Session, covers: &Rc<Covers>) {
        for shelf in &self.shelves {
            shelf.sync(s, covers);
        }
        let is_busy = HOME
            .iter()
            .any(|&id| matches!(s.sections[id as usize].status, Status::Loading));
        self.refresh.set_sensitive(!is_busy);
        for (i, station) in self.stations.iter().enumerate() {
            let is_mine = s.station == Some(i);
            let is_sounding = is_mine && !s.is_tuning && s.is_playing();
            station
                .button
                .set(if is_sounding { icon::PAUSE } else { icon::PLAY }, true);
            station.on_air.set_text(match is_mine {
                true if s.is_tuning => "SINTONIZANDO…",
                true => "EN EL AIRE",
                false => "",
            });
            station.bars.set(
                if is_sounding {
                    icon::BARS_LOUD
                } else {
                    icon::BARS
                },
                false,
            );
        }
    }
}
