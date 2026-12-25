//! «Ver más»: una sección entera en rejilla, con el marco de su lista.
use std::{cell::RefCell, rc::Rc};

use gtk::{Align, prelude::*};
use menta_core::{
    sections::{SectionId, Status},
    session::Session,
};

use crate::{
    covers::Covers,
    home::{Act, Action, Card, cassette, dot, osd, shuffle_button},
    ui::{column, label, line, margins, scroller, toggle_class},
};

/// Los textos cambian con la lista de origen.
struct Words {
    back: &'static str,
    more: &'static str,
    loading: &'static str,
    end: &'static str,
}

fn words(id: SectionId) -> Words {
    match id {
        SectionId::Vhs => Words {
            back: "◀◀ EXPULSAR CINTA",
            more: "[ ▶▶ AVANZAR CINTA ]",
            loading: "[ REBOBINANDO… ]",
            end: "[ FIN DE LA CINTA ]",
        },
        SectionId::Cyber => Words {
            back: "← EXIT",
            more: "[ ./CARGAR_MAS.SH ]",
            loading: "[ EJECUTANDO… ]",
            end: "[ EOF ]",
        },
        _ => Words {
            back: "← INICIO",
            more: "[ CARGAR MÁS ]",
            loading: "[ SINTONIZANDO… ]",
            end: "[ FIN DE LA CINTA ]",
        },
    }
}

pub struct MoreView {
    pub root: gtk::Box,
    back: gtk::Button,
    tape: gtk::Box,
    cassette: gtk::Button,
    shuffle: gtk::Button,
    prompt: gtk::Label,
    play_mark: gtk::Label,
    title: gtk::Label,
    description: gtk::Label,
    grid: gtk::FlowBox,
    error: gtk::Label,
    more: gtk::Button,
    foot: gtk::Label,
    shown: RefCell<Vec<Card>>,
    act: Act,
}

impl MoreView {
    pub fn new(act: &Act) -> MoreView {
        let on_click = |button: &gtk::Button, make: fn() -> Action| {
            let act = act.clone();
            button.connect_clicked(move |_| act(make()));
        };
        let back = gtk::Button::builder()
            .css_classes(["pantalla"])
            .halign(Align::Start)
            .hexpand(true)
            .focusable(false)
            .build();
        on_click(&back, || Action::Back);
        let tape = line(12);
        tape.set_valign(Align::Center);
        let recording = line(6);
        recording.append(&dot());
        recording.append(&osd("REC"));
        tape.append(&recording);
        tape.append(&osd("SP · CH 02"));
        tape.append(&osd("TRACKING ▮▮▮▮▯"));
        let (cassette, shuffle) = (cassette(), shuffle_button());
        on_click(&cassette, || Action::ShuffleMore);
        on_click(&shuffle, || Action::ShuffleMore);
        let top = line(16);
        for widget in [
            back.upcast_ref::<gtk::Widget>(),
            tape.upcast_ref(),
            cassette.upcast_ref(),
            shuffle.upcast_ref(),
        ] {
            top.append(widget);
        }

        let prompt = label("menta@cybermint:~$ ls --mas ~/cybermint", &["arranque"]);
        let play_mark = osd("▶ PLAY");
        let title = label("", &["titulo-fila", "seccion"]);
        let names = line(12);
        names.append(&play_mark);
        names.append(&title);
        let description = label("", &["tenue"]);

        let grid = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .homogeneous(true)
            .min_children_per_line(1)
            .max_children_per_line(12)
            .column_spacing(4)
            .row_spacing(4)
            .build();
        let error = label("", &["fallo"]);
        error.set_halign(Align::Center);
        let more = gtk::Button::builder()
            .css_classes(["ver-mas", "cargar"])
            .halign(Align::Center)
            .build();
        on_click(&more, || Action::LoadMore);
        let foot = osd("◀◀ REW · ▶ PLAY · FF ▶▶ — SP 1987");
        foot.set_halign(Align::Center);

        let header = column(6);
        header.set_margin_start(10);
        header.set_margin_end(10);
        header.append(&top);
        header.append(&prompt);
        header.append(&names);
        header.append(&description);
        let page = column(20);
        margins(&page, 22);
        page.append(&header);
        page.append(&grid);
        page.append(&error);
        page.append(&more);
        page.append(&foot);
        let root = column(0);
        root.append(&scroller(&page));
        MoreView {
            root,
            back,
            tape,
            cassette,
            shuffle,
            prompt,
            play_mark,
            title,
            description,
            grid,
            error,
            more,
            foot,
            shown: RefCell::default(),
            act: act.clone(),
        }
    }

    pub fn sync(&self, s: &Session, covers: &Rc<Covers>) {
        let Some(id) = s.more.id else { return };
        let (is_vhs, is_cyber) = (id == SectionId::Vhs, id == SectionId::Cyber);
        let words = words(id);
        toggle_class(&self.root, "vhs", is_vhs);
        toggle_class(&self.root, "cyber", is_cyber);
        toggle_class(&self.root, "cristal", !is_vhs && !is_cyber);
        self.back.set_label(words.back);
        for widget in [
            self.tape.upcast_ref::<gtk::Widget>(),
            self.cassette.upcast_ref(),
            self.play_mark.upcast_ref(),
            self.foot.upcast_ref(),
        ] {
            widget.set_visible(is_vhs);
        }
        self.shuffle.set_visible(!is_vhs);
        self.prompt.set_visible(is_cyber);
        self.title.set_text(&match id {
            SectionId::Vhs => id.title().to_uppercase(),
            SectionId::Cyber => "TERMINAL SUDO CYBERMINT █".into(),
            _ => id.title().into(),
        });
        self.description.set_text(&s.more.description);

        let is_loading = matches!(s.more.status, Status::Loading);
        self.more.set_sensitive(!is_loading && !s.more.is_finished);
        self.more.set_label(match () {
            () if is_loading => words.loading,
            () if s.more.is_finished => words.end,
            () => words.more,
        });
        let error = match &s.more.status {
            Status::Failed(e) => e.as_str(),
            _ => "",
        };
        self.error.set_text(error);
        self.error.set_visible(!error.is_empty());

        self.fill(s, covers);
        for card in self.shown.borrow().iter() {
            card.mark(s);
        }
    }

    /// Las tandas nuevas se añaden al final, sin rehacer lo que ya se ve.
    fn fill(&self, s: &Session, covers: &Rc<Covers>) {
        let mut shown = self.shown.borrow_mut();
        let tracks = &s.more.tracks;
        let is_longer = shown.len() <= tracks.len()
            && shown.iter().zip(tracks).all(|(card, t)| card.id == t.id);
        if !is_longer {
            self.grid.remove_all();
            shown.clear();
        }
        for (i, track) in tracks.iter().enumerate().skip(shown.len()) {
            let act = self.act.clone();
            let card = Card::new(track, covers, move || act(Action::PlayMore(i)));
            card.button.set_halign(Align::Center);
            self.grid.insert(&card.button, -1);
            shown.push(card);
        }
    }
}
