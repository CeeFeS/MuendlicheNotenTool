//! Auswertung: Punkteschnitt, Notenvorschlag 1–6 mit Tendenz, Rechenweg und Fairness-Kennzahlen.
//! Reine Funktionen, damit jede Zahl im Programm nachgerechnet und getestet werden kann.

use std::fmt;

use chrono::NaiveDate;

use crate::model::{Daten, Id, Index, Wert};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tendenz {
    Plus,
    Keine,
    Minus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub ziffer: u8,
    pub tendenz: Tendenz,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t = match self.tendenz {
            Tendenz::Plus => "+",
            Tendenz::Keine => "",
            Tendenz::Minus => "−",
        };
        write!(f, "{}{}", self.ziffer, t)
    }
}

/// Der Punktebereich `[unten, oben)` einer Note; Note 1 schließt +2 ein.
pub fn bereich(ziffer: u8, grenzen: &[f32; 5]) -> (f32, f32) {
    match ziffer {
        1 => (grenzen[0], 2.0),
        2..=5 => (grenzen[usize::from(ziffer) - 1], grenzen[usize::from(ziffer) - 2]),
        _ => (-2.0, grenzen[4]),
    }
}

/// Note aus dem Punkteschnitt. Tendenzen ergeben sich aus den Dritteln des Bereichs;
/// bei 1 gibt es kein Plus, bei 6 keine Tendenz.
pub fn note_aus_schnitt(schnitt: f32, grenzen: &[f32; 5]) -> Note {
    let ziffer = grenzen.iter().position(|&g| schnitt >= g).map_or(6, |i| i as u8 + 1);
    if ziffer == 6 {
        return Note { ziffer, tendenz: Tendenz::Keine };
    }
    let (unten, oben) = bereich(ziffer, grenzen);
    let anteil = ((schnitt - unten) / (oben - unten)).clamp(0.0, 1.0);
    let tendenz = if anteil < 1.0 / 3.0 {
        Tendenz::Minus
    } else if anteil >= 2.0 / 3.0 && ziffer != 1 {
        Tendenz::Plus
    } else {
        Tendenz::Keine
    };
    Note { ziffer, tendenz }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Auswertung {
    /// Anzahl gültiger Bewertungen (ohne Abwesenheit und Zurücknahmen).
    pub n: usize,
    pub summe: i32,
    pub abwesend: usize,
    /// Stunden im Zeitraum, in denen das Kind weder bewertet noch abwesend war.
    pub ohne: usize,
    pub stunden: usize,
    /// Anzahl je Stufe, Index 0 = -2 bis Index 4 = +2.
    pub verteilung: [usize; 5],
    pub letzte: Option<NaiveDate>,
    pub korrekturen: usize,
}

impl Auswertung {
    pub fn schnitt(&self) -> Option<f32> {
        (self.n > 0).then(|| self.summe as f32 / self.n as f32)
    }

    pub fn vorschlag(&self, grenzen: &[f32; 5], min: u32) -> Option<Note> {
        if self.n < min as usize {
            return None;
        }
        self.schnitt().map(|s| note_aus_schnitt(s, grenzen))
    }
}

/// Wertet ein Kind in einem Kurs aus, optional auf einen Zeitraum beschränkt.
pub fn auswerten(index: &Index<'_>, schueler_id: Id, zeitraum: Option<(NaiveDate, NaiveDate)>) -> Auswertung {
    let mut a = Auswertung::default();
    for st in &index.stunden {
        if let Some((von, bis)) = zeitraum
            && (st.datum < von || st.datum > bis)
        {
            continue;
        }
        if st.abgeschlossen.is_none() && index.wert(st.id, schueler_id).is_none() {
            continue;
        }
        a.stunden += 1;
        if index.korrigiert.contains(&(st.id, schueler_id)) {
            a.korrekturen += 1;
        }
        match index.wert(st.id, schueler_id) {
            Some(Wert::Punkte(p)) => {
                a.n += 1;
                a.summe += i32::from(p);
                a.verteilung[(p + 2).clamp(0, 4) as usize] += 1;
                a.letzte = a.letzte.max(Some(st.datum));
            }
            Some(Wert::Abwesend) => a.abwesend += 1,
            Some(Wert::Entfernt) | None => a.ohne += 1,
        }
    }
    a
}

fn zahl(x: f32) -> String {
    format!("{x:.2}").replace('.', ",")
}

fn grenze(x: f32) -> String {
    let s = format!("{x:.2}").replace('.', ",");
    if x > 0.0 { format!("+{s}") } else { s }
}

/// Der Rechenweg in Sätzen, so wie er einem Kind erklärt werden kann.
pub fn rechenweg(a: &Auswertung, grenzen: &[f32; 5], min: u32) -> Vec<String> {
    let mut z = Vec::new();
    let teile: Vec<String> = [(-2, 0), (-1, 1), (0, 2), (1, 3), (2, 4)]
        .iter()
        .filter(|(_, i)| a.verteilung[*i] > 0)
        .map(|(p, i)| {
            let p = if *p > 0 { format!("+{p}") } else { p.to_string() };
            format!("{} × ({p})", a.verteilung[*i])
        })
        .collect();
    if a.n == 0 {
        z.push("Noch keine Bewertung in diesem Zeitraum.".into());
        return z;
    }
    let summe = if a.summe > 0 { format!("+{}", a.summe) } else { a.summe.to_string() };
    z.push(format!("Bewertungen: {} = Summe {summe}", teile.join(" + ")));
    let s = a.summe as f32 / a.n as f32;
    z.push(format!("Schnitt: {summe} ÷ {} Bewertungen = {}", a.n, zahl(s)));
    if a.abwesend > 0 || a.ohne > 0 {
        z.push(format!(
            "Nicht eingerechnet: {} × abwesend, {} × ohne Bewertung (zählen nicht als 0).",
            a.abwesend, a.ohne
        ));
    }
    let note = note_aus_schnitt(s, grenzen);
    let (u, o) = bereich(note.ziffer, grenzen);
    let bereich_text = if note.ziffer == 1 {
        format!("ab {}", grenze(u))
    } else if note.ziffer == 6 {
        format!("unter {}", grenze(o))
    } else {
        format!("{} bis unter {}", grenze(u), grenze(o))
    };
    let drittel = match note.tendenz {
        Tendenz::Plus => ", oberes Drittel",
        Tendenz::Minus => ", unteres Drittel",
        Tendenz::Keine => "",
    };
    if a.n < min as usize {
        z.push(format!(
            "Noch kein Notenvorschlag: Es sind mindestens {min} Bewertungen nötig, bisher {}.",
            a.n
        ));
    } else {
        z.push(format!("Note {} liegt im Bereich {bereich_text}{drittel} → Vorschlag {note}", note.ziffer));
    }
    z
}

/// Die Umrechnungstabelle als lesbare Zeilen: (Note, Bereich).
pub fn tabelle(grenzen: &[f32; 5]) -> Vec<(String, String)> {
    (1..=6u8)
        .map(|n| {
            let (u, o) = bereich(n, grenzen);
            let text = match n {
                1 => format!("{} bis +2,00", grenze(u)),
                6 => format!("-2,00 bis unter {}", grenze(o)),
                _ => format!("{} bis unter {}", grenze(u), grenze(o)),
            };
            (n.to_string(), text)
        })
        .collect()
}

pub fn grenzen_gueltig(g: &[f32; 5]) -> bool {
    g.windows(2).all(|w| w[0] > w[1]) && g[0] <= 2.0 && g[4] >= -2.0
}

#[derive(Clone, Debug, Default)]
pub struct Fairness {
    pub median: f32,
    /// Kinder mit weniger als der Hälfte des Medians an Bewertungen.
    pub zu_wenig: Vec<Id>,
    /// Kinder nach Tagen ohne Bewertung, die längsten zuerst.
    pub zuletzt: Vec<(Id, Option<NaiveDate>)>,
    pub verteilung: [usize; 5],
    pub gesamt: usize,
}

pub fn fairness(daten: &Daten, kurs_id: Id, zeitraum: Option<(NaiveDate, NaiveDate)>) -> Fairness {
    let Some(klasse) = daten.kurs_klasse(kurs_id) else { return Fairness::default() };
    let index = daten.index(kurs_id);
    let kinder = klasse.aktive();
    let auswertungen: Vec<(Id, Auswertung)> =
        kinder.iter().map(|k| (k.id, auswerten(&index, k.id, zeitraum))).collect();
    let mut anzahlen: Vec<usize> = auswertungen.iter().map(|(_, a)| a.n).collect();
    anzahlen.sort_unstable();
    let median = match anzahlen.len() {
        0 => 0.0,
        l if l % 2 == 1 => anzahlen[l / 2] as f32,
        l => (anzahlen[l / 2 - 1] + anzahlen[l / 2]) as f32 / 2.0,
    };
    let mut f = Fairness { median, ..Fairness::default() };
    for (id, a) in &auswertungen {
        if median >= 2.0 && (a.n as f32) < median / 2.0 {
            f.zu_wenig.push(*id);
        }
        for i in 0..5 {
            f.verteilung[i] += a.verteilung[i];
        }
        f.gesamt += a.n;
        f.zuletzt.push((*id, a.letzte));
    }
    f.zuletzt.sort_by_key(|(_, d)| *d);
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Daten, Eintrag, Klasse, Kurs, Schueler, Stunde, STANDARD_GRENZEN};
    use chrono::{Local, TimeZone};

    const G: [f32; 5] = STANDARD_GRENZEN;

    #[test]
    fn umrechnung_mit_tendenzen() {
        assert_eq!(note_aus_schnitt(2.0, &G).to_string(), "1");
        assert_eq!(note_aus_schnitt(1.5, &G).to_string(), "1−");
        assert_eq!(note_aus_schnitt(1.4, &G).to_string(), "2+");
        assert_eq!(note_aus_schnitt(1.0, &G).to_string(), "2");
        assert_eq!(note_aus_schnitt(0.9, &G).to_string(), "2−");
        assert_eq!(note_aus_schnitt(0.5, &G).to_string(), "3+");
        assert_eq!(note_aus_schnitt(0.0, &G).to_string(), "3−");
        assert_eq!(note_aus_schnitt(-0.1, &G).to_string(), "4+");
        assert_eq!(note_aus_schnitt(-1.0, &G).to_string(), "5+");
        assert_eq!(note_aus_schnitt(-1.6, &G).to_string(), "6");
        assert_eq!(note_aus_schnitt(-2.0, &G).to_string(), "6");
    }

    #[test]
    fn tabelle_ist_lueckenlos() {
        for n in 1..6u8 {
            assert_eq!(bereich(n, &G).0, bereich(n + 1, &G).1);
        }
        assert!(grenzen_gueltig(&G));
        assert!(!grenzen_gueltig(&[1.0, 1.0, 0.0, -0.5, -1.0]));
    }

    fn daten() -> (Daten, Id, Vec<Id>) {
        let mut d = Daten::neu(chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        let kinder: Vec<Schueler> = ["Anna", "Ben", "Cem", "Dana"]
            .iter()
            .enumerate()
            .map(|(i, n)| Schueler { id: 100 + i as Id, vorname: n.to_string(), nachname: "X".into(), ausgetreten: false })
            .collect();
        let ids = kinder.iter().map(|k| k.id).collect();
        d.klassen.push(Klasse { id: 1, name: "7b".into(), schueler: kinder });
        d.kurse.push(Kurs { id: 2, klasse_id: 1, fach: "Mathe".into(), farbe: 0 });
        d.naechste_id = 1000;
        (d, 2, ids)
    }

    fn stunde(d: &mut Daten, kurs: Id, tag: u32) -> Id {
        let id = d.id();
        let t = Local.with_ymd_and_hms(2026, 12, tag, 9, 0, 0).unwrap();
        d.stunden.push(Stunde { id, kurs_id: kurs, datum: t.date_naive(), beginn: t, abgeschlossen: Some(t), start: 0 });
        id
    }

    fn eintrag(d: &mut Daten, st: Id, kind: Id, wert: Wert, ersetzt: Option<Id>) -> Id {
        let id = d.id();
        d.eintraege.push(Eintrag {
            id,
            stunde_id: st,
            schueler_id: kind,
            wert,
            notiz: String::new(),
            erfasst: Local::now(),
            ersetzt,
            grund: String::new(),
        });
        id
    }

    #[test]
    fn abwesenheit_zaehlt_nicht_als_null() {
        let (mut d, kurs, k) = daten();
        let s1 = stunde(&mut d, kurs, 1);
        let s2 = stunde(&mut d, kurs, 2);
        let s3 = stunde(&mut d, kurs, 3);
        eintrag(&mut d, s1, k[0], Wert::Punkte(2), None);
        eintrag(&mut d, s2, k[0], Wert::Abwesend, None);
        eintrag(&mut d, s3, k[0], Wert::Punkte(1), None);
        let a = auswerten(&d.index(kurs), k[0], None);
        assert_eq!((a.n, a.summe, a.abwesend, a.stunden), (2, 3, 1, 3));
        assert_eq!(a.schnitt(), Some(1.5));
    }

    #[test]
    fn korrektur_ersetzt_den_alten_wert_und_bleibt_sichtbar() {
        let (mut d, kurs, k) = daten();
        let s1 = stunde(&mut d, kurs, 1);
        let alt = eintrag(&mut d, s1, k[1], Wert::Punkte(-2), None);
        eintrag(&mut d, s1, k[1], Wert::Punkte(1), Some(alt));
        let a = auswerten(&d.index(kurs), k[1], None);
        assert_eq!((a.n, a.summe, a.korrekturen), (1, 1, 1));
        assert_eq!(d.verlauf(s1, k[1]).len(), 2);
        let neu = d.aktuell(s1, k[1]).unwrap().id;
        eintrag(&mut d, s1, k[1], Wert::Entfernt, Some(neu));
        let a = auswerten(&d.index(kurs), k[1], None);
        assert_eq!((a.n, a.ohne), (0, 1));
    }

    #[test]
    fn vorschlag_erst_ab_mindestanzahl() {
        let (mut d, kurs, k) = daten();
        for tag in 1..=4 {
            let s = stunde(&mut d, kurs, tag);
            eintrag(&mut d, s, k[2], Wert::Punkte(1), None);
        }
        let a = auswerten(&d.index(kurs), k[2], None);
        assert_eq!(a.vorschlag(&G, 5), None);
        assert_eq!(a.vorschlag(&G, 4).map(|n| n.to_string()), Some("2".into()));
        let weg = rechenweg(&a, &G, 5);
        assert!(weg.iter().any(|z| z.contains("mindestens 5")));
    }

    #[test]
    fn zeitraum_filtert() {
        let (mut d, kurs, k) = daten();
        let s1 = stunde(&mut d, kurs, 1);
        let s2 = stunde(&mut d, kurs, 20);
        eintrag(&mut d, s1, k[0], Wert::Punkte(-2), None);
        eintrag(&mut d, s2, k[0], Wert::Punkte(2), None);
        let von = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let bis = chrono::NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let a = auswerten(&d.index(kurs), k[0], Some((von, bis)));
        assert_eq!((a.n, a.summe), (1, 2));
    }

    #[test]
    fn fairness_findet_vernachlaessigte_kinder() {
        let (mut d, kurs, k) = daten();
        for tag in 1..=6 {
            let s = stunde(&mut d, kurs, tag);
            for (i, kind) in k.iter().enumerate() {
                if i == 3 && tag > 1 {
                    continue;
                }
                eintrag(&mut d, s, *kind, Wert::Punkte(0), None);
            }
        }
        let f = fairness(&d, kurs, None);
        assert_eq!(f.median, 6.0);
        assert_eq!(f.zu_wenig, vec![k[3]]);
        assert_eq!(f.zuletzt[0].0, k[3]);
        assert_eq!(f.gesamt, 19);
    }
}
