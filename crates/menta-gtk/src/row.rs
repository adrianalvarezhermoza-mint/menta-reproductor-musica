//! Una fila de las listas de Buscar y Biblioteca.
use std::rc::Rc;

use gtk::{Align, prelude::*};
use menta_core::Track;

use crate::{
    covers::{self, Covers},
    icon::{self, Icon},
    ui::{button, clock, column, label, line, toggle_class},
};

const COVER: i32 = 40;

#[derive(Clone)]
pub struct Row {
    pub root: gtk::Box,
    pub like: gtk::Button,
    heart: Icon,
    /// «+» para encolar o «×» para quitar de la cola.
    pub queue: gtk::Button,
    queue_icon: Icon,
    number: gtk::Label,
    picture: gtk::Picture,
    title: gtk::Label,
    artist: gtk::Label,
    plays: gtk::Label,
    length: gtk::Label,
}

impl Row {
    pub fn new() -> Row {
        let number = gtk::Label::builder()
            .width_chars(3)
            .css_classes(["tenue", "numero"])
            .build();
        let (cover, picture) = covers::placeholder(COVER);
        let (title, artist) = (label("", &["nombre"]), label("", &["tenue"]));
        let names = column(0);
        names.set_hexpand(true);
        names.set_valign(Align::Center);
        names.append(&title);
        names.append(&artist);

        let heart = Icon::new(icon::HEART, 16);
        let like = button(&heart, "", &["corazon"], "");
        let queue_icon = Icon::new(icon::PLUS, 16);
        let queue = button(&queue_icon, "", &["encolar"], "");
        let end = |width| {
            gtk::Label::builder()
                .xalign(1.0)
                .width_chars(width)
                .css_classes(["tenue"])
                .build()
        };
        let (plays, length) = (end(0), end(5));

        let root = line(11);
        root.add_css_class("fila");
        for widget in [
            number.upcast_ref::<gtk::Widget>(),
            cover.upcast_ref(),
            names.upcast_ref(),
            plays.upcast_ref(),
            length.upcast_ref(),
            like.upcast_ref(),
            queue.upcast_ref(),
        ] {
            root.append(widget);
        }
        Row {
            root,
            like,
            heart,
            queue,
            queue_icon,
            number,
            picture,
            title,
            artist,
            plays,
            length,
        }
    }

    pub fn show(&self, track: &Track, is_queue: bool, covers: &Rc<Covers>) {
        self.title.set_text(&track.title);
        self.artist.set_text(&track.artist);
        self.artist.set_visible(!track.artist.is_empty());
        self.plays.set_text(&match track.plays {
            _ if track.is_local() => String::new(),
            1 => "1 escucha".into(),
            n => format!("{n} escuchas"),
        });
        let has_length = track.duration_secs > 0;
        self.length.set_text(&if has_length {
            clock(track.duration_secs)
        } else {
            String::new()
        });
        let (sign, hint) = if is_queue {
            (icon::CLOSE, "Quitar de la cola")
        } else {
            (icon::PLUS, "Añadir a la cola")
        };
        self.queue_icon.set(sign, false);
        self.queue.set_tooltip_text(Some(hint));
        covers.show(track, COVER, &self.picture);
    }

    /// Lo que cambia sin que cambie la lista.
    pub fn mark(&self, position: u32, is_playing: bool, is_liked: bool) {
        self.number.set_text(&if is_playing {
            "▶".into()
        } else {
            (position + 1).to_string()
        });
        toggle_class(&self.root, "suena", is_playing);
        show_like(&self.like, &self.heart, is_liked);
    }
}

pub fn show_like(button: &gtk::Button, heart: &Icon, is_liked: bool) {
    heart.set(icon::HEART, is_liked);
    toggle_class(button, "puesto", is_liked);
    button.set_tooltip_text(Some(if is_liked {
        "Quitar de Me gusta"
    } else {
        "Me gusta"
    }));
}
