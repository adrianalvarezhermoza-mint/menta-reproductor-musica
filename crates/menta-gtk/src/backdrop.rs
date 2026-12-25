//! El fondo, ya dibujado: sus degradados cuestan más que el resto de la ventana.
use gtk::{glib, graphene, prelude::*, subclass::prelude::*};

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Backdrop;

    #[glib::object_subclass]
    impl ObjectSubclass for Backdrop {
        const NAME: &'static str = "MentaFondo";
        type Type = super::Backdrop;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for Backdrop {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Backdrop {
        /// GTK solo llama aquí si cambian el tamaño o los colores: entre medias
        /// reutiliza la imagen.
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let Some(child) = widget.first_child() else {
                return;
            };
            let drawing = gtk::Snapshot::new();
            let scale = widget.scale_factor() as f32;
            drawing.scale(scale, scale);
            widget.snapshot_child(&child, &drawing);
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            let renderer = widget.native().and_then(|native| native.renderer());
            let (Some(node), Some(renderer)) = (drawing.to_node(), renderer) else {
                return widget.snapshot_child(&child, snapshot);
            };
            let pixels = graphene::Rect::new(0.0, 0.0, width * scale, height * scale);
            let image = renderer.render_texture(&node, Some(&pixels));
            snapshot.append_texture(&image, &graphene::Rect::new(0.0, 0.0, width, height));
        }
    }
}

glib::wrapper! {
    pub struct Backdrop(ObjectSubclass<imp::Backdrop>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Backdrop {
    pub fn new(child: &impl IsA<gtk::Widget>) -> Backdrop {
        let backdrop: Backdrop = glib::Object::new();
        child.set_parent(&backdrop);
        backdrop
    }
}
