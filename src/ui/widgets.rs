//! Wiederkehrende Bausteine im Stil der Vorlage.

use rune::{Color, Cursor, El, Icon, TextEdit, Tx, col, el, icon, row, text, text_input};

use super::theme::{self as t, c};
use crate::app::App;

/// Text mit Textmarker-Hervorhebung hinter der unteren Hälfte, wie die Fächer der Vorlage.
pub fn marker(label: impl Into<String>, farbe: Color, stil: rune::tok::TextStyle) -> El {
    let klar = Color::TRANSPARENT;
    text(label.into())
        .font(stil)
        .color(t::tinte())
        .px(3.0)
        .radius(t::R_KLEIN)
        .linear_gradient(std::f32::consts::PI, [(0.0, klar), (0.42, klar), (0.42, farbe), (0.92, farbe), (0.92, klar), (1.0, klar)])
        .truncate()
}

/// Pastell-Label mit voller Füllung, wie die Monatszeilen der Vorlage.
pub fn label_fuellung(label: impl Into<String>, farbe: Color) -> El {
    el().h(19.0).px(6.0).items_center().fill(farbe).radius(t::R_KLEIN).child(text(label.into()).font(t::KLEIN_FETT).color(t::tinte()).truncate())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Art {
    Primaer,
    Normal,
    Leise,
    Gefahr,
}

/// Ein Knopf. `kurz` zeigt das Tastenkürzel daneben.
pub fn knopf(schluessel: &str, label: &str, symbol: Option<&'static Icon>, art: Art, kurz: Option<&str>) -> El {
    let (fill, farbe, rand) = match art {
        Art::Primaer => (t::tinte(), t::papier(), t::tinte()),
        Art::Normal => (t::papier(), t::tinte(), t::tinte()),
        Art::Leise => (Color::TRANSPARENT, t::tinte(), Color::TRANSPARENT),
        Art::Gefahr => (t::papier(), t::rot(), t::rot()),
    };
    let mut r = row()
        .key(schluessel.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(t::H)
        .px(t::S3)
        .gap(t::S2)
        .items_center()
        .radius(t::R)
        .fill(fill)
        .border(t::RAHMEN, rand)
        .cursor(Cursor::Pointer)
        .hover(if art == Art::Primaer { Color::WHITE.alpha(0.12) } else { t::hover() })
        .press(t::tinte().alpha(0.1));
    if let Some(i) = symbol {
        r = r.child(icon(i, 16.0).color(farbe));
    }
    r = r.child(text(label.to_string()).font(t::KNOPF).color(farbe));
    if let Some(k) = kurz {
        r = r.child(taste_auf(k, art == Art::Primaer));
    }
    r
}

/// Tastenkappe wie auf einer Tastatur.
pub fn taste(k: &str) -> El {
    taste_auf(k, false)
}

fn taste_auf(k: &str, dunkel: bool) -> El {
    let (fill, farbe, rand) = if dunkel {
        (Color::WHITE.alpha(0.16), t::papier(), Color::WHITE.alpha(0.35))
    } else {
        (t::papier(), t::tinte_weich(), c(0xcfcdd6))
    };
    el().h(19.0)
        .min_w(19.0)
        .px(5.0)
        .center()
        .radius(t::R_KLEIN)
        .fill(fill)
        .border_sides([1.0, 1.0, 2.0, 1.0], rand)
        .child(text(k.to_string()).font(t::TASTE).color(farbe))
}

/// Gelbes Datums-Badge wie bei "Key dates".
pub fn datum_badge(s: &str) -> El {
    el().w(62.0)
        .h(22.0)
        .center()
        .radius(t::R_KLEIN)
        .fill(t::gelb_badge())
        .border(1.0, t::tinte())
        .child(text(s.to_string()).font(t::KLEIN_FETT).color(t::tinte()))
}

/// Kleine Wert-Pille in Stufenfarbe.
pub fn wert_pille(w: crate::model::Wert) -> El {
    use crate::model::Wert;
    let (fill, txt) = match w {
        Wert::Punkte(p) => (t::stufe(p), crate::model::punkte_text(p)),
        Wert::Abwesend => (t::grau(), "abw.".into()),
        Wert::Entfernt => (t::papier(), "–".into()),
    };
    el().h(22.0).min_w(34.0).px(7.0).center().radius(t::R_KLEIN).fill(fill).border(1.0, t::tinte().alpha(0.25))
        .child(text(txt).font(t::KLEIN_FETT).color(t::tinte()))
}

pub struct Kennzahl {
    pub titel: String,
    pub wert: String,
    pub unter: String,
    pub betont: bool,
    pub anteil: Option<f32>,
}

impl Kennzahl {
    pub fn neu(titel: impl Into<String>, wert: impl Into<String>, unter: impl Into<String>) -> Kennzahl {
        Kennzahl { titel: titel.into(), wert: wert.into(), unter: unter.into(), betont: false, anteil: None }
    }

    pub fn betont(mut self, anteil: Option<f32>) -> Kennzahl {
        self.betont = true;
        self.anteil = anteil;
        self
    }
}

/// Die Kennzahlen-Leiste: ein umrandeter Kasten, durch Linien geteilt, eine Zelle gelb betont.
pub fn kennzahlen(schluessel: &str, zahlen: Vec<Kennzahl>) -> El {
    let n = zahlen.len();
    let mut r = row().key(schluessel.to_string()).w_full().h(92.0).border(t::RAHMEN, t::tinte()).border_layout().clip_rounded(0.0);
    for (i, k) in zahlen.into_iter().enumerate() {
        let mut zelle = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .px(14.0)
            .py(11.0)
            .gap(t::S1)
            .fill(if k.betont { t::gelb_weich() } else { t::papier() });
        if i + 1 < n {
            zelle = zelle.border_sides([0.0, 1.0, 0.0, 0.0], t::linie());
        }
        zelle = zelle
            .child(text(k.titel).font(t::KLEIN_FETT).color(t::tinte_weich()).truncate())
            .child(text(k.wert).font(t::ZAHL).color(t::tinte()).truncate());
        if let Some(a) = k.anteil {
            zelle = zelle.child(fortschritt(a, 6.0).mt(4.0));
        } else {
            zelle = zelle.child(text(k.unter).font(t::KLEIN).color(t::tinte_weich()).truncate());
        }
        r = r.child(zelle);
    }
    r
}

pub fn fortschritt(anteil: f32, hoehe: f32) -> El {
    let a = anteil.clamp(0.0, 1.0);
    row().w_full()
        .h(hoehe)
        .fill(t::fortschritt_spur())
        .border(1.0, t::tinte())
        .border_layout()
        .child(el().h_full().grow(a.max(0.0001)).fill(t::fortschritt()))
        .child(el().h_full().grow((1.0 - a).max(0.0001)))
}

pub type Aktion = fn(&mut App, &mut Tx);

/// Kopfbereich: Breadcrumb, Oberzeile, Titel mit Handschrift-Wort und Zitat.
pub struct Kopf<'a> {
    pub zurueck: Option<(&'a str, Aktion)>,
    pub oberzeile: String,
    pub titel: String,
    pub hand: String,
}

pub fn kopf(k: Kopf<'_>) -> El {
    let mut c = col().gap(t::S1);
    if let Some((label, aktion)) = k.zurueck {
        c = c.child(
            row().key("zurueck")
                .self_start()
                .gap(t::S1)
                .items_center()
                .mb(t::S2)
                .cursor(Cursor::Pointer)
                .role("link")
                .focusable(true)
                .on_press(move |s: &mut App, tx: &mut Tx| aktion(s, tx))
                .child(icon(&super::icons::ZURUECK, 12.0).color(t::tinte_weich()))
                .child(text(label.to_string()).font(t::KLEIN).color(t::tinte_weich())),
        );
    }
    c = c.child(text(k.oberzeile).font(t::KLEIN).color(t::tinte_weich()).mb(2.0));
    c = c.child(
        row().items_end()
            .gap(t::S3)
            .child(text(k.titel).font(t::TITEL).color(t::tinte()))
            .child(text(k.hand).font(t::TITEL_HAND).color(t::tinte()).mb(-2.0)),
    );
    c
}

pub fn abschnitt(titel: &str) -> El {
    text(titel.to_string()).font(t::ABSCHNITT).color(t::tinte())
}

/// Eingabefeld mit Rahmen und optionalem Label darüber.
pub fn feld(
    schluessel: &str,
    label: Option<&str>,
    edit: &TextEdit,
    zugriff: fn(&mut App) -> &mut TextEdit,
    platzhalter: &str,
) -> El {
    let eingabe = text_input(edit, t::EINGABE)
        .key(schluessel.to_string())
        .label(label.unwrap_or(platzhalter).to_string())
        .on_edit(zugriff)
        .placeholder(platzhalter.to_string(), t::tinte_leise())
        .caret(t::tinte(), t::gelb().alpha(0.45))
        .color(t::tinte())
        .grow(1.0)
        .shrink();
    let kasten = row()
        .w_full()
        .h(t::H)
        .px(t::S3)
        .items_center()
        .radius(t::R)
        .fill(t::papier())
        .border(t::RAHMEN, t::tinte())
        .child(eingabe);
    match label {
        Some(l) => col().w_full().gap(t::S1).child(text(l.to_string()).font(t::KLEIN_FETT).color(t::tinte_weich())).child(kasten),
        None => kasten,
    }
}

/// Mehrzeiliges Eingabefeld.
pub fn feld_mehrzeilig(
    schluessel: &str,
    edit: &TextEdit,
    zugriff: fn(&mut App) -> &mut TextEdit,
    platzhalter: &str,
    hoehe: f32,
) -> El {
    let eingabe = text_input(edit, t::EINGABE)
        .key(schluessel.to_string())
        .label(platzhalter.to_string())
        .on_edit(zugriff)
        .return_inserts_newline(true)
        .placeholder(platzhalter.to_string(), t::tinte_leise())
        .caret(t::tinte(), t::gelb().alpha(0.45))
        .color(t::tinte())
        .w_full()
        .wrap_anywhere()
        .animate_edit_layout();
    let innen = hoehe - 2.0 * t::S3;
    let ansicht = col()
        .key(format!("{schluessel}-scroll"))
        .w_full()
        .h(innen)
        .min_h(0.0)
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .scroll_edge_fade(t::S4)
        .child(eingabe);
    col().w_full()
        .h(hoehe)
        .padding(t::S3)
        .radius(t::R)
        .fill(t::papier())
        .border(t::RAHMEN, t::tinte())
        .clip_rounded(t::R)
        .child(ansicht)
}

pub fn hinweis(symbol: &'static Icon, text_: &str, farbe: Color) -> El {
    row().gap(t::S2)
        .items_start()
        .child(icon(symbol, 15.0).color(farbe).mt(1.0))
        .child(text(text_.to_string()).font(t::TEXT).color(t::tinte()).wrap().grow(1.0).shrink())
}

pub fn kasten() -> El {
    col().border(t::RAHMEN, t::tinte()).border_layout().padding(t::S5).gap(t::S3).fill(t::papier())
}

pub fn leer(titel: &str, text_: &str) -> El {
    col().w_full()
        .py(40.0)
        .gap(t::S2)
        .items_center()
        .child(text(titel.to_string()).font(t::HAND_KLEIN).color(t::tinte()))
        .child(text(text_.to_string()).font(t::TEXT).color(t::tinte_weich()).wrap().max_w(460.0).align(rune::Align::Center))
}

pub fn kontrollkaestchen(schluessel: &str, an: bool, label: &str, aktion: fn(&mut App, &mut Tx)) -> El {
    row().key(schluessel.to_string())
        .role("checkbox")
        .checked(an)
        .label(label.to_string())
        .focusable(true)
        .gap(t::S2)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| aktion(s, tx))
        .child(
            el().size(18.0, 18.0)
                .center()
                .radius(t::R_KLEIN)
                .border(1.4, t::tinte())
                .fill(if an { t::tinte() } else { t::papier() })
                .child(if an { icon(&super::icons::HAKEN, 13.0).color(t::papier()) } else { el() }),
        )
        .child(text(label.to_string()).font(t::TEXT).color(t::tinte()).wrap().shrink())
}

pub fn fehlerzeile(f: &Option<String>) -> El {
    match f {
        Some(f) => hinweis(&super::icons::WARNUNG, f, t::rot()),
        None => el(),
    }
}
