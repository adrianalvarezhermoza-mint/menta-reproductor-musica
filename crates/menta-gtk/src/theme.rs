//! Estilo de la ventana y colores del escritorio.
//!
//! Si existe `~/.config/menta/colores.css`, sus `@define-color` sustituyen a los
//! de fábrica, y al cambiar el archivo la ventana cambia sin reiniciarse.
use gtk::{CssProvider, gdk, gio, glib, prelude::*};

pub fn apply() {
    let display = gdk::Display::default().expect("GTK ya está en marcha");
    let add = |provider: &CssProvider, priority| {
        gtk::style_context_add_provider_for_display(&display, provider, priority);
    };
    let style = CssProvider::new();
    style.load_from_string(include_str!("style.css"));
    add(&style, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);

    let colors = CssProvider::new();
    let file = gio::File::for_path(glib::user_config_dir().join("menta/colores.css"));
    let load = {
        let (colors, file) = (colors.clone(), file.clone());
        move || match file.load_contents(gio::Cancellable::NONE) {
            Ok((css, _)) => colors.load_from_bytes(&glib::Bytes::from_owned(css)),
            Err(_) => colors.load_from_string(""),
        }
    };
    load();
    add(&colors, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);

    if let Ok(monitor) = file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) {
        monitor.connect_changed(move |_, _, _, event| {
            if event == gio::FileMonitorEvent::ChangesDoneHint {
                load();
            }
        });
        // Vigila mientras viva el programa.
        std::mem::forget(monitor);
    }
}
