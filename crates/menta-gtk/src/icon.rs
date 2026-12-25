//! Los iconos de Menta: trazos SVG de 24×24 que toman el color del texto.
use gtk::{glib, gsk, prelude::*, subclass::prelude::*};

pub const HOME: &str = "M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z";
pub const SEARCH: &str = "M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0M20 20l-3.5-3.5";
pub const LIBRARY: &str = "M4 4v16M9 4v16M14 4l6 16";
pub const PLAY: &str =
    "M6.75 5.3v13.4a1 1 0 0 0 1.5.86l11-6.7a1 1 0 0 0 0-1.72l-11-6.7a1 1 0 0 0-1.5.86z";
pub const PAUSE: &str = "M6 4h4v16h-4zM14 4h4v16h-4z";
pub const PREVIOUS: &str = "M18 5.5v13a1 1 0 0 1-1.55.83L7 13v5a1 1 0 0 1-2 0V6a1 1 0 0 1 2 0v5l9.45-6.33A1 1 0 0 1 18 5.5z";
pub const NEXT: &str = "M6 5.5v13a1 1 0 0 0 1.55.83L17 13v5a1 1 0 0 0 2 0V6a1 1 0 0 0-2 0v5L7.55 4.67A1 1 0 0 0 6 5.5z";
pub const HEART: &str = "M12 20s-7-4.35-7-10a4 4 0 0 1 7-2.65A4 4 0 0 1 19 10c0 5.65-7 10-7 10z";
pub const VOLUME: &str =
    "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9a4.5 4.5 0 0 1 0 6M18.5 6.5a8 8 0 0 1 0 11";
pub const MUTED: &str = "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9.5l5 5M21 9.5l-5 5";
pub const EYE: &str = "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0";
pub const EYE_OFF: &str = "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0M4 4l16 16";
pub const REEL: &str = "M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0M12 2v6M12 16v6M2 12h6M16 12h6";
pub const SHUFFLE: &str = "M3 7h3.5c2 0 3 1 4.2 3l2.6 4c1.2 2 2.2 3 4.2 3H21M3 17h3.5c1.4 0 2.3-.5 3.1-1.4M14.4 8.4c.8-.9 1.7-1.4 3.1-1.4H21M18 4l3 3-3 3M18 14l3 3-3 3";
pub const DICE: &str = "M7.5 4h9a3.5 3.5 0 0 1 3.5 3.5v9a3.5 3.5 0 0 1-3.5 3.5h-9a3.5 3.5 0 0 1-3.5-3.5v-9a3.5 3.5 0 0 1 3.5-3.5zM9 9h.01M15 15h.01M15 9h.01M9 15h.01M12 12h.01";
pub const PALETTE: &str = "M12 3a9 9 0 1 0 0 18c1.1 0 1.7-.9 1.4-1.9l-.3-.8c-.4-1.1.4-2.3 1.6-2.3H17a4 4 0 0 0 4-4c0-5-4-9-9-9zM7.5 11h.01M10.5 7h.01M15 7.5h.01";
pub const LYRICS: &str =
    "M4 6h11M4 11h11M4 16h6M15 17a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M20 17V8l-2.5 1";
pub const SPARK: &str =
    "M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M6 18l2.5-2.5M15.5 8.5 18 6";
pub const NOTE: &str = "M9 18V6l10-2v12M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M14 16a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0";
pub const BARS: &str = "M4 17v4M9.3 11v10M14.6 14v7M20 8v13";
pub const BARS_LOUD: &str = "M4 6v15M9.3 3v18M14.6 5v16M20 3v18";
pub const CLOSE: &str = "M6 6l12 12M18 6L6 18";
pub const PLUS: &str = "M12 5v14M5 12h14";
pub const LEFT: &str = "M14.5 6l-6 6 6 6";
pub const RIGHT: &str = "M9.5 6l6 6-6 6";

mod imp {
    use std::cell::{Cell, RefCell};

    use super::*;

    #[derive(Default)]
    pub struct Icon {
        pub path: RefCell<Option<gsk::Path>>,
        pub is_filled: Cell<bool>,
        pub size: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Icon {
        const NAME: &'static str = "MentaIcono";
        type Type = super::Icon;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("icono");
        }
    }

    impl ObjectImpl for Icon {}

    impl WidgetImpl for Icon {
        fn measure(&self, _: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            (self.size.get(), self.size.get(), -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let path = self.path.borrow();
            let Some(path) = path.as_ref() else { return };
            let scale = widget.width().min(widget.height()) as f32 / 24.0;
            snapshot.save();
            snapshot.scale(scale, scale);
            if self.is_filled.get() {
                snapshot.append_fill(path, gsk::FillRule::Winding, &widget.color());
            }
            // El borde redondea también los iconos rellenos.
            let stroke = gsk::Stroke::new(if self.is_filled.get() { 0.8 } else { 2.0 });
            stroke.set_line_cap(gsk::LineCap::Round);
            stroke.set_line_join(gsk::LineJoin::Round);
            snapshot.append_stroke(path, &stroke, &widget.color());
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct Icon(ObjectSubclass<imp::Icon>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Icon {
    pub fn new(path: &str, size: i32) -> Icon {
        let icon: Icon = glib::Object::builder()
            .property("halign", gtk::Align::Center)
            .property("valign", gtk::Align::Center)
            .build();
        icon.imp().size.set(size);
        icon.set(path, false);
        icon
    }

    pub fn filled(path: &str, size: i32) -> Icon {
        let icon = Icon::new(path, size);
        icon.set(path, true);
        icon
    }

    pub fn set(&self, path: &str, is_filled: bool) {
        self.imp().path.replace(gsk::Path::parse(path).ok());
        self.imp().is_filled.set(is_filled);
        self.queue_draw();
    }
}
