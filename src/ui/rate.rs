//! Bewerten: ein schneller Durchgang durch alle Kinder, Taste 1–5 pro Kind, springt weiter.

use rune::{Cursor, El, Key, KeyEvent, Tx, col, el, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, Kennzahl, Kopf, knopf, taste};
use crate::app::{App, Overlay, Screen};
use crate::model::{self, STUFEN, Wert};

pub fn ansicht(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let Some(kurs_id) = s.ui.kurs.filter(|k| d.kurs(*k).is_some()) else {
        return col()
            .gap(t::S4)
            .child(widgets::kopf(Kopf {
                zurueck: None,
                oberzeile: format!("Schuljahr {}", d.einstellungen.schuljahr),
                titel: "Erste".into(),
                hand: "Schritte".into(),
            }))
            .child(widgets::leer(
                "Noch kein Kurs angelegt",
                "Lege eine Klasse an (Namen einfach einfügen) und füge ein Fach hinzu. Danach geht das Bewerten nach jeder Stunde in Sekunden.",
            ))
            .child(
                row().justify_center().child(
                    knopf("los-klassen", "Klasse anlegen", Some(&icons::PLUS), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| {
                        s.ui.screen = Screen::Klassen;
                        s.ui.neue_klasse = true;
                        tx.focus_when_shown("klassenname", false);
                    }),
                ),
            );
    };
    let kurs = d.kurs(kurs_id).expect("geprüft");
    let klasse = d.klasse(kurs.klasse_id).map_or("", |k| k.name.as_str());
    let kinder = s.kinder();
    let stunde = s.offene_stunde();
    let (bewertet, abwesend, offen) = s.durchgang();
    let n = kinder.len();
    let hj = d.einstellungen.halbjahr_von(crate::app::heute());
    let zeit = match stunde {
        Some(st) => format!("{} {} · {}", model::wochentag(st.datum), st.datum.format("%d.%m."), st.beginn.format("%H:%M")),
        None => "startet mit erster Taste".into(),
    };
    let anteil = if n == 0 { 0.0 } else { (bewertet + abwesend) as f32 / n as f32 };

    let kopf = widgets::kopf(Kopf {
        zurueck: None,
        oberzeile: format!("Schuljahr {} · {} · Bewerten", d.einstellungen.schuljahr, d.einstellungen.halbjahre[hj].name),
        titel: klasse.to_string(),
        hand: kurs.fach.clone(),
    });
    let zahlen = widgets::kennzahlen(
        "durchgang-zahlen",
        vec![
            Kennzahl::neu("Bewertet", bewertet.to_string(), format!("von {n} Kindern")),
            Kennzahl::neu("Abwesend", abwesend.to_string(), "nicht im Schnitt"),
            Kennzahl::neu("Noch offen", offen.to_string(), "ohne Wertung"),
            Kennzahl::neu("Stunde", if stunde.is_some() { "läuft" } else { "neu" }, zeit),
            Kennzahl::neu("Durchgang", format!("{:.0} %", anteil * 100.0), "").betont(Some(anteil)),
        ],
    );

    let mut liste = col().key("kinderliste").w_full().gap(t::S1);
    for (i, k) in kinder.iter().enumerate() {
        let wert = stunde.and_then(|st| d.aktuell(st.id, k.id)).map(|e| e.wert);
        let notiz = stunde.and_then(|st| d.aktuell(st.id, k.id)).map(|e| e.notiz.clone()).unwrap_or_default();
        liste = liste.child(zeile(i, &k.name(), k.id, wert, &notiz, i == s.ui.cursor));
    }
    if kinder.is_empty() {
        liste = liste.child(widgets::leer("Keine Kinder in dieser Klasse", "Füge unter Klassen & Kurse Namen hinzu."));
    }

    col().gap(t::S5)
        .child(kopf)
        .child(zahlen)
        .child(row().w_full().gap(t::S5).items_start().child(liste.grow(1.0).shrink().min_w(0.0)).child(seitenpanel(s)))
}

fn zeile(i: usize, name: &str, id: u64, wert: Option<Wert>, notiz: &str, aktuell: bool) -> El {
    let mut knoepfe = row().gap(t::S1).items_center();
    for (p, label) in STUFEN {
        let gewaehlt = wert == Some(Wert::Punkte(p));
        knoepfe = knoepfe.child(
            el().key(format!("w{p}"))
                .role("radio")
                .checked(gewaehlt)
                .label(format!("{label} ({})", model::punkte_text(p)))
                .size(30.0, 26.0)
                .center()
                .radius(t::R)
                .cursor(Cursor::Pointer)
                .fill(if gewaehlt { t::stufe(p) } else { t::papier() })
                .border(if gewaehlt { 1.4 } else { 1.0 }, if gewaehlt { t::tinte() } else { t::zelle_rand() })
                .hover_fill(t::stufe(p))
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    if let Some(pos) = s.kinder().iter().position(|k| k.id == id) {
                        s.ui.cursor = pos;
                    }
                    s.bewerten(Wert::Punkte(p), tx);
                })
                .child(text(model::punkte_text(p)).font(t::KLEIN_FETT).color(t::tinte())),
        );
    }
    let abw = wert == Some(Wert::Abwesend);
    knoepfe = knoepfe.child(
        el().key("abw")
            .role("radio")
            .checked(abw)
            .label("Abwesend")
            .h(26.0)
            .px(8.0)
            .center()
            .radius(t::R)
            .ml(4.0)
            .cursor(Cursor::Pointer)
            .fill(if abw { t::grau() } else { t::papier() })
            .border(if abw { 1.4 } else { 1.0 }, if abw { t::tinte() } else { t::zelle_rand() })
            .hover_fill(t::grau())
            .on_press(move |s: &mut App, tx: &mut Tx| {
                if let Some(pos) = s.kinder().iter().position(|k| k.id == id) {
                    s.ui.cursor = pos;
                }
                s.bewerten(Wert::Abwesend, tx);
            })
            .child(text("abw.").font(t::KLEIN_FETT).color(t::tinte())),
    );
    let mut namensspalte = col().grow(1.0).shrink().min_w(0.0).gap(t::S1).child(
        text(name.to_string()).font(if aktuell { t::TEXT_FETT } else { t::TEXT }).color(t::tinte()).truncate(),
    );
    if !notiz.is_empty() {
        namensspalte = namensspalte.child(text(notiz.to_string()).font(t::KLEIN).color(t::tinte_weich()).truncate());
    }
    let mut r = row()
        .key(format!("kind-{id}"))
        .w_full()
        .min_h(42.0)
        .px(10.0)
        .py(6.0)
        .gap(t::S3)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| {
            if let Some(pos) = s.kinder().iter().position(|k| k.id == id) {
                s.cursor_setzen(pos, tx);
            }
        })
        .child(text(format!("{:>2}", i + 1)).font(t::KLEIN).color(t::tinte_leise()).w(20.0))
        .child(namensspalte)
        .child(knoepfe);
    r = if aktuell {
        r.fill(t::auswahl()).border(t::RAHMEN, t::tinte())
    } else {
        r.border_sides([0.0, 0.0, 1.0, 0.0], t::linie()).hover(t::hover())
    };
    r
}

fn seitenpanel(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let kinder = s.kinder();
    let mut panel = col().key("jetzt-dran").w(280.0).gap(t::S3);
    if let Some(k) = kinder.get(s.ui.cursor) {
        let index = s.ui.kurs.map(|kurs| d.index(kurs));
        let bisher = index.as_ref().map(|ix| crate::grading::auswerten(ix, k.id, None));
        let wert = s.offene_stunde().and_then(|st| d.aktuell(st.id, k.id)).map(|e| e.wert);
        let mut karte = widgets::kasten()
            .child(text("Jetzt dran").font(t::KLEIN_FETT).color(t::tinte_weich()))
            .child(text(k.name()).font(t::NAME_GROSS).color(t::tinte()).wrap());
        if let Some(a) = &bisher {
            let letzte = a.letzte.map_or("noch nie".into(), model::datum_text);
            karte = karte.child(
                text(format!("{} Bewertungen bisher · zuletzt {letzte}", a.n)).font(t::KLEIN).color(t::tinte_weich()).wrap(),
            );
        }
        let mut stufen = col().gap(t::S2).mt(4.0);
        for (i, (p, label)) in STUFEN.iter().enumerate() {
            let p = *p;
            let gewaehlt = wert == Some(Wert::Punkte(p));
            stufen = stufen.child(
                row().key(format!("gross-{p}"))
                    .role("button")
                    .label(format!("{label} {}", model::punkte_text(p)))
                    .h(t::H)
                    .px(10.0)
                    .gap(t::S3)
                    .items_center()
                    .radius(t::R)
                    .cursor(Cursor::Pointer)
                    .fill(t::stufe(p))
                    .border(if gewaehlt { 2.0 } else { 1.0 }, if gewaehlt { t::tinte() } else { t::tinte().alpha(0.18) })
                    .hover_brightness(0.96)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.bewerten(Wert::Punkte(p), tx))
                    .child(taste(&(i + 1).to_string()))
                    .child(text(label.to_string()).font(t::TEXT_FETT).color(t::tinte()).grow(1.0))
                    .child(text(model::punkte_text(p)).font(t::ZAHL_KLEIN).color(t::tinte())),
            );
        }
        karte = karte.child(stufen);
        let abwesend = wert == Some(Wert::Abwesend);
        karte = karte.child(
            col().gap(t::S2)
                .child(
                    zusatz_zeile("abwesend", "A", "Abwesend", abwesend)
                        .fill(if abwesend { t::grau() } else { t::papier() })
                        .on_press(|s: &mut App, tx: &mut Tx| s.bewerten(Wert::Abwesend, tx)),
                )
                .child(
                    zusatz_zeile("weiter", "Leer", "Überspringen", false)
                        .on_press(|s: &mut App, tx: &mut Tx| s.ueberspringen(tx)),
                ),
        );
        if s.ui.notiz_offen {
            karte = karte.child(
                widgets::feld("notiz", Some("Notiz zu diesem Kind (Enter speichert)"), &s.f.notiz, |s| &mut s.f.notiz, "z. B. Referat, gute Frage …")
                    .on_key_preview(|s: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                        if ev.key == Key::Enter {
                            s.notiz_speichern(tx);
                            return true;
                        }
                        false
                    }),
            );
        } else {
            karte = karte.child(
                knopf("notiz-oeffnen", "Notiz", Some(&icons::NOTIZ), Art::Leise, Some("N")).self_start().on_press(|s: &mut App, tx: &mut Tx| {
                    s.ui.notiz_offen = true;
                    tx.focus_when_shown("notiz", false);
                }),
            );
        }
        panel = panel.child(karte);
    }
    let (_, _, offen) = s.durchgang();
    let stunde_laeuft = s.offene_stunde().is_some();
    let mut aktionen = col().gap(t::S2);
    if stunde_laeuft {
        let label = if offen == 0 { "Stunde abschließen" } else { "Stunde abschließen …" };
        aktionen = aktionen.child(
            knopf("abschliessen", label, Some(&icons::HAKEN), Art::Primaer, Some("Enter"))
                .on_press(|s: &mut App, _tx: &mut Tx| s.ui.overlay = Overlay::Abschluss),
        );
    }
    aktionen = aktionen.child(
        knopf("undo", "Rückgängig", Some(&icons::UNDO), Art::Leise, Some("Strg+Z"))
            .self_start()
            .on_press(|s: &mut App, tx: &mut Tx| s.rueckgaengig(tx)),
    );
    panel = panel.child(aktionen);
    panel.child(
        col().gap(t::S2)
            .padding(12.0)
            .fill(t::zelle())
            .radius(t::R)
            .child(text("Tastatur").font(t::KLEIN_FETT).color(t::tinte_weich()))
            .child(tastenzeile(&["1", "–", "5"], "bewerten, springt weiter"))
            .child(tastenzeile(&["A"], "abwesend"))
            .child(tastenzeile(&["Leer"], "überspringen (keine Wertung)"))
            .child(tastenzeile(&["↑", "↓"], "Kind wählen"))
            .child(tastenzeile(&["Entf"], "Eingabe löschen"))
            .child(tastenzeile(&["Enter"], "Stunde abschließen")),
    )
}

/// Zeile im Stil der Bewertungsknöpfe für Abwesend und Überspringen.
fn zusatz_zeile(schluessel: &str, kappe: &str, label: &str, gewaehlt: bool) -> El {
    row().key(schluessel.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(t::H)
        .px(t::S3)
        .gap(t::S3)
        .items_center()
        .radius(t::R)
        .cursor(Cursor::Pointer)
        .fill(t::papier())
        .border(if gewaehlt { 2.0 } else { t::RAHMEN }, t::tinte())
        .hover(t::hover())
        .child(taste(kappe))
        .child(text(label.to_string()).font(t::TEXT_FETT).color(t::tinte()).grow(1.0).shrink().truncate())
}

fn tastenzeile(tasten: &[&str], was: &str) -> El {
    let mut r = row().gap(t::S1).items_center();
    for k in tasten {
        if *k == "–" {
            r = r.child(text("–").font(t::KLEIN).color(t::tinte_weich()));
        } else {
            r = r.child(taste(k));
        }
    }
    r.child(text(was.to_string()).font(t::KLEIN).color(t::tinte_weich()).ml(6.0))
}

pub fn tasten(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.is_command('z') && !tx.text_focused() {
        s.rueckgaengig(tx);
        return true;
    }
    if s.ui.notiz_offen && ev.key == Key::Escape {
        s.ui.notiz_offen = false;
        tx.blur();
        return true;
    }
    if tx.text_focused() || ev.mods.cmd || ev.mods.alt {
        return false;
    }
    match &ev.key {
        Key::Text(t) => match t.as_str() {
            "1" | "2" | "3" | "4" | "5" => {
                let p = t.parse::<i8>().unwrap_or(3) - 3;
                s.bewerten(Wert::Punkte(p), tx);
                true
            }
            "a" | "A" => {
                s.bewerten(Wert::Abwesend, tx);
                true
            }
            " " => {
                s.ueberspringen(tx);
                true
            }
            "n" | "N" => {
                s.ui.notiz_offen = true;
                tx.focus_when_shown("notiz", false);
                true
            }
            "?" => {
                s.ui.overlay = Overlay::Hilfe;
                true
            }
            _ => false,
        },
        Key::Down => {
            s.cursor_bewegen(1, tx);
            true
        }
        Key::Up => {
            s.cursor_bewegen(-1, tx);
            true
        }
        Key::Delete | Key::Backspace => {
            s.eintrag_entfernen(tx);
            true
        }
        Key::Enter | Key::Escape => {
            if s.offene_stunde().is_some() {
                s.ui.overlay = Overlay::Abschluss;
                true
            } else {
                false
            }
        }
        Key::Function(1) => {
            s.ui.overlay = Overlay::Hilfe;
            true
        }
        _ => false,
    }
}
