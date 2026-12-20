//! Klassen und Kurse: Namen einfügen oder per CSV importieren, Fächer anlegen, Kinder verwalten.

use rune::{ClipboardContent, Cursor, El, FileDialogOptions, Key, KeyEvent, Tx, col, el, icon, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, Kopf, knopf};
use crate::app::{App, Overlay, setzen};
use crate::model::{self, Id};

fn einfuegen(_s: &mut App, tx: &mut Tx) {
    tx.read_clipboard(|s: &mut App, inhalt: &ClipboardContent, tx: &mut Tx| {
        let neu = inhalt.text().trim().to_string();
        if neu.is_empty() {
            s.fehler("Die Zwischenablage enthält keinen Text.", tx);
            return;
        }
        let mut text = s.f.namen.text.trim_end().to_string();
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&neu);
        setzen(&mut s.f.namen, &text);
        let n = model::namen_parsen(&neu).len();
        s.melden(format!("{n} Namen eingefügt"), tx);
    });
}

fn csv_importieren(_s: &mut App, tx: &mut Tx) {
    let mut optionen = FileDialogOptions::new().filter("Namensliste (CSV, TXT)", &["csv", "txt"]);
    optionen.title = "Namensliste importieren".into();
    tx.open_file(optionen, |s: &mut App, ergebnis, tx: &mut Tx| match ergebnis {
        Ok(Some(pfad)) => {
            let gelesen = std::fs::read(&pfad).map_err(|e| e.to_string()).and_then(|b| model::csv_parsen(&b));
            match gelesen {
                Ok(namen) => {
                    let zeilen: Vec<String> = namen
                        .iter()
                        .map(|(v, n)| if v.is_empty() { n.clone() } else { format!("{n}, {v}") })
                        .collect();
                    let mut text = s.f.namen.text.trim_end().to_string();
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(&zeilen.join("\n"));
                    setzen(&mut s.f.namen, &text);
                    s.melden(format!("{} Namen aus der Datei übernommen. Bitte kurz prüfen.", namen.len()), tx);
                }
                Err(e) => s.fehler(e, tx),
            }
        }
        Ok(None) => {}
        Err(e) => s.fehler(format!("Dialog nicht verfügbar: {e:?}"), tx),
    });
}

pub fn ansicht(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let kopf = widgets::kopf(Kopf {
        zurueck: None,
        oberzeile: format!("Schuljahr {} · Verwaltung", d.einstellungen.schuljahr),
        titel: "Klassen".into(),
        hand: "& Kurse".into(),
    });

    let mut liste = col().key("klassenliste").w(250.0).gap(t::S2);
    let mut klassen: Vec<_> = d.klassen.iter().collect();
    klassen.sort_by_key(|k| k.name.to_lowercase());
    for (i, k) in klassen.iter().enumerate() {
        let id = k.id;
        let aktiv = !s.ui.neue_klasse && s.ui.klasse == Some(id);
        let kurse: Vec<String> = d.kurse.iter().filter(|x| x.klasse_id == id).map(|x| x.fach.clone()).collect();
        let mut karte = col()
            .key(format!("klasse-{id}"))
            .role("button")
            .label(format!("Klasse {}", k.name))
            .focusable(true)
            .padding(12.0)
            .gap(t::S1)
            .cursor(Cursor::Pointer)
            .border(t::RAHMEN, if aktiv { t::tinte() } else { t::linie() })
            .border_layout()
            .fill(if aktiv { t::auswahl() } else { t::papier() })
            .hover(t::hover())
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.ui.klasse = Some(id);
                s.ui.neue_klasse = false;
                tx.instant();
            })
            .child(widgets::label_fuellung(k.name.clone(), t::marker(i)))
            .child(text(format!("{} Kinder", k.aktive().len())).font(t::KLEIN).color(t::tinte_weich()));
        if !kurse.is_empty() {
            karte = karte.child(text(kurse.join(" · ")).font(t::KLEIN_FETT).color(t::tinte()).wrap());
        }
        liste = liste.child(karte);
    }
    liste = liste.child(
        knopf("neue-klasse", "Neue Klasse", Some(&icons::PLUS), if s.ui.neue_klasse { Art::Primaer } else { Art::Normal }, None).on_press(
            |s: &mut App, tx: &mut Tx| {
                s.ui.neue_klasse = true;
                tx.focus_when_shown("klassenname", false);
            },
        ),
    );

    let editor = if s.ui.neue_klasse || s.ui.klasse.and_then(|k| d.klasse(k)).is_none() {
        neue_klasse(s)
    } else {
        klasse_bearbeiten(s, s.ui.klasse.unwrap_or(0))
    };

    col().gap(t::S5).child(kopf).child(row().w_full().gap(t::S5).items_start().child(liste).child(editor.grow(1.0).shrink().min_w(0.0)))
}

fn namensbereich(s: &App, ziel: &str) -> El {
    let vorschau = model::namen_parsen(&s.f.namen.text);
    let mut chips = row().gap(t::S2).flex_wrap();
    for (v, n) in vorschau.iter().take(60) {
        let name = if v.is_empty() { n.clone() } else { format!("{v} {n}") };
        chips = chips.child(el().h(24.0).px(8.0).center().radius(t::R).fill(t::zelle()).border(1.0, t::zelle_rand()).child(text(name).font(t::KLEIN).color(t::tinte())));
    }
    if vorschau.len() > 60 {
        chips = chips.child(text(format!("… und {} weitere", vorschau.len() - 60)).font(t::KLEIN).color(t::tinte_weich()));
    }
    col().gap(t::S3)
        .child(
            col().gap(t::S1)
                .child(text("Namen – ein Name pro Zeile").font(t::KLEIN_FETT).color(t::tinte_weich()))
                .child(text("„Nachname, Vorname“ oder „Vorname Nachname“").font(t::KLEIN).color(t::tinte_leise()).wrap()),
        )
        .child(widgets::feld_mehrzeilig("namen", &s.f.namen, |s| &mut s.f.namen, &format!("Namen hier einfügen oder tippen …\nMüller, Anna\nBen Schmidt\n\n{ziel}"), 170.0))
        .child(
            row().gap(t::S2)
                .flex_wrap()
                .child(knopf("einfuegen", "Aus Zwischenablage einfügen", Some(&icons::EINFUEGEN), Art::Normal, None).on_press(einfuegen))
                .child(knopf("csv", "CSV-Datei importieren", Some(&icons::HOCH), Art::Normal, None).on_press(csv_importieren)),
        )
        .child(if vorschau.is_empty() {
            el()
        } else {
            col().gap(t::S2)
                .child(text(format!("{} Namen erkannt", vorschau.len())).font(t::KLEIN_FETT).color(t::gruen()))
                .child(chips)
        })
}

fn neue_klasse(s: &App) -> El {
    widgets::kasten()
        .key("neue-klasse-editor")
        .gap(t::S3)
        .child(widgets::abschnitt("Neue Klasse"))
        .child(
            widgets::feld("klassenname", Some("Klassenname"), &s.f.klassenname, |s| &mut s.f.klassenname, "z. B. 7b").on_key_preview(
                |_: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.key == Key::Enter {
                        tx.focus("namen", false);
                        return true;
                    }
                    false
                },
            ),
        )
        .child(namensbereich(s, "Tipp: Liste aus Excel, WebUntis oder der Schulverwaltung kopieren."))
        .child(widgets::hinweis(&icons::SCHILD, "Danach legst du die Fächer an (z. B. Mathe, Physik). Alle Fächer einer Klasse nutzen dieselbe Namensliste.", t::tinte_weich()))
        .child(knopf("klasse-anlegen", "Klasse anlegen", Some(&icons::HAKEN), Art::Primaer, None).self_end().on_press(|s: &mut App, tx: &mut Tx| s.klasse_anlegen(tx)))
}

fn klasse_bearbeiten(s: &App, id: Id) -> El {
    let Some(d) = s.daten() else { return el() };
    let Some(k) = d.klasse(id) else { return el() };

    let mut kurse = row().gap(t::S2).flex_wrap().items_center();
    for kurs in d.kurse.iter().filter(|x| x.klasse_id == id) {
        let kid = kurs.id;
        let stunden = d.stunden.iter().filter(|x| x.kurs_id == kid).count();
        kurse = kurse.child(
            row().key(format!("kurs-{kid}"))
                .h(t::H)
                .pl(10.0)
                .pr(4.0)
                .gap(t::S2)
                .items_center()
                .border(t::RAHMEN, t::tinte())
                .radius(t::R)
                .child(
                    row().key("oeffnen")
                        .role("button")
                        .label(format!("{} bewerten", kurs.fach))
                        .focusable(true)
                        .gap(t::S2)
                        .items_center()
                        .cursor(Cursor::Pointer)
                        .help("Jetzt bewerten")
                        .on_press(move |s: &mut App, tx: &mut Tx| s.kurs_waehlen(kid, crate::app::Screen::Bewerten, tx))
                        .child(widgets::marker(kurs.fach.clone(), t::marker(usize::from(kurs.farbe)), t::TEXT_FETT))
                        .child(text(format!("{stunden} Std.")).font(t::KLEIN).color(t::tinte_weich()))
                        .child(icon(&icons::BEWERTEN, 14.0).color(t::tinte_weich())),
                )
                .child(
                    el().key("x")
                        .role("button")
                        .label(format!("Kurs {} löschen", kurs.fach))
                        .size(26.0, 26.0)
                        .center()
                        .radius(t::R_KLEIN)
                        .cursor(Cursor::Pointer)
                        .hover(t::hover())
                        .on_press(move |s: &mut App, _: &mut Tx| s.ui.overlay = Overlay::KursLoeschen { kurs: kid })
                        .child(icon(&icons::KREUZ, 14.0).color(t::tinte_weich())),
                ),
        );
    }
    let fach = row()
        .gap(t::S2)
        .flex_wrap()
        .items_end()
        .child(
            widgets::feld("fach", Some("Neues Fach"), &s.f.fach, |s| &mut s.f.fach, "z. B. Mathe").w(260.0).on_key_preview(
                |s: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.key == Key::Enter {
                        s.kurs_anlegen(tx);
                        return true;
                    }
                    false
                },
            ),
        )
        .child(knopf("fach-anlegen", "Fach hinzufügen", Some(&icons::PLUS), Art::Primaer, Some("Enter")).on_press(|s: &mut App, tx: &mut Tx| s.kurs_anlegen(tx)));

    let mut kinder = row().gap(t::S2).flex_wrap();
    let mut alle: Vec<_> = k.schueler.iter().collect();
    alle.sort_by_key(|x| (x.ausgetreten, x.nachname.to_lowercase(), x.vorname.to_lowercase()));
    for kind in alle {
        let kid = kind.id;
        kinder = kinder.child(
            row().key(format!("kind-{kid}"))
                .w(260.0)
                .h(32.0)
                .px(8.0)
                .gap(t::S2)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], t::linie())
                .child(text(kind.name()).font(t::TEXT).color(if kind.ausgetreten { t::tinte_leise() } else { t::tinte() }).truncate().grow(1.0).shrink())
                .child(
                    text(if kind.ausgetreten { "reaktivieren" } else { "ausgetreten" })
                        .key("status")
                        .font(t::KLEIN)
                        .color(t::tinte_weich())
                        .role("button")
                        .focusable(true)
                        .cursor(Cursor::Pointer)
                        .help("Ausgetretene Kinder verschwinden aus dem Durchgang; ihre Bewertungen bleiben erhalten.")
                        .on_press(move |s: &mut App, tx: &mut Tx| s.ausgetreten_umschalten(kid, tx)),
                )
                .child(
                    el().key("loeschen")
                        .role("button")
                        .label(format!("{} endgültig löschen", kind.name()))
                        .size(24.0, 24.0)
                        .center()
                        .radius(t::R_KLEIN)
                        .cursor(Cursor::Pointer)
                        .hover(t::hover())
                        .help("Endgültig löschen, mit allen Bewertungen")
                        .on_press(move |s: &mut App, _: &mut Tx| s.ui.overlay = Overlay::SchuelerLoeschen { schueler: kid })
                        .child(icon(&icons::PAPIERKORB, 13.0).color(t::tinte_leise())),
                ),
        );
    }

    col().key(format!("klasse-editor-{id}"))
        .gap(t::S5)
        .child(
            widgets::kasten()
                .child(row().items_end().gap(t::S3).child(widgets::abschnitt(&format!("Klasse {}", k.name))).child(text(format!("{} Kinder", k.aktive().len())).font(t::KLEIN).color(t::tinte_weich())))
                .child(text("Fächer").font(t::KLEIN_FETT).color(t::tinte_weich()))
                .child(kurse)
                .child(fach),
        )
        .child(widgets::kasten().child(widgets::abschnitt("Kinder")).child(kinder))
        .child(
            widgets::kasten()
                .child(widgets::abschnitt("Kinder hinzufügen"))
                .child(namensbereich(s, "Neue Kinder werden alphabetisch eingeordnet."))
                .child(knopf("namen-hinzufuegen", "Hinzufügen", Some(&icons::PLUS), Art::Primaer, None).self_end().on_press(|s: &mut App, tx: &mut Tx| s.namen_hinzufuegen(tx))),
        )
        .child(
            row().justify_end().child(
                knopf("klasse-loeschen", "Klasse endgültig löschen", Some(&icons::PAPIERKORB), Art::Gefahr, None).on_press(move |s: &mut App, tx: &mut Tx| {
                    crate::app::leeren(&mut s.f.bestaetigung);
                    s.ui.overlay = Overlay::KlasseLoeschen { klasse: id };
                    tx.focus_when_shown("bestaetigung", false);
                }),
            ),
        )
}
