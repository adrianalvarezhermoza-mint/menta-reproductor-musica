//! Una fila de la lista de canciones.
use gtk::{Align, pango::EllipsizeMode, prelude::*};
use menta_core::Track;

pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn label(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(EllipsizeMode::End)
        .css_classes(classes)
        .build()
}

#[derive(Clone)]
pub struct Row {
    pub root: gtk::Box,
    pub like: gtk::Button,
    /// «+» para encolar o «×» para quitar de la cola.
    pub queue: gtk::Button,
    mark: gtk::Label,
    title: gtk::Label,
    artist: gtk::Label,
    plays: gtk::Label,
    length: gtk::Label,
}

impl Row {
    pub fn new() -> Row {
        let mark = gtk::Label::builder()
            .width_chars(2)
            .css_classes(["marca"])
            .build();
        let (title, artist) = (label(&["cancion"]), label(&["detalle"]));
        let names = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .valign(Align::Center)
            .build();
        names.append(&title);
        names.append(&artist);

        let button = |class| {
            gtk::Button::builder()
                .css_classes([class])
                .valign(Align::Center)
                .focusable(false)
                .build()
        };
        let (like, queue) = (button("corazon"), button("encolar"));
        let plays = gtk::Label::builder()
            .xalign(1.0)
            .css_classes(["detalle"])
            .tooltip_text("Escuchas en Audius")
            .build();
        let length = gtk::Label::builder()
            .xalign(1.0)
            .width_chars(6)
            .css_classes(["detalle"])
            .build();

        let root = gtk::Box::builder().spacing(8).css_classes(["fila"]).build();
        root.append(&mark);
        root.append(&names);
        root.append(&plays);
        root.append(&like);
        root.append(&queue);
        root.append(&length);
        Row {
            root,
            like,
            queue,
            mark,
            title,
            artist,
            plays,
            length,
        }
    }

    pub fn show(&self, track: &Track, is_queue: bool) {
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
            ("×", "Quitar de la cola")
        } else {
            ("+", "Añadir a la cola")
        };
        self.queue.set_label(sign);
        self.queue.set_tooltip_text(Some(hint));
    }

    /// Lo que cambia sin que cambie la lista.
    pub fn mark(&self, is_playing: bool, is_liked: bool) {
        self.mark.set_text(if is_playing { "▶" } else { "" });
        toggle_class(&self.root, "suena", is_playing);
        show_like(&self.like, is_liked);
    }
}

pub fn toggle_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

pub fn show_like(button: &gtk::Button, is_liked: bool) {
    button.set_label(if is_liked { "♥" } else { "♡" });
    toggle_class(button, "puesto", is_liked);
    button.set_tooltip_text(Some(if is_liked {
        "Quitar de Me gusta"
    } else {
        "Me gusta"
    }));
}
