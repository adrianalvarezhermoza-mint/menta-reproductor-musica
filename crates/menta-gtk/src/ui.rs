//! Piezas pequeñas que usan todas las pantallas.
use gtk::{Align, Orientation, glib, pango::EllipsizeMode, prelude::*};
use menta_core::random;

use crate::icon::Icon;

pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Vertical, spacing)
}

pub fn line(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Horizontal, spacing)
}

pub fn margins(widget: &impl IsA<gtk::Widget>, size: i32) {
    widget.set_margin_top(size);
    widget.set_margin_bottom(size);
    widget.set_margin_start(size);
    widget.set_margin_end(size);
}

/// Una línea de texto que se corta con «…».
pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(EllipsizeMode::End)
        .css_classes(classes)
        .build()
}

/// Botón con icono y, si se quiere, texto.
pub fn button(icon: &Icon, text: &str, classes: &[&str], hint: &str) -> gtk::Button {
    let content = line(8);
    content.set_halign(Align::Center);
    content.append(icon);
    if !text.is_empty() {
        content.append(&gtk::Label::new(Some(text)));
    }
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(classes)
        .valign(Align::Center)
        .focusable(false)
        .build();
    if !hint.is_empty() {
        button.set_tooltip_text(Some(hint));
    }
    button
}

pub fn toggle_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

fn even(art: &str) -> String {
    let width = art.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    let lines: Vec<String> = art.lines().map(|l| format!("{l:<width$}")).collect();
    lines.join("\n")
}

pub fn set_ascii(label: &gtk::Label, art: &str) {
    label.set_text(&even(art));
}

/// Un dibujo de texto, con todas las líneas igual de largas para centrarlo.
pub fn ascii(art: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(even(art))
        .css_classes(classes)
        .halign(Align::Center)
        .valign(Align::Center)
        .build()
}

pub fn scroller(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        // Sin barra, pero sin imponer su ancho a la ventana (con `Never` lo haría).
        .hscrollbar_policy(gtk::PolicyType::External)
        // La flotante se anima con cada segundo del reloj: mucha CPU para nada.
        .overlay_scrolling(false)
        .vexpand(true)
        .child(child)
        .build()
}

pub fn hour() -> u32 {
    glib::DateTime::now_local().map_or(12, |now| now.hour() as u32)
}

pub fn any_hue() -> u32 {
    random::below(360) as u32
}
