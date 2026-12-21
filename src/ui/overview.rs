//! Kursübersicht: Raster wie im Jahresplan (Kinder × Stunden), Kennzahlen, Fairness-Hinweise
//! und die letzten Einträge mit Datums-Badges.

use chrono::Datelike;
use rune::{Cursor, El, Tx, col, el, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, Kennzahl, Kopf, knopf};
use crate::app::{App, Screen, heute};
use crate::grading::{self, auswerten};
use crate::model::{self, Wert};

const ZELLE_B: f32 = 24.0;
const ZELLE_H: f32 = 20.0;
const NAME_B: f32 = 170.0;

pub fn halbjahr_schalter(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let mut r = row().key("hj-schalter").gap(0.0).border(t::RAHMEN, t::tinte()).border_layout().radius(t::R).clip_rounded(t::R);
    for (i, h) in d.einstellungen.halbjahre.iter().enumerate() {
        let aktiv = s.ui.hj == i;
        r = r.child(
            el().key(format!("hj-{i}"))
                .role("tab")
                .checked(aktiv)
                .focusable(true)
                .h(t::H_KLEIN)
                .px(12.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(if aktiv { t::tinte() } else { t::papier() })
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    s.ui.hj = i;
                    tx.instant();
                })
                .child(text(h.name.clone()).font(t::KLEIN_FETT).color(if aktiv { t::papier() } else { t::tinte() })),
        );
    }
    r
}

pub fn ansicht(s: &App) -> El {
    let Some(d) = s.daten() else { return el() };
    let Some(kurs_id) = s.ui.kurs.filter(|k| d.kurs(*k).is_some()) else {
        return widgets::leer("Noch kein Kurs", "Lege unter Klassen & Kurse eine Klasse und ein Fach an.");
    };
    let kurs = d.kurs(kurs_id).expect("geprüft");
    let klasse_name = d.klasse(kurs.klasse_id).map_or("", |k| k.name.as_str());
    let e = &d.einstellungen;
    let zeitraum = e.zeitraum(s.ui.hj);
    let index = d.index(kurs_id);
    let stunden = index.stunden_im(zeitraum.0, zeitraum.1);
    let kinder = s.kinder_liste();
    let auswertungen: Vec<_> = kinder.iter().map(|k| auswerten(&index, k.id, Some(zeitraum))).collect();
    let gesamt: usize = auswertungen.iter().map(|a| a.n).sum();
    let fair = grading::fairness(d, kurs_id, Some(zeitraum));
    let heute = heute();
    let lange_her = auswertungen
        .iter()
        .filter(|a| a.letzte.is_none_or(|l| (heute - l).num_days() >= 14))
        .count();
    let (start, ende) = zeitraum;
    let tage = (ende - start).num_days().max(1) as f32;
    let vergangen = ((heute - start).num_days() as f32 / tage).clamp(0.0, 1.0);

    let kopf = row()
        .w_full()
        .items_end()
        .justify_between()
        .child(widgets::kopf(Kopf {
            zurueck: None,
            oberzeile: format!("Schuljahr {} · {} · Übersicht", e.schuljahr, e.halbjahre[s.ui.hj].name),
            titel: klasse_name.to_string(),
            hand: kurs.fach.clone(),
        }).grow(1.0).shrink().min_w(0.0))
        .child(halbjahr_schalter(s));

    let zahlen = widgets::kennzahlen(
        "uebersicht-zahlen",
        vec![
            Kennzahl::neu("Stunden", stunden.len().to_string(), format!("{} bis {}", model::datum_kurz(start), model::datum_kurz(ende))),
            Kennzahl::neu("Bewertungen", gesamt.to_string(), format!("bei {} Kindern", kinder.len())),
            Kennzahl::neu("Ø pro Person", format!("{:.1}", if kinder.is_empty() { 0.0 } else { gesamt as f32 / kinder.len() as f32 }).replace('.', ","), format!("Median {:.0}", fair.median)),
            Kennzahl::neu("Lange nicht dran", lange_her.to_string(), "14 Tage oder länger"),
            Kennzahl::neu("Halbjahr", format!("{:.0} %", vergangen * 100.0), "").betont(Some(vergangen)),
        ],
    );

    let raster = raster(s, &index, &stunden, &auswertungen);
    let legende = row()
        .gap(t::S3)
        .flex_wrap()
        .items_center()
        .child(legende_punkt(t::stufe(-2), "−2"))
        .child(legende_punkt(t::stufe(-1), "−1"))
        .child(legende_punkt(t::stufe(0), "0"))
        .child(legende_punkt(t::stufe(1), "+1"))
        .child(legende_punkt(t::stufe(2), "+2"))
        .child(legende_punkt(t::grau(), "Abwesend"))
        .child(legende_punkt(t::zelle(), "Ohne Wertung"))
        .child(
            row().gap(t::S1)
                .items_center()
                .child(el().size(13.0, 11.0).border(t::RAHMEN, t::tinte()).fill(t::zelle()))
                .child(text("Korrigiert").font(t::KLEIN).color(t::tinte_weich())),
        )
        .child(text("Zeile antippen öffnet das Bewertungsblatt.").font(t::KLEIN).color(t::tinte_leise()));

    col().gap(t::S5)
        .child(kopf)
        .child(zahlen)
        .child(col().gap(t::S3).child(raster).child(legende))
        .child(
            row().w_full()
                .gap(t::S5)
                .items_start()
                .child(fairness_kasten(s, &fair).grow(1.0).shrink().min_w(0.0))
                .child(letzte_eintraege(s, kurs_id, zeitraum).grow(1.0).shrink().min_w(0.0)),
        )
}

fn legende_punkt(farbe: rune::Color, label: &str) -> El {
    row().gap(t::S1)
        .items_center()
        .child(el().size(13.0, 11.0).fill(farbe).border(1.0, t::zelle_rand()))
        .child(text(label.to_string()).font(t::KLEIN).color(t::tinte_weich()))
}

fn raster(s: &App, index: &model::Index<'_>, stunden: &[&model::Stunde], auswertungen: &[grading::Auswertung]) -> El {
    let Some(d) = s.daten() else { return el() };
    let e = &d.einstellungen;
    let kinder = s.kinder_liste();
    let heute = heute();

    let mut kopfzeile = row().h(30.0).items_end().gap(t::S1).child(el().w(NAME_B));
    let mut letzter_monat = 0;
    for st in stunden {
        let monat = st.datum.month();
        let label = if monat != letzter_monat { format!("{}.", st.datum.day()) } else { st.datum.day().to_string() };
        let oben = if monat != letzter_monat { model::datum_kurz(st.datum).split(' ').nth(1).unwrap_or("").to_string() } else { String::new() };
        letzter_monat = monat;
        kopfzeile = kopfzeile.child(
            col().w(ZELLE_B)
                .items_center()
                .child(text(oben).font(t::WINZIG).color(t::tinte_weich()))
                .child(text(label).font(t::WINZIG).color(if st.datum == heute { t::tinte() } else { t::tinte_leise() })),
        );
    }
    kopfzeile = kopfzeile
        .child(el().w(10.0))
        .child(text("n").font(t::KLEIN_FETT).color(t::tinte_weich()).w(30.0))
        .child(text("Ø").font(t::KLEIN_FETT).color(t::tinte_weich()).w(48.0))
        .child(text("Vorschlag").font(t::KLEIN_FETT).color(t::tinte_weich()).w(70.0));

    let mut zeilen = col().gap(t::S1).child(kopfzeile);
    for (i, k) in kinder.iter().enumerate() {
        let id = k.id;
        let a = &auswertungen[i];
        let mut r = row()
            .key(format!("zeile-{id}"))
            .h(ZELLE_H + 2.0)
            .gap(t::S1)
            .items_center()
            .cursor(Cursor::Pointer)
            .role("button")
            .label(format!("Bewertungsblatt {}", k.name()))
            .hover(t::hover())
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.ui.screen = Screen::Schueler(id);
                tx.instant();
            })
            .child(row().w(NAME_B).pr(8.0).child(widgets::label_fuellung(k.name(), t::marker(i)).max_w(NAME_B - 8.0)));
        for st in stunden {
            let wert = index.wert(st.id, id);
            let korrigiert = index.korrigiert.contains(&(st.id, id));
            let fill = match wert {
                Some(Wert::Punkte(p)) => t::stufe(p),
                Some(Wert::Abwesend) => t::grau(),
                _ => t::zelle(),
            };
            let mut zelle = el().size(ZELLE_B, ZELLE_H).fill(fill);
            zelle = if korrigiert {
                zelle.border(t::RAHMEN, t::tinte())
            } else if st.datum == heute {
                zelle.border(1.5, t::fortschritt())
            } else {
                zelle.border(1.0, t::zelle_rand())
            };
            let hilfe = format!(
                "{} · {}: {}",
                model::datum_text(st.datum),
                k.name(),
                wert.map_or("ohne Wertung".into(), |w| w.lang())
            );
            r = r.child(zelle.help(hilfe));
        }
        let schnitt = a.schnitt().map_or("–".into(), |x| format!("{x:+.2}").replace('.', ","));
        let vorschlag = a.vorschlag(&e.grenzen, e.min_bewertungen).map_or("–".into(), |n| n.to_string());
        let wenig = s.daten().is_some_and(|_| a.n < e.min_bewertungen as usize);
        r = r
            .child(el().w(10.0))
            .child(text(a.n.to_string()).font(t::ZAHL_KLEIN).color(if wenig { t::fortschritt() } else { t::tinte() }).w(30.0))
            .child(text(schnitt).font(t::ZAHL_KLEIN).color(t::tinte()).w(48.0))
            .child(text(vorschlag).font(t::ZAHL_KLEIN).color(t::tinte()).w(70.0));
        zeilen = zeilen.child(r);
    }
    if stunden.is_empty() {
        zeilen = zeilen.child(text("In diesem Halbjahr gibt es noch keine Stunden.").font(t::TEXT).color(t::tinte_weich()).py(12.0));
    }
    el().key("raster").w_full().scroll_x().child(zeilen.pb(6.0))
}

fn fairness_kasten(s: &App, f: &grading::Fairness) -> El {
    let Some(d) = s.daten() else { return el() };
    let heute = heute();
    let mut c = widgets::kasten().key("fairness").child(widgets::abschnitt("Fairness-Hinweise"));
    let mut irgendwas = false;
    if !f.zu_wenig.is_empty() {
        irgendwas = true;
        let namen: Vec<String> = f.zu_wenig.iter().map(|id| d.schueler_name(*id)).collect();
        c = c.child(widgets::hinweis(
            &icons::WARNUNG,
            &format!(
                "Weniger als halb so viele Bewertungen wie der Median ({:.0}): {}. Diese Kinder in den nächsten Stunden bewusst einbeziehen.",
                f.median,
                namen.join(", ")
            ),
            t::fortschritt(),
        ));
    }
    let lange: Vec<String> = f
        .zuletzt
        .iter()
        .filter(|(_, l)| l.is_none_or(|l| (heute - l).num_days() >= 14))
        .take(6)
        .map(|(id, l)| match l {
            Some(l) => format!("{} (seit {} Tagen)", d.schueler_name(*id), (heute - *l).num_days()),
            None => format!("{} (noch nie)", d.schueler_name(*id)),
        })
        .collect();
    if !lange.is_empty() {
        irgendwas = true;
        c = c.child(widgets::hinweis(&icons::SONNE, &format!("Am längsten ohne Bewertung: {}", lange.join(", ")), t::tinte_weich()));
    }
    if !irgendwas {
        c = c.child(widgets::hinweis(&icons::HAKEN, "Alle Kinder werden ähnlich oft bewertet.", t::gruen()));
    }
    if f.gesamt > 0 {
        let mut balken = row().gap(t::S2).items_end().h(70.0);
        let max = f.verteilung.iter().copied().max().unwrap_or(1).max(1) as f32;
        for (i, n) in f.verteilung.iter().enumerate() {
            let p = i as i8 - 2;
            balken = balken.child(
                col().items_center()
                    .gap(t::S1)
                    .child(text(n.to_string()).font(t::WINZIG).color(t::tinte_weich()))
                    .child(el().w(34.0).h(4.0 + 44.0 * (*n as f32 / max)).fill(t::stufe(p)).border(1.0, t::tinte().alpha(0.2)))
                    .child(text(model::punkte_text(p)).font(t::KLEIN_FETT).color(t::tinte())),
            );
        }
        c = c.child(text("Verteilung aller Bewertungen im Halbjahr").font(t::KLEIN_FETT).color(t::tinte_weich()).mt(4.0)).child(balken);
    }
    c
}

fn letzte_eintraege(s: &App, kurs_id: u64, zeitraum: (chrono::NaiveDate, chrono::NaiveDate)) -> El {
    let Some(d) = s.daten() else { return el() };
    let stunden: std::collections::HashMap<u64, &model::Stunde> =
        d.stunden.iter().filter(|st| st.kurs_id == kurs_id && st.datum >= zeitraum.0 && st.datum <= zeitraum.1).map(|st| (st.id, st)).collect();
    let ersetzt: std::collections::HashSet<u64> = d.eintraege.iter().filter_map(|e| e.ersetzt).collect();
    let mut liste = col().gap(0.0);
    let mut n = 0;
    for e in d.eintraege.iter().rev() {
        let Some(st) = stunden.get(&e.stunde_id) else { continue };
        if ersetzt.contains(&e.id) {
            continue;
        }
        if e.notiz.is_empty() && e.ersetzt.is_none() && n >= 4 {
            continue;
        }
        let was = if e.ersetzt.is_some() {
            format!("{}: korrigiert auf {} – {}", d.schueler_name(e.schueler_id), e.wert.lang(), e.grund)
        } else if e.notiz.is_empty() {
            format!("{}: {}", d.schueler_name(e.schueler_id), e.wert.lang())
        } else {
            format!("{}: {} – {}", d.schueler_name(e.schueler_id), e.wert.lang(), e.notiz)
        };
        let kind = e.schueler_id;
        liste = liste.child(
            row().key(format!("eintrag-{}", e.id))
                .w_full()
                .min_h(38.0)
                .gap(t::S3)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], t::linie())
                .cursor(Cursor::Pointer)
                .hover(t::hover())
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    s.ui.screen = Screen::Schueler(kind);
                    tx.instant();
                })
                .child(widgets::datum_badge(&model::datum_kurz(st.datum)))
                .child(text(was).font(t::TEXT).color(t::tinte()).truncate().grow(1.0).shrink()),
        );
        n += 1;
        if n >= 10 {
            break;
        }
    }
    if n == 0 {
        liste = liste.child(text("Noch keine Einträge.").font(t::TEXT).color(t::tinte_weich()));
    }
    col().key("letzte").gap(t::S3).child(widgets::abschnitt("Letzte Einträge")).child(liste).child(
        knopf("zum-bewerten", "Weiter bewerten", Some(&icons::BEWERTEN), Art::Normal, Some("Strg+B")).self_start().mt(6.0).on_press(|s: &mut App, tx: &mut Tx| {
            s.ui.screen = Screen::Bewerten;
            s.cursor_auf_start();
            tx.instant();
        }),
    )
}
