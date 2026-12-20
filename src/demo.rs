//! Beispieldaten zum Ausprobieren (`MN_DEMO=1`) und für Szenen/Headless-Prüfungen.
//! Im Demo-Modus wird nichts gespeichert.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

use crate::app::{App, Overlay, Phase, Screen};
use crate::model::{Daten, Eintrag, Klasse, Kurs, Schueler, Stunde, Wert};

const NAMEN_7B: [(&str, &str); 24] = [
    ("Anna", "Albrecht"),
    ("Ben", "Bauer"),
    ("Can", "Celik"),
    ("Dana", "Dietrich"),
    ("Elif", "Erdem"),
    ("Finn", "Fischer"),
    ("Greta", "Graf"),
    ("Hannes", "Hoffmann"),
    ("Ida", "Imhof"),
    ("Jonas", "Jung"),
    ("Klara", "König"),
    ("Leon", "Lange"),
    ("Mia", "Müller"),
    ("Noah", "Neumann"),
    ("Olivia", "Ott"),
    ("Paul", "Peters"),
    ("Quirin", "Quast"),
    ("Rosa", "Richter"),
    ("Samuel", "Schulz"),
    ("Tara", "Thomas"),
    ("Umut", "Uysal"),
    ("Valentina", "Vogel"),
    ("Wim", "Weber"),
    ("Zoe", "Zimmermann"),
];

const NAMEN_9A: [(&str, &str); 6] = [
    ("Amira", "Becker"),
    ("Lukas", "Brandt"),
    ("Sophie", "Engel"),
    ("Tim", "Hartmann"),
    ("Lea", "Krause"),
    ("Yusuf", "Öztürk"),
];

pub fn aktiv() -> bool {
    std::env::var("MN_DEMO").is_ok_and(|v| v == "1")
}

/// Einfacher, reproduzierbarer Zufall für die Beispielwerte.
struct Lcg(u64);

impl Lcg {
    fn naechste(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn schultage_zurueck(heute: NaiveDate, anzahl: usize, abstand: i64) -> Vec<NaiveDate> {
    let mut tage = Vec::new();
    let mut d = heute - Duration::days(1);
    while tage.len() < anzahl {
        if d.weekday().num_days_from_monday() < 5 {
            tage.push(d);
        }
        d -= Duration::days(abstand);
    }
    tage.reverse();
    tage
}

pub fn daten() -> Daten {
    let heute = crate::app::heute();
    let mut d = Daten::neu(heute);
    let mut zufall = Lcg(7);
    let klasse = |d: &mut Daten, name: &str, namen: &[(&str, &str)]| -> u64 {
        let id = d.id();
        let schueler = namen
            .iter()
            .map(|(v, n)| Schueler { id: d.id(), vorname: v.to_string(), nachname: n.to_string(), ausgetreten: false })
            .collect();
        d.klassen.push(Klasse { id, name: name.into(), schueler });
        id
    };
    let k7b = klasse(&mut d, "7b", &NAMEN_7B);
    let k9a = klasse(&mut d, "9a", &NAMEN_9A);
    let mathe = d.id();
    d.kurse.push(Kurs { id: mathe, klasse_id: k7b, fach: "Mathe".into(), farbe: 0 });
    let physik = d.id();
    d.kurse.push(Kurs { id: physik, klasse_id: k7b, fach: "Physik".into(), farbe: 4 });
    let deutsch = d.id();
    d.kurse.push(Kurs { id: deutsch, klasse_id: k9a, fach: "Deutsch".into(), farbe: 2 });

    let kinder_7b: Vec<u64> = d.klasse(k7b).map(|k| k.schueler.iter().map(|s| s.id).collect()).unwrap_or_default();
    let kinder_9a: Vec<u64> = d.klasse(k9a).map(|k| k.schueler.iter().map(|s| s.id).collect()).unwrap_or_default();
    let neigung = |i: usize| -> i64 { [1, 0, -1, 2, 0, 1, -1, 0, 1, 0, 2, -1][i % 12] };

    for (kurs, kinder, anzahl, abstand) in [(mathe, &kinder_7b, 16, 2), (physik, &kinder_7b, 8, 5), (deutsch, &kinder_9a, 10, 3)] {
        for (n, tag) in schultage_zurueck(heute, anzahl, abstand).into_iter().enumerate() {
            let id = d.id();
            let beginn = Local.with_ymd_and_hms(tag.year(), tag.month(), tag.day(), 8 + (n as u32 % 5), 0, 0).single().unwrap_or_else(Local::now);
            d.stunden.push(Stunde { id, kurs_id: kurs, datum: tag, beginn, abgeschlossen: Some(beginn + Duration::minutes(45)), start: 0 });
            for (i, kind) in kinder.iter().enumerate() {
                let r = zufall.naechste() % 100;
                let wert = if r < 6 {
                    Some(Wert::Abwesend)
                } else if r < 14 || (i == 16 && n % 3 != 0) {
                    None
                } else {
                    let rausch = (zufall.naechste() % 3) as i64 - 1;
                    Some(Wert::Punkte((neigung(i) + rausch).clamp(-2, 2) as i8))
                };
                if let Some(wert) = wert {
                    let eid = d.id();
                    let notiz = if r == 50 { "Referat vorgestellt".to_string() } else { String::new() };
                    d.eintraege.push(Eintrag { id: eid, stunde_id: id, schueler_id: *kind, wert, notiz, erfasst: beginn, ersetzt: None, grund: String::new() });
                }
            }
        }
    }
    // Eine protokollierte Korrektur, wie sie ein Kind nachfragen könnte.
    if let Some(st) = d.stunden.iter().find(|s| s.kurs_id == mathe).map(|s| s.id) {
        let kind = kinder_7b[0];
        let alt = d.aktuell(st, kind).map(|e| e.id);
        let eid = d.id();
        d.eintraege.push(Eintrag {
            id: eid,
            stunde_id: st,
            schueler_id: kind,
            wert: Wert::Punkte(1),
            notiz: String::new(),
            erfasst: Local::now(),
            ersetzt: alt,
            grund: "Mit Ben verwechselt".into(),
        });
    }
    // Eine laufende Stunde von heute, halb bewertet.
    let id = d.id();
    let jetzt = Local::now();
    d.stunden.push(Stunde { id, kurs_id: mathe, datum: heute, beginn: jetzt, abgeschlossen: None, start: 0 });
    for (i, kind) in kinder_7b.iter().take(9).enumerate() {
        let eid = d.id();
        let wert = if i == 4 { Wert::Abwesend } else { Wert::Punkte((neigung(i)).clamp(-2, 2) as i8) };
        d.eintraege.push(Eintrag { id: eid, stunde_id: id, schueler_id: *kind, wert, notiz: String::new(), erfasst: jetzt, ersetzt: None, grund: String::new() });
    }
    d
}

pub fn zustand() -> App {
    let mut app = App::mit_daten(daten());
    app.ui.cursor = 9;
    app
}

fn mit(screen: Screen) -> App {
    let mut app = zustand();
    app.ui.screen = screen;
    app
}

type Szene = (&'static str, fn(&mut App));

pub static SZENEN: &[Szene] = &[
    ("bewerten", |s| *s = zustand()),
    ("uebersicht", |s| *s = mit(Screen::Uebersicht)),
    ("schueler", |s| {
        *s = zustand();
        let kind = s.kinder().first().map(|k| k.id).unwrap_or(0);
        s.ui.screen = Screen::Schueler(kind);
    }),
    ("klassen", |s| {
        *s = mit(Screen::Klassen);
        s.ui.klasse = s.daten().and_then(|d| d.klassen.first().map(|k| k.id));
    }),
    ("neue-klasse", |s| {
        *s = mit(Screen::Klassen);
        s.ui.neue_klasse = true;
        crate::app::setzen(&mut s.f.klassenname, "8c");
        let namen: Vec<String> = (1..=40).map(|i| format!("Nachname {i}, Vorname {i}")).collect();
        crate::app::setzen(&mut s.f.namen, &namen.join("\n"));
    }),
    ("einstellungen", |s| {
        *s = mit(Screen::Einstellungen);
        s.einstellungen_laden();
    }),
    ("abschluss", |s| {
        *s = zustand();
        s.ui.overlay = Overlay::Abschluss;
    }),
    ("hilfe", |s| {
        *s = zustand();
        s.ui.overlay = Overlay::Hilfe;
    }),
    ("korrektur", |s| {
        *s = zustand();
        let kind = s.kinder().first().map(|k| k.id).unwrap_or(0);
        s.ui.screen = Screen::Schueler(kind);
        let st = s.daten().and_then(|d| d.stunden.first().map(|x| x.id)).unwrap_or(0);
        s.ui.overlay = Overlay::Korrektur { stunde: st, schueler: kind, wert: Some(Wert::Punkte(2)) };
    }),
    ("gesperrt", |s| {
        *s = zustand();
        s.sitzung = None;
        s.phase = Phase::Gesperrt;
    }),
    ("einrichten", |s| {
        *s = zustand();
        s.sitzung = None;
        s.phase = Phase::Einrichten;
    }),
    ("leer", |s| *s = App::mit_daten(Daten::neu(crate::app::heute()))),
    ("update", |s| {
        *s = mit(Screen::Einstellungen);
        s.einstellungen_laden();
        let release = crate::update::Release {
            version: "0.2.0".into(),
            notizen: "- Schnellere Übersicht\n- Neue Tastenkürzel im Bewertungsblatt".into(),
            seite: crate::update::release_seite(),
            paket: Some(crate::update::Paket { name: "muendliche-noten-linux-x86_64.AppImage".into(), url: String::new(), groesse: 22_000_000 }),
        };
        s.sys.update = crate::update::Status::Laedt { release, geladen: 9_400_000, gesamt: 22_000_000 };
    }),
];
