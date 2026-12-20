//! Overlays: Schnellsuche, Tastenkürzel, Stundenabschluss, Korrektur, Endnote, Bestätigungen.

use rune::{Cursor, El, Key, KeyEvent, Tx, col, el, icon, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, knopf, taste};
use crate::app::{App, Overlay, Screen, leeren};
use crate::model::{self, Id, STUFEN, Wert};

#[derive(Clone, Debug, PartialEq)]
pub enum Treffer {
    Kurs(Id),
    Kind { schueler: Id, kurs: Id },
}

pub fn suche_oeffnen(s: &mut App, tx: &mut Tx) {
    leeren(&mut s.f.suche);
    s.ui.suche_auswahl = 0;
    s.ui.overlay = Overlay::Suche;
    tx.focus_when_shown("suche", false);
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .replace('ä', "a")
        .replace('ö', "o")
        .replace('ü', "u")
        .replace('ß', "ss")
}

/// Treffer der Schnellsuche: Kinder (in ihren Kursen) und Kurse.
pub fn suchtreffer(s: &App) -> Vec<(Treffer, String, String)> {
    let Some(d) = s.daten() else { return Vec::new() };
    let q = normal(s.f.suche.text.trim());
    let mut out = Vec::new();
    for k in d.kurse_sortiert() {
        let name = d.kurs_name(k.id);
        if q.is_empty() || normal(&name).contains(&q) {
            out.push((Treffer::Kurs(k.id), name, "Kurs öffnen".to_string()));
        }
    }
    if !q.is_empty() {
        for kurs in d.kurse_sortiert() {
            let Some(klasse) = d.klasse(kurs.klasse_id) else { continue };
            for kind in klasse.aktive() {
                if normal(&kind.name()).contains(&q) || normal(&format!("{} {}", kind.nachname, kind.vorname)).contains(&q) {
                    out.push((Treffer::Kind { schueler: kind.id, kurs: kurs.id }, kind.name(), d.kurs_name(kurs.id)));
                }
            }
        }
        out.sort_by_key(|(t, _, _)| matches!(t, Treffer::Kurs(_)));
    }
    out.truncate(30);
    out
}

fn treffer_oeffnen(s: &mut App, t: Treffer, tx: &mut Tx) {
    s.ui.overlay = Overlay::Keins;
    match t {
        Treffer::Kurs(k) => s.kurs_waehlen(k, Screen::Bewerten, tx),
        Treffer::Kind { schueler, kurs } => {
            s.kurs_waehlen(kurs, Screen::Schueler(schueler), tx);
        }
    }
}

pub fn tasten(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match s.ui.overlay.clone() {
        Overlay::Suche => match ev.key {
            Key::Escape => {
                s.ui.overlay = Overlay::Keins;
                true
            }
            Key::Down => {
                let n = suchtreffer(s).len().max(1);
                s.ui.suche_auswahl = (s.ui.suche_auswahl + 1) % n;
                true
            }
            Key::Up => {
                let n = suchtreffer(s).len().max(1);
                s.ui.suche_auswahl = (s.ui.suche_auswahl + n - 1) % n;
                true
            }
            Key::Enter => {
                if let Some((t, _, _)) = suchtreffer(s).get(s.ui.suche_auswahl).cloned() {
                    treffer_oeffnen(s, t, tx);
                }
                true
            }
            _ => {
                s.ui.suche_auswahl = 0;
                false
            }
        },
        Overlay::Hilfe => {
            if matches!(ev.key, Key::Escape | Key::Enter) || matches!(&ev.key, Key::Text(t) if t == "?") {
                s.ui.overlay = Overlay::Keins;
            }
            true
        }
        Overlay::Abschluss => match ev.key {
            Key::Enter => {
                s.abschliessen(tx);
                true
            }
            Key::Escape => {
                s.ui.overlay = Overlay::Keins;
                true
            }
            _ => true,
        },
        Overlay::Korrektur { stunde, schueler, .. } => {
            if ev.key == Key::Escape {
                s.ui.overlay = Overlay::Keins;
                return true;
            }
            if tx.text_focused() {
                return false;
            }
            let wert = match &ev.key {
                Key::Text(t) if matches!(t.as_str(), "1" | "2" | "3" | "4" | "5") => Some(Wert::Punkte(t.parse::<i8>().unwrap_or(3) - 3)),
                Key::Text(t) if t.eq_ignore_ascii_case("a") => Some(Wert::Abwesend),
                Key::Delete | Key::Backspace => Some(Wert::Entfernt),
                _ => None,
            };
            if let Some(w) = wert {
                s.ui.overlay = Overlay::Korrektur { stunde, schueler, wert: Some(w) };
                tx.focus_when_shown("grund", false);
                return true;
            }
            false
        }
        Overlay::NeuesPasswort => false,
        _ => {
            if ev.key == Key::Escape {
                s.ui.overlay = Overlay::Keins;
                return true;
            }
            false
        }
    }
}

fn dialog(schluessel: &str, breite: f32, inhalt: El) -> El {
    el().key("dialog-ebene")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(t::S6)
        .fill(t::tinte().alpha(0.28))
        .child(
            col().key(schluessel.to_string())
                .w(breite)
                .max_w_full()
                .max_h_full()
                .min_h(0.0)
                .padding(t::S5)
                .gap(t::S3)
                .fill(t::papier())
                .border(t::RAHMEN, t::tinte())
                .border_layout()
                .shadow(10.0, 30.0, t::tinte().alpha(0.18))
                .modal(true, |s: &mut App| {
                    if s.ui.overlay != Overlay::NeuesPasswort {
                        s.ui.overlay = Overlay::Keins;
                    }
                })
                .child(inhalt),
        )
}

fn titel(hand: &str, rest: &str) -> El {
    row().items_end()
        .gap(t::S2)
        .child(text(rest.to_string()).font(t::ABSCHNITT.lh(26.0)).color(t::tinte()))
        .child(text(hand.to_string()).font(t::HAND_KLEIN.lh(26.0)).color(t::tinte()))
}

pub fn overlay(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    match &s.ui.overlay {
        Overlay::Keins => el(),
        Overlay::Suche => {
            let treffer = suchtreffer(s);
            let mut liste = col().gap(t::S1);
            for (i, (tr, name, unter)) in treffer.iter().enumerate() {
                let tr = tr.clone();
                let symbol = if matches!(tr, Treffer::Kurs(_)) { &icons::BEWERTEN } else { &icons::PERSON };
                liste = liste.child(
                    row().key(format!("treffer-{i}"))
                        .h(38.0)
                        .px(10.0)
                        .gap(t::S3)
                        .items_center()
                        .radius(t::R)
                        .cursor(Cursor::Pointer)
                        .fill(if i == s.ui.suche_auswahl { t::auswahl() } else { t::papier() })
                        .border(if i == s.ui.suche_auswahl { 1.2 } else { 0.0 }, t::tinte())
                        .hover(t::hover())
                        .on_press(move |s: &mut App, tx: &mut Tx| treffer_oeffnen(s, tr.clone(), tx))
                        .child(icon(symbol, 15.0).color(t::tinte()))
                        .child(text(name.clone()).font(t::TEXT_FETT).color(t::tinte()).grow(1.0).truncate())
                        .child(text(unter.clone()).font(t::KLEIN).color(t::tinte_weich())),
                );
            }
            if treffer.is_empty() {
                liste = liste.child(text("Nichts gefunden").font(t::TEXT).color(t::tinte_weich()).py(10.0));
            }
            dialog(
                "suche-dialog",
                520.0,
                col().gap(t::S3)
                    .child(titel("finden", "Schnell"))
                    .child(widgets::feld("suche", None, &s.f.suche, |s| &mut s.f.suche, "Name eines Kindes oder Kurs …"))
                    .child(liste.scroll(rune::ScrollSpec { stick_bottom: false }).max_h(360.0))
                    .child(
                        row().gap(t::S2)
                            .items_center()
                            .child(taste("↑"))
                            .child(taste("↓"))
                            .child(text("auswählen").font(t::KLEIN).color(t::tinte_weich()))
                            .child(taste("Enter").ml(8.0))
                            .child(text("öffnen").font(t::KLEIN).color(t::tinte_weich()))
                            .child(taste("Esc").ml(8.0))
                            .child(text("schließen").font(t::KLEIN).color(t::tinte_weich())),
                    ),
            )
        }
        Overlay::Hilfe => {
            let gruppen: [(&str, &[(&str, &str)]); 3] = [
                (
                    "Bewerten",
                    &[
                        ("1 bis 5", "Schlecht (−2) bis Gut (+2), springt zum nächsten Kind"),
                        ("A", "Abwesend (zählt nicht in den Schnitt)"),
                        ("Leertaste", "Überspringen: keine Wertung in dieser Stunde"),
                        ("↑ ↓", "Kind wählen"),
                        ("N", "Notiz zum Kind"),
                        ("Entf", "Eingabe des Kindes löschen"),
                        ("Strg+Z", "Letzte Eingabe rückgängig"),
                        ("Enter / Esc", "Stunde abschließen (mit Zusammenfassung)"),
                    ],
                ),
                (
                    "Überall",
                    &[
                        ("Strg+K", "Schnellsuche nach Kind oder Kurs"),
                        ("Strg+1 … 9", "Kurs wechseln"),
                        ("Strg+B", "Bewerten"),
                        ("Strg+U", "Übersicht"),
                        ("Strg+,", "Einstellungen"),
                        ("Strg+L", "Sofort sperren"),
                        ("?", "Diese Übersicht"),
                    ],
                ),
                (
                    "Bewertungsblatt",
                    &[("Strg+P", "Drucken"), ("Esc", "Zurück zur Übersicht"), ("1–5, A, Entf", "Im Korrekturdialog: neuer Wert")],
                ),
            ];
            let mut kopf = col().gap(t::S2).child(titel("kürzel", "Tasten"));
            if cfg!(target_os = "macos") {
                kopf = kopf.child(text("Auf dem Mac steht ⌘ für Strg.").font(t::KLEIN).color(t::tinte_weich()));
            }
            let mut c = col().gap(t::S4).pr(t::S2);
            for (name, eintraege) in gruppen {
                let mut g = col().gap(t::S2).child(text(name).font(t::KLEIN_FETT).color(t::tinte_weich()));
                for (k, was) in eintraege {
                    g = g.child(
                        row().gap(t::S3)
                            .items_center()
                            .child(row().w(130.0).child(taste(k)))
                            .child(text(was.to_string()).font(t::TEXT).color(t::tinte()).wrap().shrink()),
                    );
                }
                c = c.child(g);
            }
            let zu = knopf("hilfe-zu", "Schließen", None, Art::Normal, Some("Esc")).self_end().on_press(|s: &mut App, _: &mut Tx| {
                s.ui.overlay = Overlay::Keins;
            });
            dialog(
                "hilfe-dialog",
                560.0,
                col().gap(t::S4)
                    .shrink()
                    .min_h(0.0)
                    .child(kopf)
                    .child(c.scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(t::S4).shrink().min_h(0.0))
                    .child(zu),
            )
        }
        Overlay::Abschluss => {
            let (bewertet, abwesend, offen) = s.durchgang();
            let mut c = col()
                .gap(t::S3)
                .child(titel("abschließen", "Stunde"))
                .child(
                    widgets::kennzahlen(
                        "abschluss-zahlen",
                        vec![
                            widgets::Kennzahl::neu("Bewertet", bewertet.to_string(), ""),
                            widgets::Kennzahl::neu("Abwesend", abwesend.to_string(), ""),
                            widgets::Kennzahl::neu("Ohne Wertung", offen.to_string(), "").betont(None),
                        ],
                    )
                    .h(78.0),
                );
            if offen > 0 {
                let namen: Vec<String> = s
                    .kinder()
                    .iter()
                    .filter(|k| s.offene_stunde().is_some_and(|st| d.aktuell(st.id, k.id).is_none()))
                    .map(|k| k.name())
                    .collect();
                c = c.child(widgets::hinweis(
                    &icons::WARNUNG,
                    &format!("Ohne Wertung in dieser Stunde (zählt nicht): {}", namen.join(", ")),
                    t::tinte_weich(),
                ));
            }
            c = c.child(text("Danach sind Änderungen nur noch als protokollierte Korrektur möglich.").font(t::KLEIN).color(t::tinte_weich()).wrap());
            c = c.child(
                row().gap(t::S2)
                    .justify_end()
                    .child(knopf("abschluss-weiter", "Weiter bewerten", None, Art::Normal, Some("Esc")).on_press(|s: &mut App, _: &mut Tx| {
                        s.ui.overlay = Overlay::Keins;
                    }))
                    .child(
                        knopf("abschluss-ok", "Abschließen", Some(&icons::HAKEN), Art::Primaer, Some("Enter"))
                            .autofocus()
                            .on_press(|s: &mut App, tx: &mut Tx| s.abschliessen(tx)),
                    ),
            );
            dialog("abschluss-dialog", 520.0, c)
        }
        Overlay::Korrektur { stunde, schueler, wert } => {
            let (stunde, schueler, wert) = (*stunde, *schueler, *wert);
            let alt = d.aktuell(stunde, schueler).map(|e| e.wert);
            let datum = d.stunde(stunde).map(|s| model::datum_text(s.datum)).unwrap_or_default();
            let mut wahl = row()
                .key("korr-wahl")
                .role("radiogroup")
                .label("Neuer Wert: Tasten 1 bis 5, A oder Entf")
                .focusable(true)
                .autofocus()
                .gap(t::S2)
                .flex_wrap();
            let mut optionen: Vec<(Wert, String, String)> =
                STUFEN.iter().enumerate().map(|(i, (p, n))| (Wert::Punkte(*p), format!("{} {}", n, model::punkte_text(*p)), (i + 1).to_string())).collect();
            optionen.push((Wert::Abwesend, "Abwesend".into(), "A".into()));
            if alt.is_some() {
                optionen.push((Wert::Entfernt, "Zurücknehmen".into(), "Entf".into()));
            }
            for (w, label, k) in optionen {
                let gewaehlt = wert == Some(w);
                let fill = match w {
                    Wert::Punkte(p) => t::stufe(p),
                    Wert::Abwesend => t::grau(),
                    Wert::Entfernt => t::papier(),
                };
                wahl = wahl.child(
                    row().key(format!("korr-{}", w.kurz()))
                        .role("radio")
                        .checked(gewaehlt)
                        .label(label.clone())
                        .h(t::H)
                        .px(10.0)
                        .gap(t::S2)
                        .items_center()
                        .radius(t::R)
                        .cursor(Cursor::Pointer)
                        .fill(fill)
                        .border(if gewaehlt { 2.0 } else { 1.0 }, if gewaehlt { t::tinte() } else { t::tinte().alpha(0.2) })
                        .on_press(move |s: &mut App, tx: &mut Tx| {
                            s.ui.overlay = Overlay::Korrektur { stunde, schueler, wert: Some(w) };
                            tx.focus_when_shown("grund", false);
                        })
                        .child(taste(&k))
                        .child(text(label).font(t::KLEIN_FETT).color(t::tinte())),
                );
            }
            let art = if alt.is_some() { "korrigieren" } else { "nachtragen" };
            let bisher = alt.map_or("keine Wertung".into(), |w| w.lang());
            dialog(
                "korrektur-dialog",
                600.0,
                col().gap(t::S3)
                    .child(titel(art, "Bewertung"))
                    .child(text(format!("{} · Stunde vom {datum} · bisher: {bisher}", d.schueler_name(schueler))).font(t::TEXT).color(t::tinte()).wrap())
                    .child(text("Neuer Wert").font(t::KLEIN_FETT).color(t::tinte_weich()))
                    .child(wahl)
                    .child(
                        widgets::feld("grund", Some("Grund (Pflicht, bleibt im Protokoll sichtbar)"), &s.f.grund, |s| &mut s.f.grund, "z. B. Kind verwechselt, nachträglich gemeldet …")
                            .on_key_preview(|s: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                                if ev.key == Key::Enter {
                                    s.korrektur_speichern(tx);
                                    return true;
                                }
                                false
                            }),
                    )
                    .child(widgets::hinweis(&icons::SCHILD, "Der bisherige Wert wird nicht gelöscht. Im Bewertungsblatt bleibt sichtbar, was wann warum geändert wurde.", t::tinte_weich()))
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("korr-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("korr-ok", "Protokollieren", Some(&icons::HAKEN), Art::Primaer, Some("Enter")).on_press(|s: &mut App, tx: &mut Tx| s.korrektur_speichern(tx))),
                    ),
            )
        }
        Overlay::Endnote { schueler } => {
            let vorschlag = s.ui.kurs.and_then(|k| {
                let ix = d.index(k);
                let a = crate::grading::auswerten(&ix, *schueler, Some(d.einstellungen.zeitraum(s.ui.hj)));
                a.vorschlag(&d.einstellungen.grenzen, d.einstellungen.min_bewertungen)
            });
            dialog(
                "endnote-dialog",
                480.0,
                col().gap(t::S3)
                    .child(titel("festlegen", "Endnote"))
                    .child(
                        text(format!(
                            "{} · {} · Vorschlag des Tools: {}",
                            d.schueler_name(*schueler),
                            d.einstellungen.halbjahre[s.ui.hj.min(1)].name,
                            vorschlag.map_or("noch keiner".into(), |n| n.to_string())
                        ))
                        .font(t::TEXT)
                        .color(t::tinte())
                        .wrap(),
                    )
                    .child(widgets::feld("endnote", Some("Endnote"), &s.f.endnote, |s| &mut s.f.endnote, "z. B. 2"))
                    .child(
                        widgets::feld("vermerk", Some("Vermerk (bei Abweichung vom Vorschlag empfohlen)"), &s.f.vermerk, |s| &mut s.f.vermerk, "Begründung …")
                            .on_key_preview(|s: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                                if ev.key == Key::Enter {
                                    s.endnote_speichern(tx);
                                    return true;
                                }
                                false
                            }),
                    )
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("endnote-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("endnote-ok", "Speichern", Some(&icons::HAKEN), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.endnote_speichern(tx))),
                    ),
            )
        }
        Overlay::KlasseLoeschen { klasse } => {
            let name = d.klasse(*klasse).map_or(String::new(), |k| k.name.clone());
            dialog(
                "loeschen-dialog",
                500.0,
                col().gap(t::S3)
                    .child(titel("löschen", "Endgültig"))
                    .child(
                        widgets::hinweis(
                            &icons::WARNUNG,
                            &format!("Die Klasse {name} wird mit allen Kursen, Stunden und Bewertungen gelöscht. Das lässt sich nicht rückgängig machen. Ältere Sicherungen im Backup-Ordner enthalten die Daten noch, bis sie automatisch rotiert werden."),
                            t::rot(),
                        ),
                    )
                    .child(widgets::feld("bestaetigung", Some(&format!("Zur Bestätigung \"{name}\" eingeben")), &s.f.bestaetigung, |s| &mut s.f.bestaetigung, &name))
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("loeschen-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("loeschen-ok", "Endgültig löschen", Some(&icons::PAPIERKORB), Art::Gefahr, None).on_press(|s: &mut App, tx: &mut Tx| s.klasse_loeschen(tx))),
                    ),
            )
        }
        Overlay::SchuelerLoeschen { schueler } => {
            let name = d.schueler_name(*schueler);
            let n = d.eintraege.iter().filter(|e| e.schueler_id == *schueler).count();
            dialog(
                "schueler-loeschen-dialog",
                500.0,
                col().gap(t::S3)
                    .child(titel("löschen", "Endgültig"))
                    .child(widgets::hinweis(
                        &icons::WARNUNG,
                        &format!("{name} wird mit allen {n} Einträgen, Notizen und Endnoten aus allen Kursen gelöscht. Das lässt sich nicht rückgängig machen. Ältere automatische Sicherungen enthalten die Daten noch, bis sie rotiert werden (höchstens 60 Tage)."),
                        t::rot(),
                    ))
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("sl-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).autofocus().on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("sl-ok", "Endgültig löschen", Some(&icons::PAPIERKORB), Art::Gefahr, None).on_press(|s: &mut App, tx: &mut Tx| s.schueler_loeschen(tx))),
                    ),
            )
        }
        Overlay::KursLoeschen { kurs } => {
            let kurs = *kurs;
            let name = d.kurs_name(kurs);
            let n = d.stunden.iter().filter(|s| s.kurs_id == kurs).count();
            dialog(
                "kurs-loeschen-dialog",
                480.0,
                col().gap(t::S3)
                    .child(titel("löschen", "Kurs"))
                    .child(widgets::hinweis(&icons::WARNUNG, &format!("{name} mit {n} Stunden und allen Bewertungen löschen? Die Klasse und ihre Kinder bleiben erhalten."), t::rot()))
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("kl-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).autofocus().on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("kl-ok", "Kurs löschen", Some(&icons::PAPIERKORB), Art::Gefahr, None).on_press(move |s: &mut App, tx: &mut Tx| s.kurs_loeschen(kurs, tx))),
                    ),
            )
        }
        Overlay::Import { bytes } => {
            let groesse = bytes.len() / 1024;
            dialog(
                "import-dialog",
                500.0,
                col().gap(t::S3)
                    .child(titel("einspielen", "Sicherung"))
                    .child(widgets::hinweis(
                        &icons::WARNUNG,
                        &format!("Die aktuellen Daten werden durch die Sicherung ({groesse} KB) ersetzt. Vorher wird automatisch eine Kopie im Backup-Ordner abgelegt. Danach mit dem Passwort der Sicherung entsperren."),
                        t::tinte(),
                    ))
                    .child(
                        row().gap(t::S2)
                            .justify_end()
                            .child(knopf("imp-abbrechen", "Abbrechen", None, Art::Normal, Some("Esc")).autofocus().on_press(|s: &mut App, _: &mut Tx| {
                                s.ui.overlay = Overlay::Keins;
                            }))
                            .child(knopf("imp-ok", "Einspielen", Some(&icons::HOCH), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.import_ausfuehren(tx))),
                    ),
            )
        }
        Overlay::NeuesPasswort => dialog(
            "neues-passwort-dialog",
            480.0,
            col().gap(t::S3)
                .child(titel("vergeben", "Neues Passwort"))
                .child(text("Du hast mit dem Wiederherstellungsschlüssel entsperrt. Bitte jetzt ein neues Passwort festlegen.").font(t::TEXT).color(t::tinte()).wrap())
                .child(widgets::feld("pw-neu", Some("Neues Passwort (mind. 8 Zeichen)"), &s.f.passwort, |s| &mut s.f.passwort, "Passwort"))
                .child(
                    widgets::feld("pw-neu2", Some("Wiederholen"), &s.f.passwort2, |s| &mut s.f.passwort2, "Passwort wiederholen")
                        .on_key_preview(|s: &mut App, ev: &KeyEvent, tx: &mut Tx| {
                            if ev.key == Key::Enter {
                                s.passwort_setzen(tx);
                                return true;
                            }
                            false
                        }),
                )
                .child(widgets::fehlerzeile(&s.ui.einstellungen_fehler))
                .child(row().justify_end().child(knopf("pw-ok", "Speichern", Some(&icons::HAKEN), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.passwort_setzen(tx)))),
        ),
    }
}
