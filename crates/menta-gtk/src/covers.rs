//! Carátulas: se piden de cuatro en cuatro y se guardan ya reducidas.
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gtk::{Align, gdk, gdk_pixbuf::Pixbuf, gio, glib, prelude::*};
use menta_core::{
    Track,
    cover::{self, Size},
};

use crate::icon::{self, Icon};

const AT_ONCE: usize = 4;
/// Unas 100 KB cada una a tamaño de tarjeta.
const KEEP: usize = 150;

type Done = Box<dyn Fn(Option<[u8; 3]>)>;

struct Job {
    track: Track,
    size: i32,
    picture: gtk::Picture,
    done: Option<Done>,
}

#[derive(Default)]
pub struct Covers {
    ready: RefCell<HashMap<(String, i32), Option<gdk::Texture>>>,
    pending: RefCell<Vec<Job>>,
    running: Cell<usize>,
}

/// Cuadrado con una nota musical; la imagen, cuando llegue, la tapa.
pub fn placeholder(size: i32) -> (gtk::Overlay, gtk::Picture) {
    let back = gtk::CenterBox::builder()
        .css_classes(["caratula"])
        .width_request(size)
        .height_request(size)
        .build();
    back.set_center_widget(Some(&Icon::new(icon::NOTE, size * 38 / 100)));
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .build();
    let overlay = gtk::Overlay::builder()
        .child(&back)
        .css_classes(["caratula"])
        .overflow(gtk::Overflow::Hidden)
        .halign(Align::Center)
        .valign(Align::Center)
        .build();
    overlay.add_overlay(&picture);
    (overlay, picture)
}

impl Covers {
    /// Pone la carátula en `picture`, ahora o cuando llegue.
    pub fn show(self: &Rc<Self>, track: &Track, size: i32, picture: &gtk::Picture) {
        self.request(track, size, picture, None);
    }

    /// Como `show`, y avisa del color dominante para el resplandor.
    pub fn show_with_color(
        self: &Rc<Self>,
        track: &Track,
        size: i32,
        picture: &gtk::Picture,
        done: impl Fn(Option<[u8; 3]>) + 'static,
    ) {
        self.request(track, size, picture, Some(Box::new(done)));
    }

    fn request(
        self: &Rc<Self>,
        track: &Track,
        size: i32,
        picture: &gtk::Picture,
        done: Option<Done>,
    ) {
        // El nombre dice qué canción toca: las filas se reutilizan.
        if picture.widget_name() == track.id && done.is_none() {
            return;
        }
        picture.set_widget_name(&track.id);
        if done.is_none()
            && let Some(texture) = self.ready.borrow().get(&(track.id.clone(), size))
        {
            picture.set_paintable(texture.as_ref());
            return;
        }
        picture.set_paintable(gdk::Paintable::NONE);
        let job = Job {
            track: track.clone(),
            size,
            picture: picture.clone(),
            done,
        };
        self.pending.borrow_mut().push(job);
        self.pump();
    }

    fn pump(self: &Rc<Self>) {
        while self.running.get() < AT_ONCE {
            let Some(job) = self.pending.borrow_mut().pop() else {
                return;
            };
            // La última pedida es la que se está viendo. Esa fila ya enseña otra canción.
            if job.picture.widget_name() != job.track.id {
                continue;
            }
            self.running.set(self.running.get() + 1);
            let covers = self.clone();
            glib::spawn_future_local(async move {
                let Job {
                    track,
                    size,
                    picture,
                    done,
                } = job;
                let id = track.id.clone();
                let done_wants_color = done.is_some();
                let wanted = if size > 150 && track.is_local() || size > 160 || done.is_some() {
                    Size::Large
                } else {
                    Size::Small
                };
                let px = size * picture.scale_factor();
                let image = gio::spawn_blocking(move || {
                    decode(cover::load(&track, wanted)?, px, done_wants_color)
                })
                .await
                .ok()
                .flatten();
                let texture = image.as_ref().map(Image::texture);
                if picture.widget_name() == id {
                    picture.set_paintable(texture.as_ref());
                    if let Some(done) = done {
                        done(image.and_then(|i| i.color));
                    }
                }
                let mut ready = covers.ready.borrow_mut();
                if ready.len() >= KEEP {
                    ready.clear();
                }
                ready.insert((id, size), texture);
                drop(ready);
                covers.running.set(covers.running.get() - 1);
                covers.pump();
            });
        }
    }
}

/// Una imagen ya leída y reducida, lista para pasar de un hilo a otro.
struct Image {
    pixels: glib::Bytes,
    width: i32,
    height: i32,
    stride: usize,
    has_alpha: bool,
    color: Option<[u8; 3]>,
}

impl Image {
    fn texture(&self) -> gdk::Texture {
        let format = if self.has_alpha {
            gdk::MemoryFormat::R8g8b8a8
        } else {
            gdk::MemoryFormat::R8g8b8
        };
        gdk::MemoryTexture::new(self.width, self.height, format, &self.pixels, self.stride).upcast()
    }
}

/// Se reduce al leerla: a tamaño completo puede pesar decenas de MB.
fn decode(bytes: Vec<u8>, size: i32, wants_color: bool) -> Option<Image> {
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes));
    let pixbuf =
        Pixbuf::from_stream_at_scale(&stream, size, size, true, gio::Cancellable::NONE).ok()?;
    Some(Image {
        pixels: pixbuf.read_pixel_bytes(),
        width: pixbuf.width(),
        height: pixbuf.height(),
        stride: pixbuf.rowstride() as usize,
        has_alpha: pixbuf.has_alpha(),
        color: if wants_color { dominant(&pixbuf) } else { None },
    })
}

/// Color medio sin contar negros, blancos ni grises, que apagan el resplandor.
fn dominant(pixbuf: &Pixbuf) -> Option<[u8; 3]> {
    let bytes = pixbuf.read_pixel_bytes();
    let (step, stride) = (pixbuf.n_channels() as usize, pixbuf.rowstride() as usize);
    let (mut sum, mut n) = ([0u32; 3], 0u32);
    for y in (0..pixbuf.height() as usize).step_by(3) {
        for x in (0..pixbuf.width() as usize).step_by(3) {
            let at = y * stride + x * step;
            let Some(&[r, g, b]) = bytes.get(at..at + 3).and_then(|p| p.first_chunk::<3>()) else {
                continue;
            };
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            if max < 40 || min > 225 || max - min < 20 {
                continue;
            }
            for (total, value) in sum.iter_mut().zip([r, g, b]) {
                *total += u32::from(value);
            }
            n += 1;
        }
    }
    (n > 0).then(|| sum.map(|total| (total / n) as u8))
}
