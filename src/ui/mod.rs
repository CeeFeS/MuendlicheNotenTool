//! Oberfläche: Wurzelansicht, Seitenleiste und Tastatursteuerung.

pub mod icons;
mod lock;
mod manage;
mod overlays;
mod overview;
mod rate;
mod settings;
mod student;
pub mod theme;
mod updates;
mod widgets;

use rune::{Cursor, Cx, El, Icon, Key, KeyEvent, ScrollSpec, Tx, col, el, icon, row, text};

use crate::app::{App, Overlay, Phase, Screen};
use theme as t;

pub fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let inhalt = match &s.phase {
        Phase::Einrichten => lock::einrichten(s),
        Phase::Schluessel(k) => lock::schluessel(s, k),
        Phase::Gesperrt => lock::gesperrt(s),
        Phase::Offen => haupt(s),
    };
    let mut wurzel = el().key("wurzel").w_full().h_full().fill(t::seitenleiste()).child(inhalt);
    if s.offen() && s.ui.overlay != Overlay::Keins {
        wurzel = wurzel.child(overlays::overlay(s));
    }
    if let Some(toast) = &s.sys.toast {
        wurzel = wurzel.child(
            row().key("toast-ebene")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .items_end()
                .justify_center()
                .pb(26.0)
                .inert()
                .child(
                    row().key("toast")
                        .px(16.0)
                        .h(38.0)
                        .gap(t::S2)
                        .items_center()
                        .radius(t::R)
                        .fill(if toast.fehler { t::rot() } else { t::tinte() })
                        .child(icon(if toast.fehler { &icons::WARNUNG } else { &icons::HAKEN }, 15.0).color(t::papier()))
                        .child(text(toast.text.clone()).font(t::TEXT_FETT).color(t::papier())),
                ),
        );
    }
    wurzel
}

fn haupt(s: &App) -> El {
    let seite = match s.ui.screen {
        Screen::Bewerten => rate::ansicht(s),
        Screen::Uebersicht => overview::ansicht(s),
        Screen::Schueler(id) => student::ansicht(s, id),
        Screen::Klassen => manage::ansicht(s),
        Screen::Einstellungen => settings::ansicht(s),
    };
    row().w_full()
        .h_full()
        .child(seitenleiste(s))
        .child(
            col().key("blatt")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h_full()
                .min_h(0.0)
                .mt(10.0)
                .fill(t::papier())
                .border_sides([1.2, 0.0, 0.0, 1.2], t::tinte())
                .child(updates::balken(s))
                .child(
                    col().key(format!("inhalt-{:?}", std::mem::discriminant(&s.ui.screen)))
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .scroll(ScrollSpec { stick_bottom: false })
                        .child(col().w_full().max_w(1180.0).px(t::S6).pt(t::S6).pb(48.0).gap(t::S5).child(seite)),
                ),
        )
}

fn nav(schluessel: &str, symbol: &'static Icon, label: &str, aktiv: bool, kurz: &str, aktion: fn(&mut App, &mut Tx)) -> El {
    let mut r = row()
        .key(schluessel.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(t::H_KLEIN)
        .px(8.0)
        .gap(t::S2)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| aktion(s, tx))
        .child(icon(symbol, 15.0).color(t::tinte()))
        .child(text(label.to_string()).font(t::NAV).color(t::tinte()).grow(1.0).shrink().truncate())
        .child(text(kurz.to_string()).font(t::WINZIG).color(t::tinte_leise()));
    r = if aktiv { r.fill(t::papier()).border(t::RAHMEN, t::tinte()) } else { r.hover(t::hover()) };
    r.help(format!("{label} ({kurz})"))
}

fn sektion(titel: &str) -> El {
    text(titel.to_string()).font(t::KLEIN).color(t::tinte_weich()).mt(14.0).mb(4.0).px(2.0)
}

fn seitenleiste(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let screen = s.ui.screen;
    let mut c = col()
        .key("seitenleiste")
        .w(214.0)
        .h_full()
        .px(12.0)
        .pt(18.0)
        .pb(14.0)
        .gap(t::S1)
        .child(text("Mündliche").font(t::APP_TITEL).color(t::tinte()).px(2.0))
        .child(text("Noten").font(t::APP_TITEL).color(t::tinte()).px(2.0))
        .child(text(format!("Schuljahr {}", d.einstellungen.schuljahr)).font(t::KLEIN).color(t::tinte_weich()).px(2.0).mt(2.0))
        .child(sektion("Heute"))
        .child(nav("nav-bewerten", &icons::BEWERTEN, "Bewerten", screen == Screen::Bewerten, "Strg+B", |s, tx| {
            s.ui.screen = Screen::Bewerten;
            s.cursor_auf_start();
            tx.instant();
        }))
        .child(nav("nav-uebersicht", &icons::RASTER, "Übersicht", screen == Screen::Uebersicht, "Strg+U", |s, tx| {
            s.ui.screen = Screen::Uebersicht;
            tx.instant();
        }))
        .child(sektion("Kurse"));
    let kurse = d.kurse_sortiert();
    if kurse.is_empty() {
        c = c.child(text("Noch keine Kurse").font(t::KLEIN).color(t::tinte_leise()).px(8.0).py(4.0));
    }
    let mut liste = col().gap(t::S1);
    for (i, k) in kurse.iter().enumerate() {
        let id = k.id;
        let aktiv = s.ui.kurs == Some(id) && matches!(screen, Screen::Bewerten | Screen::Uebersicht | Screen::Schueler(_));
        let offen = d.offene_stunde(id).is_some();
        let mut r = row()
            .key(format!("nav-kurs-{id}"))
            .role("button")
            .label(d.kurs_name(id))
            .focusable(true)
            .h(t::H_KLEIN)
            .px(10.0)
            .gap(t::S2)
            .items_center()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| {
                let ziel = match s.ui.screen {
                    Screen::Uebersicht => Screen::Uebersicht,
                    _ => Screen::Bewerten,
                };
                s.kurs_waehlen(id, ziel, tx);
            })
            .child(widgets::marker(d.kurs_name(id), t::marker(usize::from(k.farbe)), t::NAV).shrink())
            .child(el().grow(1.0));
        if offen {
            r = r.child(el().size(7.0, 7.0).radius(3.5).fill(t::fortschritt()).help("Stunde läuft noch"));
        }
        if i < 9 {
            r = r.child(text(format!("Strg+{}", i + 1)).font(t::WINZIG).color(t::tinte_leise()));
        }
        r = if aktiv { r.fill(t::papier()).border(t::RAHMEN, t::tinte()) } else { r.hover(t::hover()) };
        liste = liste.child(r);
    }
    c = c.child(liste.scroll(ScrollSpec { stick_bottom: false }).shrink().min_h(0.0));
    c = c
        .child(sektion("Verwaltung"))
        .child(nav("nav-klassen", &icons::KLASSEN, "Klassen & Kurse", screen == Screen::Klassen, "", |s, tx| {
            s.ui.screen = Screen::Klassen;
            if s.ui.klasse.is_none() {
                s.ui.klasse = s.daten().and_then(|d| d.klassen.first().map(|k| k.id));
                s.ui.neue_klasse = s.ui.klasse.is_none();
            }
            tx.instant();
        }))
        .child(nav("nav-einstellungen", &icons::REGLER, "Einstellungen", screen == Screen::Einstellungen, "Strg+,", |s, tx| {
            s.einstellungen_laden();
            s.ui.screen = Screen::Einstellungen;
            tx.instant();
        }))
        .child(el().grow(1.0).min_h(8.0))
        .child(sektion("Hilfe"))
        .child(nav("nav-suche", &icons::SUCHE, "Suchen", false, "Strg+K", overlays::suche_oeffnen))
        .child(nav("nav-hilfe", &icons::TASTATUR, "Tastenkürzel", false, "?", |s, _| s.ui.overlay = Overlay::Hilfe))
        .child(nav("nav-sperren", &icons::SCHLOSS, "Sperren", false, "Strg+L", |s, tx| s.sperren(tx)));
    c
}

/// Fensterweite Tastatursteuerung. Läuft vor fokussierten Feldern; Tippen in Feldern bleibt frei.
pub fn tasten(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if !s.offen() {
        return false;
    }
    s.aktivitaet(tx);
    if ev.is_command('l') {
        s.sperren(tx);
        return true;
    }
    if s.ui.overlay == Overlay::NeuesPasswort {
        return false;
    }
    if ev.is_command('k') {
        overlays::suche_oeffnen(s, tx);
        return true;
    }
    if s.ui.overlay != Overlay::Keins {
        return overlays::tasten(s, ev, tx);
    }
    if ev.is_command('b') {
        s.ui.screen = Screen::Bewerten;
        s.cursor_auf_start();
        tx.instant();
        return true;
    }
    if ev.is_command('u') {
        s.ui.screen = Screen::Uebersicht;
        tx.instant();
        return true;
    }
    if ev.is_command(',') {
        s.einstellungen_laden();
        s.ui.screen = Screen::Einstellungen;
        tx.instant();
        return true;
    }
    if let Key::Command(ch) = ev.key
        && let Some(n) = ch.to_digit(10)
        && n >= 1
    {
        let ziel = s.daten().and_then(|d| d.kurse_sortiert().get(n as usize - 1).map(|k| k.id));
        if let Some(kurs) = ziel {
            let screen = if s.ui.screen == Screen::Uebersicht { Screen::Uebersicht } else { Screen::Bewerten };
            s.kurs_waehlen(kurs, screen, tx);
        }
        return true;
    }
    if ev.is_command('p')
        && let Screen::Schueler(id) = s.ui.screen
    {
        student::drucken(s, id, tx);
        return true;
    }
    if s.ui.screen == Screen::Bewerten {
        return rate::tasten(s, ev, tx);
    }
    if tx.text_focused() {
        return false;
    }
    if matches!(&ev.key, Key::Text(t) if t == "?") || ev.key == Key::Function(1) {
        s.ui.overlay = Overlay::Hilfe;
        return true;
    }
    if ev.key == Key::Escape
        && let Screen::Schueler(_) = s.ui.screen
    {
        s.ui.screen = Screen::Uebersicht;
        tx.instant();
        return true;
    }
    false
}
