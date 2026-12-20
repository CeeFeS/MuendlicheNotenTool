//! Bewertungsblatt: alle Stunden mit Wert, Notiz und Korrekturverlauf, dazu Rechenweg und
//! Umrechnungstabelle. Zum Zeigen, Drucken oder als PDF, wenn ein Kind nachfragt.

use rune::{El, FileDialogOptions, Tx, col, el, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, Kennzahl, Kopf, knopf};
use crate::app::{App, Screen};
use crate::grading::{self, auswerten};
use crate::model::{self, Id, Wert};

pub fn drucken(s: &mut App, id: Id, tx: &mut Tx) {
    let Some(kurs) = s.ui.kurs else { return };
    let Some(d) = s.daten() else { return };
    let pdf = crate::report::schuelerblatt(d, kurs, id, s.ui.hj);
    match rune::PrintJob::pdf(pdf).print() {
        Ok(o) if o.is_unsupported() => s.fehler("Drucken ist hier nicht verfügbar. Bitte \"Als PDF speichern\" nutzen.", tx),
        Ok(_) => {}
        Err(e) => s.fehler(format!("Drucken fehlgeschlagen: {e}"), tx),
    }
}

fn pdf_speichern(s: &mut App, id: Id, tx: &mut Tx) {
    let Some(kurs) = s.ui.kurs else { return };
    let Some(d) = s.daten() else { return };
    let pdf = crate::report::schuelerblatt(d, kurs, id, s.ui.hj);
    let name = format!("Bewertungsblatt {} {}.pdf", d.schueler_name(id), d.kurs_name(kurs)).replace(['/', '\\', ':'], "-");
    let mut optionen = FileDialogOptions::new().filter("PDF-Dokument", &["pdf"]);
    optionen.title = "Bewertungsblatt als PDF speichern".into();
    optionen.file_name = Some(name);
    tx.save_file(optionen, move |s: &mut App, ergebnis, tx: &mut Tx| match ergebnis {
        Ok(Some(pfad)) => match crate::store::atomar_schreiben(&pfad, &pdf) {
            Ok(()) => s.melden("PDF gespeichert", tx),
            Err(e) => s.fehler(format!("PDF konnte nicht gespeichert werden: {e}"), tx),
        },
        Ok(None) => {}
        Err(e) => s.fehler(format!("Dialog nicht verfügbar: {e:?}"), tx),
    });
}

pub fn ansicht(s: &App, id: Id) -> El {
    let Some(d) = s.daten() else { return el() };
    let Some(kurs_id) = s.ui.kurs else { return el() };
    let Some(kind) = d.schueler(id) else { return widgets::leer("Nicht gefunden", "Dieses Kind gibt es nicht mehr.") };
    let e = &d.einstellungen;
    let zeitraum = e.zeitraum(s.ui.hj);
    let index = d.index(kurs_id);
    let a = auswerten(&index, id, Some(zeitraum));
    let vorschlag = a.vorschlag(&e.grenzen, e.min_bewertungen);
    let endnote = d.endnote(kurs_id, id, s.ui.hj as u8);

    let kopf = row()
        .w_full()
        .items_end()
        .justify_between()
        .child(widgets::kopf(Kopf {
            zurueck: Some(("Zurück zur Übersicht", |s, tx| {
                s.ui.screen = Screen::Uebersicht;
                tx.instant();
            })),
            oberzeile: format!("{} · {} · Bewertungsblatt", d.kurs_name(kurs_id), e.halbjahre[s.ui.hj].name),
            titel: kind.vorname.clone(),
            hand: kind.nachname.clone(),
        }).grow(1.0).shrink().min_w(0.0))
        .child(super::overview::halbjahr_schalter(s));

    let zahlen = widgets::kennzahlen(
        "schueler-zahlen",
        vec![
            Kennzahl::neu("Bewertungen", a.n.to_string(), format!("in {} Stunden", a.stunden)),
            Kennzahl::neu("Punkteschnitt", a.schnitt().map_or("–".into(), |x| format!("{x:+.2}").replace('.', ",")), "Skala −2 bis +2"),
            Kennzahl::neu("Abwesend", a.abwesend.to_string(), format!("{} × ohne Wertung", a.ohne)),
            Kennzahl::neu(
                "Endnote",
                endnote.map_or("–".into(), |n| n.note.clone()),
                endnote.map_or("noch nicht festgelegt".into(), |n| if n.vermerk.is_empty() { "festgelegt".into() } else { n.vermerk.clone() }),
            ),
            Kennzahl::neu("Notenvorschlag", vorschlag.map_or("–".into(), |n| n.to_string()), "").betont(None),
        ],
    );

    let aktionen = row()
        .gap(t::S2)
        .flex_wrap()
        .child(knopf("drucken", "Drucken", Some(&icons::DRUCKER), Art::Normal, Some("Strg+P")).on_press(move |s: &mut App, tx: &mut Tx| drucken(s, id, tx)))
        .child(knopf("pdf", "Als PDF speichern", Some(&icons::DOKUMENT), Art::Normal, None).on_press(move |s: &mut App, tx: &mut Tx| pdf_speichern(s, id, tx)))
        .child(knopf("endnote", "Endnote festlegen", Some(&icons::STERN), Art::Normal, None).on_press(move |s: &mut App, tx: &mut Tx| s.endnote_oeffnen(id, tx)));

    let mut rechnung = widgets::kasten().key("rechenweg").child(widgets::abschnitt("So wird gerechnet"));
    for z in grading::rechenweg(&a, &e.grenzen, e.min_bewertungen) {
        rechnung = rechnung.child(widgets::hinweis(&icons::HAKEN, &z, t::tinte_weich()));
    }
    rechnung = rechnung.child(
        text("Abwesenheit und Stunden ohne Wertung zählen nicht als 0. Alle Einträge zählen gleich viel.")
            .font(t::KLEIN)
            .color(t::tinte_weich())
            .wrap(),
    );

    let mut tabelle = widgets::kasten().key("tabelle").child(widgets::abschnitt("Umrechnung"));
    for (note, bereich) in grading::tabelle(&e.grenzen) {
        let trifft = vorschlag.is_some_and(|v| v.ziffer.to_string() == note);
        tabelle = tabelle.child(
            row().h(26.0)
                .px(8.0)
                .gap(t::S3)
                .items_center()
                .fill(if trifft { t::gelb_weich() } else { t::papier() })
                .border(if trifft { 1.2 } else { 0.0 }, t::tinte())
                .child(text(format!("Note {note}")).font(t::TEXT_FETT).color(t::tinte()).w(60.0))
                .child(text(bereich).font(t::TEXT).color(t::tinte())),
        );
    }
    tabelle = tabelle.child(text("Tendenz: oberes Drittel +, unteres Drittel −.").font(t::KLEIN).color(t::tinte_weich()));

    col().gap(t::S5)
        .child(kopf)
        .child(zahlen)
        .child(aktionen)
        .child(row().w_full().gap(t::S5).items_start().child(rechnung.grow(1.0).shrink().min_w(0.0)).child(tabelle.w(330.0)))
        .child(protokoll(s, id, kurs_id, zeitraum))
}

fn protokoll(s: &App, id: Id, kurs_id: Id, zeitraum: (chrono::NaiveDate, chrono::NaiveDate)) -> El {
    let Some(d) = s.daten() else { return el() };
    let index = d.index(kurs_id);
    let mut liste = col().key("protokoll").gap(0.0);
    let stunden = index.stunden_im(zeitraum.0, zeitraum.1);
    for st in stunden.iter().rev() {
        let verlauf = d.verlauf(st.id, id);
        let stunde = st.id;
        let aktuell = verlauf.last().map(|e| e.wert);
        let offen = st.abgeschlossen.is_none();
        let mut mitte = col().grow(1.0).shrink().min_w(0.0).gap(t::S1);
        let haupt = match verlauf.last() {
            Some(e) if !e.notiz.is_empty() => e.notiz.clone(),
            Some(_) => String::new(),
            None => "ohne Wertung (zählt nicht)".into(),
        };
        if !haupt.is_empty() {
            mitte = mitte.child(text(haupt).font(t::TEXT).color(if verlauf.is_empty() { t::tinte_leise() } else { t::tinte() }).wrap());
        }
        if verlauf.len() > 1 {
            for (alt, neu) in verlauf.iter().zip(verlauf.iter().skip(1)) {
                mitte = mitte.child(
                    row().gap(t::S2)
                        .items_center()
                        .child(rune::icon(&icons::STIFT, 12.0).color(t::tinte_weich()))
                        .child(
                            text(format!(
                                "Korrigiert am {}: {} → {}{}",
                                neu.erfasst.format("%d.%m.%Y %H:%M"),
                                alt.wert.kurz(),
                                neu.wert.kurz(),
                                if neu.grund.is_empty() { String::new() } else { format!(" · Grund: {}", neu.grund) }
                            ))
                            .font(t::KLEIN)
                            .color(t::tinte_weich())
                            .wrap()
                            .shrink(),
                        ),
                );
            }
        }
        let wert_el = match aktuell {
            Some(w) => widgets::wert_pille(w),
            None => el().w(34.0),
        };
        let knopf_label = if aktuell.is_some_and(|w| w != Wert::Entfernt) { "Korrigieren" } else { "Nachtragen" };
        let mut r = row()
            .key(format!("stunde-{stunde}"))
            .w_full()
            .min_h(44.0)
            .py(6.0)
            .gap(t::S3)
            .items_center()
            .border_sides([0.0, 0.0, 1.0, 0.0], t::linie())
            .child(widgets::datum_badge(&model::datum_kurz(st.datum)))
            .child(text(format!("{} {}", model::wochentag(st.datum), st.beginn.format("%H:%M"))).font(t::KLEIN).color(t::tinte_weich()).w(64.0))
            .child(row().w(80.0).child(wert_el))
            .child(mitte);
        if offen {
            r = r.child(text("Stunde läuft").font(t::KLEIN).color(t::tinte_leise()));
        } else {
            r = r.child(
                knopf(&format!("korr-{stunde}"), knopf_label, Some(&icons::STIFT), Art::Leise, None)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.korrektur_oeffnen(stunde, id, tx)),
            );
        }
        liste = liste.child(r);
    }
    if stunden.is_empty() {
        liste = liste.child(text("Keine Stunden in diesem Halbjahr.").font(t::TEXT).color(t::tinte_weich()));
    }
    col().gap(t::S3)
        .child(widgets::abschnitt("Alle Stunden"))
        .child(text("Jede Änderung nach Stundenende bleibt mit Datum und Grund sichtbar.").font(t::KLEIN).color(t::tinte_weich()))
        .child(liste)
}
