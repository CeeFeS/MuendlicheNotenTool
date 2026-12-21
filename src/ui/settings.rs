//! Einstellungen: Schuljahr und Halbjahre, Umrechnungstabelle, Mindestanzahl, Sperrzeit,
//! Reihenfolge und Startrotation, Passwort sowie Sicherung exportieren und einspielen.

use rune::{Color, Cursor, El, FileDialogOptions, Tx, col, el, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, Kopf, knopf};
use crate::app::{App, Overlay};
use crate::grading;
use crate::model::Sortierung;

fn exportieren(s: &mut App, tx: &mut Tx) {
    s.speichern_jetzt();
    if let Some(sp) = &s.sys.speicher {
        sp.warten();
    }
    let quelle = s.sys.pfade.datei();
    let mut optionen = FileDialogOptions::new().filter("Sicherung von Mündliche Noten", &["mnoten"]);
    optionen.title = "Sicherung exportieren".into();
    optionen.file_name = Some(format!("muendliche-noten-sicherung-{}.mnoten", chrono::Local::now().format("%Y-%m-%d")));
    tx.save_file(optionen, move |s: &mut App, ergebnis, tx: &mut Tx| match ergebnis {
        Ok(Some(ziel)) => match std::fs::read(&quelle).and_then(|b| crate::store::atomar_schreiben(&ziel, &b)) {
            Ok(()) => s.melden("Sicherung exportiert (verschlüsselt, gleiches Passwort)", tx),
            Err(e) => s.fehler(format!("Export fehlgeschlagen: {e}"), tx),
        },
        Ok(None) => {}
        Err(e) => s.fehler(format!("Dialog nicht verfügbar: {e:?}"), tx),
    });
}

fn importieren(_s: &mut App, tx: &mut Tx) {
    let mut optionen = FileDialogOptions::new().filter("Sicherung von Mündliche Noten", &["mnoten"]);
    optionen.title = "Sicherung einspielen".into();
    tx.open_file(optionen, |s: &mut App, ergebnis, tx: &mut Tx| match ergebnis {
        Ok(Some(pfad)) => match std::fs::read(&pfad) {
            Ok(bytes) if crate::store::ist_datendatei(&bytes) => s.ui.overlay = Overlay::Import { bytes },
            Ok(_) => s.fehler("Diese Datei ist keine Sicherung von Mündliche Noten.", tx),
            Err(e) => s.fehler(format!("Datei nicht lesbar: {e}"), tx),
        },
        Ok(None) => {}
        Err(e) => s.fehler(format!("Dialog nicht verfügbar: {e:?}"), tx),
    });
}

fn reihenfolge(aktuell: Sortierung) -> El {
    let mut liste = col()
        .key("sortierung")
        .role("radiogroup")
        .label("Reihenfolge im Durchgang")
        .gap(t::S1)
        .child(text("Reihenfolge im Durchgang").font(t::KLEIN_FETT).color(t::tinte_weich()).mb(t::S1));
    for sortierung in Sortierung::ALLE {
        let gewaehlt = sortierung == aktuell;
        liste = liste.child(
            row().key(format!("sortierung-{sortierung:?}"))
                .role("radio")
                .checked(gewaehlt)
                .label(sortierung.name())
                .focusable(true)
                .min_h(t::H)
                .px(t::S3)
                .py(t::S1)
                .gap(t::S3)
                .items_center()
                .radius(t::R)
                .cursor(Cursor::Pointer)
                .fill(if gewaehlt { t::auswahl() } else { t::papier() })
                .border(t::RAHMEN, if gewaehlt { t::tinte() } else { Color::TRANSPARENT })
                .hover(t::hover())
                .on_press(move |s: &mut App, tx: &mut Tx| s.sortierung_setzen(sortierung, tx))
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .radius(8.0)
                        .border(1.4, t::tinte())
                        .child(if gewaehlt { el().size(8.0, 8.0).radius(4.0).fill(t::tinte()) } else { el() }),
                )
                .child(text(sortierung.name()).font(t::TEXT_FETT).color(t::tinte()).w(250.0).shrink().truncate())
                .child(text(sortierung.beschreibung()).font(t::KLEIN).color(t::tinte_weich()).grow(1.0).shrink().truncate()),
        );
    }
    liste
}

pub fn ansicht(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let e = &d.einstellungen;
    let kopf = widgets::kopf(Kopf {
        zurueck: None,
        oberzeile: format!("Schuljahr {} · Verwaltung", e.schuljahr),
        titel: "Einstellungen".into(),
        hand: "& Sicherheit".into(),
    });

    let hj = |i: usize| -> fn(&mut App) -> &mut rune::TextEdit {
        match i {
            0 => |s| &mut s.f.hj[0],
            1 => |s| &mut s.f.hj[1],
            2 => |s| &mut s.f.hj[2],
            _ => |s| &mut s.f.hj[3],
        }
    };
    let schuljahr = widgets::kasten()
        .key("schuljahr")
        .child(widgets::abschnitt("Schuljahr"))
        .child(widgets::feld("schuljahr-feld", Some("Bezeichnung"), &s.f.schuljahr, |s| &mut s.f.schuljahr, "2026/27").w(200.0))
        .child(
            row().gap(t::S3)
                .flex_wrap()
                .child(widgets::feld("hj0", Some("1. Halbjahr von"), &s.f.hj[0], hj(0), "TT.MM.JJJJ").w(150.0))
                .child(widgets::feld("hj1", Some("bis"), &s.f.hj[1], hj(1), "TT.MM.JJJJ").w(150.0))
                .child(widgets::feld("hj2", Some("2. Halbjahr von"), &s.f.hj[2], hj(2), "TT.MM.JJJJ").w(150.0))
                .child(widgets::feld("hj3", Some("bis"), &s.f.hj[3], hj(3), "TT.MM.JJJJ").w(150.0)),
        );

    let grenze = |i: usize| -> fn(&mut App) -> &mut rune::TextEdit {
        match i {
            0 => |s| &mut s.f.grenzen[0],
            1 => |s| &mut s.f.grenzen[1],
            2 => |s| &mut s.f.grenzen[2],
            3 => |s| &mut s.f.grenzen[3],
            _ => |s| &mut s.f.grenzen[4],
        }
    };
    let mut felder = row().gap(t::S3).flex_wrap();
    for (i, edit) in s.f.grenzen.iter().enumerate() {
        felder = felder.child(widgets::feld(&format!("grenze-{i}"), Some(&format!("Note {} ab Ø", i + 1)), edit, grenze(i), "0,00").w(110.0));
    }
    let vorschau = match s.grenzen_aus_feldern() {
        Some(g) => {
            let mut c = col().gap(t::S1);
            for (note, bereich) in grading::tabelle(&g) {
                c = c.child(row().gap(t::S3).child(text(format!("Note {note}")).font(t::TEXT_FETT).color(t::tinte()).w(60.0)).child(text(bereich).font(t::TEXT).color(t::tinte())));
            }
            c
        }
        None => widgets::hinweis(&icons::WARNUNG, "Die Grenzen müssen von Note 1 bis 5 fallen und zwischen −2 und +2 liegen.", t::rot()),
    };
    let umrechnung = widgets::kasten()
        .key("umrechnung")
        .child(widgets::abschnitt("Umrechnung in Noten"))
        .child(text("Die Tabelle gilt für alle Kinder gleich und steht auf jedem Bewertungsblatt. Tendenzen: oberes Drittel +, unteres Drittel −.").font(t::KLEIN).color(t::tinte_weich()).wrap())
        .child(felder)
        .child(vorschau)
        .child(
            knopf("standard-grenzen", "Standardwerte", None, Art::Leise, None).self_start().on_press(|s: &mut App, _: &mut Tx| {
                for (f, g) in s.f.grenzen.iter_mut().zip(crate::model::STANDARD_GRENZEN) {
                    crate::app::setzen(f, &format!("{g:.2}").replace('.', ","));
                }
            }),
        );

    let regeln = widgets::kasten()
        .key("regeln")
        .child(widgets::abschnitt("Fairness und Ablauf"))
        .child(
            row().gap(t::S3)
                .flex_wrap()
                .child(widgets::feld("min-bewertungen", Some("Notenvorschlag ab … Bewertungen"), &s.f.min_bewertungen, |s| &mut s.f.min_bewertungen, "5").w(240.0))
                .child(widgets::feld("sperre", Some("Automatisch sperren nach … Minuten"), &s.f.sperre, |s| &mut s.f.sperre, "10").w(240.0)),
        )
        .child(reihenfolge(e.sortierung))
        .child(if e.sortierung.fest() {
            widgets::kontrollkaestchen(
                "rotation",
                e.rotation,
                "Startpunkt rotiert jede Stunde, damit nicht immer dieselben SuS am Ende stehen",
                |s, tx| s.rotation_umschalten(tx),
            )
        } else {
            el()
        });

    let uebernehmen = col()
        .gap(t::S2)
        .child(widgets::fehlerzeile(&s.ui.einstellungen_fehler))
        .child(knopf("uebernehmen", "Übernehmen", Some(&icons::HAKEN), Art::Primaer, None).self_start().on_press(|s: &mut App, tx: &mut Tx| s.einstellungen_uebernehmen(tx)));

    let sicherheit = widgets::kasten()
        .key("sicherheit")
        .child(widgets::abschnitt("Sicherheit und Sicherung"))
        .child(widgets::hinweis(
            &icons::SCHILD,
            "Die Daten liegen nur auf diesem Rechner, verschlüsselt mit XChaCha20-Poly1305; der Schlüssel wird mit Argon2id aus dem Passwort abgeleitet. Bei jeder Änderung wird sofort gespeichert, zusätzlich entstehen automatische Backups (die letzten 10 und eines pro Tag).",
            t::tinte(),
        ))
        .child(text(format!("Speicherort: {}", s.sys.pfade.ordner.display())).font(t::KLEIN).color(t::tinte_weich()).wrap().selectable(true))
        .child(
            row().gap(t::S3)
                .flex_wrap()
                .items_end()
                .child(widgets::feld("pw-aendern", Some("Neues Passwort"), &s.f.passwort, |s| &mut s.f.passwort, "mind. 8 Zeichen").w(220.0))
                .child(widgets::feld("pw-aendern2", Some("Wiederholen"), &s.f.passwort2, |s| &mut s.f.passwort2, "wiederholen").w(220.0))
                .child(knopf("pw-speichern", "Passwort ändern", Some(&icons::SCHLOSS), Art::Normal, None).on_press(|s: &mut App, tx: &mut Tx| s.passwort_setzen(tx))),
        )
        .child(
            row().gap(t::S2)
                .flex_wrap()
                .child(knopf("export", "Sicherung exportieren", Some(&icons::HERUNTER), Art::Normal, None).on_press(exportieren))
                .child(knopf("import", "Sicherung einspielen", Some(&icons::HOCH), Art::Normal, None).on_press(importieren))
                .child(knopf("jetzt-sperren", "Jetzt sperren", Some(&icons::SCHLOSS), Art::Leise, Some("Strg+L")).on_press(|s: &mut App, tx: &mut Tx| s.sperren(tx))),
        );

    col().gap(t::S5)
        .child(kopf)
        .child(schuljahr)
        .child(umrechnung)
        .child(regeln)
        .child(uebernehmen)
        .child(super::updates::abschnitt(s))
        .child(sicherheit)
}
