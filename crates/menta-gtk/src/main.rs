//! Hierbabuena: Menta en una ventana.
mod backdrop;
mod covers;
mod home;
mod icon;
mod lyrics;
mod more;
mod row;
mod theme;
mod ui;
mod view;

use std::{cell::RefCell, env, process::ExitCode, rc::Rc};

use gtk::{glib, prelude::*};
use menta_core::store::Store;
use view::View;

const USAGE: &str = "\
Uso: menta-gtk [--sin-sonido] [GÉNERO]

  menta-gtk              abre la ventana
  menta-gtk vaporwave    la abre buscando ese género y lo reproduce";

fn main() -> ExitCode {
    let (mut silent, mut words) = (false, Vec::new());
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--sin-sonido" => silent = true,
            "-h" | "--help" | "--ayuda" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            _ if arg.starts_with('-') => {
                eprintln!("menta-gtk: opción desconocida: {arg}\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            _ => words.push(arg),
        }
    }
    let genre = words.join(" ");

    // Dibujar con la tarjeta gráfica triplica la memoria, y aquí no se mueve nada.
    if env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: aún no hay más hilos que puedan leer el entorno.
        unsafe { env::set_var("GSK_RENDERER", "cairo") };
    }

    let app = gtk::Application::builder()
        .application_id("menta.Hierbabuena")
        .build();
    let view: Rc<RefCell<Option<Rc<View>>>> = Rc::default();
    let on_activate = view.clone();
    app.connect_activate(move |app| {
        // Abrirla dos veces enseña la que ya está.
        if let Some(view) = &*on_activate.borrow() {
            return view.window.present();
        }
        let store = match Store::open() {
            Ok(store) => store,
            Err(e) => {
                eprintln!("menta-gtk: {e}");
                return app.quit();
            }
        };
        let new = View::new(app, store, silent);
        if !genre.is_empty() {
            new.search(&genre, true);
        }
        new.window.present();
        // Que las teclas sirvan desde el principio, sin caer en el buscador.
        gtk::prelude::GtkWindowExt::set_focus(&new.window, gtk::Widget::NONE);
        on_activate.replace(Some(new));
    });
    // Los argumentos ya están leídos: GTK no los necesita.
    let code = app.run_with_args::<&str>(&[]);
    // Cierra `mpv` antes de salir.
    view.take();
    if code == glib::ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
