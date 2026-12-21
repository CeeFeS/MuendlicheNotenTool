//! Datenmodell: Klassen, Kurse (Klasse + Fach), Stunden und das nur anhängende Bewertungsprotokoll.

use std::collections::HashMap;

use chrono::{DateTime, Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};

pub type Id = u64;

pub const FORMAT_VERSION: u32 = 1;

/// Die fünf Stufen der Skala, von Schlecht (-2) bis Gut (+2).
pub const STUFEN: [(i8, &str); 5] = [
    (-2, "Schlecht"),
    (-1, "Eher schwach"),
    (0, "Neutral"),
    (1, "Eher gut"),
    (2, "Gut"),
];

pub fn stufen_name(p: i8) -> &'static str {
    STUFEN.iter().find(|(w, _)| *w == p).map_or("?", |(_, n)| n)
}

pub fn punkte_text(p: i8) -> String {
    if p > 0 { format!("+{p}") } else { p.to_string() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wert {
    Punkte(i8),
    Abwesend,
    /// Eine Korrektur, die eine frühere Bewertung zurücknimmt.
    Entfernt,
}

impl Wert {
    pub fn kurz(self) -> String {
        match self {
            Wert::Punkte(p) => punkte_text(p),
            Wert::Abwesend => "abw.".into(),
            Wert::Entfernt => "entfernt".into(),
        }
    }

    pub fn lang(self) -> String {
        match self {
            Wert::Punkte(p) => format!("{} ({})", stufen_name(p), punkte_text(p)),
            Wert::Abwesend => "Abwesend".into(),
            Wert::Entfernt => "Bewertung zurückgenommen".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Schueler {
    pub id: Id,
    pub vorname: String,
    pub nachname: String,
    #[serde(default)]
    pub ausgetreten: bool,
}

impl Schueler {
    pub fn name(&self) -> String {
        if self.vorname.is_empty() {
            self.nachname.clone()
        } else if self.nachname.is_empty() {
            self.vorname.clone()
        } else {
            format!("{} {}", self.vorname, self.nachname)
        }
    }

    fn sortier_schluessel(&self) -> (String, String) {
        (self.nachname.to_lowercase(), self.vorname.to_lowercase())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Klasse {
    pub id: Id,
    pub name: String,
    pub schueler: Vec<Schueler>,
}

impl Klasse {
    /// Aktive Kinder, alphabetisch nach Nachname, dann Vorname.
    pub fn aktive(&self) -> Vec<&Schueler> {
        self.aktive_nach(Sortierung::Nachname)
    }

    /// Aktive Kinder in einer festen Reihenfolge (Nachname, Vorname oder Import).
    pub fn aktive_nach(&self, sortierung: Sortierung) -> Vec<&Schueler> {
        let mut v: Vec<&Schueler> = self.schueler.iter().filter(|s| !s.ausgetreten).collect();
        match sortierung.fuer_listen() {
            Sortierung::Vorname => v.sort_by_key(|s| (s.vorname.to_lowercase(), s.nachname.to_lowercase())),
            Sortierung::Import => {}
            _ => v.sort_by_key(|s| s.sortier_schluessel()),
        }
        v
    }
}

/// Mischt reproduzierbar: derselbe Startwert ergibt dieselbe Reihenfolge.
fn mischen<T>(v: &mut [T], startwert: u64) {
    let mut x = startwert.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for i in (1..v.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kurs {
    pub id: Id,
    pub klasse_id: Id,
    pub fach: String,
    pub farbe: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stunde {
    pub id: Id,
    pub kurs_id: Id,
    pub datum: NaiveDate,
    pub beginn: DateTime<Local>,
    pub abgeschlossen: Option<DateTime<Local>>,
    /// Startposition des Durchgangs in der alphabetischen Liste.
    #[serde(default)]
    pub start: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Eintrag {
    pub id: Id,
    pub stunde_id: Id,
    pub schueler_id: Id,
    pub wert: Wert,
    #[serde(default)]
    pub notiz: String,
    pub erfasst: DateTime<Local>,
    /// Bei einer Korrektur: der Eintrag, der ersetzt wird.
    #[serde(default)]
    pub ersetzt: Option<Id>,
    #[serde(default)]
    pub grund: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Endnote {
    pub id: Id,
    pub kurs_id: Id,
    pub schueler_id: Id,
    pub halbjahr: u8,
    pub note: String,
    pub vermerk: String,
    pub erfasst: DateTime<Local>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Halbjahr {
    pub name: String,
    pub start: NaiveDate,
    pub ende: NaiveDate,
}

/// Reihenfolge der SuS im Durchgang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sortierung {
    #[default]
    Nachname,
    Vorname,
    Import,
    /// Jede Stunde neu gemischt, innerhalb einer Stunde stabil.
    Zufall,
    /// Wer bisher am wenigsten bewertet wurde, kommt zuerst dran.
    WenigsteZuerst,
    /// Wer am längsten nicht bewertet wurde, kommt zuerst dran.
    LaengsteZuerst,
}

impl Sortierung {
    pub const ALLE: [Sortierung; 6] = [
        Sortierung::Nachname,
        Sortierung::Vorname,
        Sortierung::Import,
        Sortierung::Zufall,
        Sortierung::WenigsteZuerst,
        Sortierung::LaengsteZuerst,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Sortierung::Nachname => "Alphabetisch nach Nachname",
            Sortierung::Vorname => "Alphabetisch nach Vorname",
            Sortierung::Import => "Wie beim Import",
            Sortierung::Zufall => "Zufällig, jede Stunde neu",
            Sortierung::WenigsteZuerst => "Wenigste Bewertungen zuerst",
            Sortierung::LaengsteZuerst => "Am längsten nicht bewertet zuerst",
        }
    }

    pub fn beschreibung(self) -> &'static str {
        match self {
            Sortierung::Nachname => "Feste Reihenfolge, leicht zu finden.",
            Sortierung::Vorname => "Feste Reihenfolge nach Rufnamen.",
            Sortierung::Import => "Reihenfolge der eingefügten Liste, z. B. Sitzplan.",
            Sortierung::Zufall => "Niemand steht immer am Anfang oder Ende.",
            Sortierung::WenigsteZuerst => "Gleicht die Anzahl der Bewertungen aus.",
            Sortierung::LaengsteZuerst => "Holt SuS nach vorn, die lange nicht dran waren.",
        }
    }

    /// Ob die Reihenfolge fest ist, sodass ein rotierender Startpunkt sinnvoll ist.
    pub fn fest(self) -> bool {
        matches!(self, Sortierung::Nachname | Sortierung::Vorname | Sortierung::Import)
    }

    /// Feste Reihenfolge für Übersichten (Raster, Verwaltung): wechselnde Sortierungen
    /// fallen dort auf den Nachnamen zurück, damit Namen an ihrem Platz bleiben.
    pub fn fuer_listen(self) -> Sortierung {
        if self.fest() { self } else { Sortierung::Nachname }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Einstellungen {
    pub schuljahr: String,
    pub halbjahre: [Halbjahr; 2],
    /// Untergrenzen des Punkteschnitts für die Noten 1 bis 5; darunter 6.
    pub grenzen: [f32; 5],
    pub min_bewertungen: u32,
    pub sperre_minuten: u32,
    pub rotation: bool,
    #[serde(default = "an")]
    pub auto_update: bool,
    #[serde(default)]
    pub sortierung: Sortierung,
}

fn an() -> bool {
    true
}

impl Einstellungen {
    pub fn fuer_datum(heute: NaiveDate) -> Self {
        let jahr = if heute.month() >= 8 { heute.year() } else { heute.year() - 1 };
        let d = |y, m, t| NaiveDate::from_ymd_opt(y, m, t).expect("gültiges Datum");
        Einstellungen {
            schuljahr: format!("{}/{:02}", jahr, (jahr + 1) % 100),
            halbjahre: [
                Halbjahr { name: "1. Halbjahr".into(), start: d(jahr, 8, 1), ende: d(jahr + 1, 1, 31) },
                Halbjahr { name: "2. Halbjahr".into(), start: d(jahr + 1, 2, 1), ende: d(jahr + 1, 7, 31) },
            ],
            grenzen: STANDARD_GRENZEN,
            min_bewertungen: 5,
            sperre_minuten: 10,
            rotation: true,
            auto_update: true,
            sortierung: Sortierung::Nachname,
        }
    }

    /// Index des Halbjahres, in dem `datum` liegt (sonst das nächstliegende).
    pub fn halbjahr_von(&self, datum: NaiveDate) -> usize {
        if datum > self.halbjahre[0].ende { 1 } else { 0 }
    }

    pub fn zeitraum(&self, hj: usize) -> (NaiveDate, NaiveDate) {
        let h = &self.halbjahre[hj.min(1)];
        (h.start, h.ende)
    }
}

pub const STANDARD_GRENZEN: [f32; 5] = [1.5, 0.75, 0.0, -0.75, -1.5];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Daten {
    pub version: u32,
    pub einstellungen: Einstellungen,
    pub klassen: Vec<Klasse>,
    pub kurse: Vec<Kurs>,
    pub stunden: Vec<Stunde>,
    pub eintraege: Vec<Eintrag>,
    #[serde(default)]
    pub endnoten: Vec<Endnote>,
    pub naechste_id: Id,
}

impl Daten {
    pub fn neu(heute: NaiveDate) -> Self {
        Daten {
            version: FORMAT_VERSION,
            einstellungen: Einstellungen::fuer_datum(heute),
            klassen: Vec::new(),
            kurse: Vec::new(),
            stunden: Vec::new(),
            eintraege: Vec::new(),
            endnoten: Vec::new(),
            naechste_id: 1,
        }
    }

    pub fn id(&mut self) -> Id {
        let id = self.naechste_id;
        self.naechste_id += 1;
        id
    }

    pub fn klasse(&self, id: Id) -> Option<&Klasse> {
        self.klassen.iter().find(|k| k.id == id)
    }

    pub fn klasse_mut(&mut self, id: Id) -> Option<&mut Klasse> {
        self.klassen.iter_mut().find(|k| k.id == id)
    }

    pub fn kurs(&self, id: Id) -> Option<&Kurs> {
        self.kurse.iter().find(|k| k.id == id)
    }

    pub fn stunde(&self, id: Id) -> Option<&Stunde> {
        self.stunden.iter().find(|s| s.id == id)
    }

    pub fn kurs_name(&self, id: Id) -> String {
        match self.kurs(id) {
            Some(k) => format!("{} {}", self.klasse(k.klasse_id).map_or("?", |c| c.name.as_str()), k.fach),
            None => "?".into(),
        }
    }

    pub fn kurs_klasse(&self, kurs_id: Id) -> Option<&Klasse> {
        self.kurs(kurs_id).and_then(|k| self.klasse(k.klasse_id))
    }

    pub fn schueler(&self, id: Id) -> Option<&Schueler> {
        self.klassen.iter().flat_map(|k| k.schueler.iter()).find(|s| s.id == id)
    }

    pub fn schueler_name(&self, id: Id) -> String {
        self.schueler(id).map_or_else(|| "?".into(), Schueler::name)
    }

    /// SuS eines Kurses in der eingestellten Reihenfolge für den Durchgang. Wechselnde
    /// Reihenfolgen zählen nur abgeschlossene Stunden, damit sie während einer Stunde stabil
    /// bleiben; Gleichstände entscheidet der Nachname.
    pub fn durchgang(&self, kurs_id: Id) -> Vec<&Schueler> {
        let Some(klasse) = self.kurs_klasse(kurs_id) else { return Vec::new() };
        let sortierung = self.einstellungen.sortierung;
        let mut v = klasse.aktive_nach(sortierung);
        if sortierung.fest() {
            return v;
        }
        let offen = self.offene_stunde(kurs_id).map(|st| st.id);
        if sortierung == Sortierung::Zufall {
            let bisher = self.stunden.iter().filter(|st| st.kurs_id == kurs_id && Some(st.id) != offen).count() as u64;
            mischen(&mut v, kurs_id.wrapping_mul(1_000_003) ^ bisher.wrapping_mul(7919));
            return v;
        }
        let heute = Local::now().date_naive();
        let (von, bis) = self.einstellungen.zeitraum(self.einstellungen.halbjahr_von(heute));
        let geschlossen: HashMap<Id, NaiveDate> = self
            .stunden
            .iter()
            .filter(|st| st.kurs_id == kurs_id && st.abgeschlossen.is_some() && st.datum >= von && st.datum <= bis)
            .map(|st| (st.id, st.datum))
            .collect();
        let mut anzahl: HashMap<Id, usize> = HashMap::new();
        let mut letzte: HashMap<Id, NaiveDate> = HashMap::new();
        let index = self.index(kurs_id);
        for ((stunde, kind), e) in &index.gueltig {
            let Some(datum) = geschlossen.get(stunde) else { continue };
            if matches!(e.wert, Wert::Punkte(_)) {
                *anzahl.entry(*kind).or_default() += 1;
                let l = letzte.entry(*kind).or_insert(*datum);
                *l = (*l).max(*datum);
            }
        }
        match sortierung {
            Sortierung::WenigsteZuerst => v.sort_by_key(|k| anzahl.get(&k.id).copied().unwrap_or(0)),
            _ => v.sort_by_key(|k| letzte.get(&k.id).copied()),
        }
        v
    }

    /// Kurse sortiert nach Klasse und Fach, wie in der Seitenleiste.
    pub fn kurse_sortiert(&self) -> Vec<&Kurs> {
        let mut v: Vec<&Kurs> = self.kurse.iter().collect();
        v.sort_by_key(|k| (natuerlich(&self.klasse(k.klasse_id).map_or(String::new(), |c| c.name.clone())), k.fach.to_lowercase()));
        v
    }

    /// Die noch offene Stunde eines Kurses, falls es eine gibt.
    pub fn offene_stunde(&self, kurs_id: Id) -> Option<&Stunde> {
        self.stunden.iter().rev().find(|s| s.kurs_id == kurs_id && s.abgeschlossen.is_none())
    }

    /// Alle Einträge einer Stunde für ein Kind, in Erfassungsreihenfolge.
    pub fn verlauf(&self, stunde_id: Id, schueler_id: Id) -> Vec<&Eintrag> {
        self.eintraege.iter().filter(|e| e.stunde_id == stunde_id && e.schueler_id == schueler_id).collect()
    }

    /// Der gültige Wert: der jüngste Eintrag für diese Stunde und dieses Kind.
    pub fn aktuell(&self, stunde_id: Id, schueler_id: Id) -> Option<&Eintrag> {
        self.eintraege.iter().rev().find(|e| e.stunde_id == stunde_id && e.schueler_id == schueler_id)
    }

    /// Gültige Einträge pro (Stunde, Kind) für einen Kurs.
    pub fn index(&self, kurs_id: Id) -> Index<'_> {
        let stunden: Vec<&Stunde> = {
            let mut v: Vec<&Stunde> = self.stunden.iter().filter(|s| s.kurs_id == kurs_id).collect();
            v.sort_by_key(|s| (s.datum, s.beginn));
            v
        };
        let ids: std::collections::HashSet<Id> = stunden.iter().map(|s| s.id).collect();
        let mut gueltig: HashMap<(Id, Id), &Eintrag> = HashMap::new();
        let mut korrigiert: std::collections::HashSet<(Id, Id)> = std::collections::HashSet::new();
        for e in &self.eintraege {
            if !ids.contains(&e.stunde_id) {
                continue;
            }
            if e.ersetzt.is_some() {
                korrigiert.insert((e.stunde_id, e.schueler_id));
            }
            gueltig.insert((e.stunde_id, e.schueler_id), e);
        }
        Index { stunden, gueltig, korrigiert }
    }

    pub fn kurs_loeschen(&mut self, kurs_id: Id) {
        let stunden: std::collections::HashSet<Id> =
            self.stunden.iter().filter(|s| s.kurs_id == kurs_id).map(|s| s.id).collect();
        self.eintraege.retain(|e| !stunden.contains(&e.stunde_id));
        self.stunden.retain(|s| s.kurs_id != kurs_id);
        self.endnoten.retain(|n| n.kurs_id != kurs_id);
        self.kurse.retain(|k| k.id != kurs_id);
    }

    /// Löscht eine Klasse endgültig mit allen Kursen, Stunden und Bewertungen.
    pub fn klasse_loeschen(&mut self, klasse_id: Id) {
        let kurse: Vec<Id> = self.kurse.iter().filter(|k| k.klasse_id == klasse_id).map(|k| k.id).collect();
        for k in kurse {
            self.kurs_loeschen(k);
        }
        self.klassen.retain(|k| k.id != klasse_id);
    }

    /// Entfernt ein Kind mit allen Einträgen und Endnoten aus allen Kursen.
    pub fn loeschen_schueler(&mut self, schueler_id: Id) {
        for k in &mut self.klassen {
            k.schueler.retain(|s| s.id != schueler_id);
        }
        self.eintraege.retain(|e| e.schueler_id != schueler_id);
        self.endnoten.retain(|n| n.schueler_id != schueler_id);
    }

    pub fn freie_farbe(&self) -> u8 {
        let mut zaehler = [0usize; 8];
        for k in &self.kurse {
            zaehler[usize::from(k.farbe) % 8] += 1;
        }
        let min = *zaehler.iter().min().unwrap_or(&0);
        zaehler.iter().position(|&z| z == min).unwrap_or(0) as u8
    }

    pub fn endnote(&self, kurs_id: Id, schueler_id: Id, hj: u8) -> Option<&Endnote> {
        self.endnoten.iter().rev().find(|n| n.kurs_id == kurs_id && n.schueler_id == schueler_id && n.halbjahr == hj)
    }
}

pub struct Index<'a> {
    pub stunden: Vec<&'a Stunde>,
    pub gueltig: HashMap<(Id, Id), &'a Eintrag>,
    pub korrigiert: std::collections::HashSet<(Id, Id)>,
}

impl<'a> Index<'a> {
    pub fn wert(&self, stunde_id: Id, schueler_id: Id) -> Option<Wert> {
        self.gueltig.get(&(stunde_id, schueler_id)).map(|e| e.wert)
    }

    pub fn stunden_im(&self, von: NaiveDate, bis: NaiveDate) -> Vec<&'a Stunde> {
        self.stunden.iter().copied().filter(|s| s.datum >= von && s.datum <= bis).collect()
    }
}

/// Sortierschlüssel, der "5a" vor "10b" einordnet.
fn natuerlich(s: &str) -> (u32, String) {
    let ziffern: String = s.chars().take_while(char::is_ascii_digit).collect();
    (ziffern.parse().unwrap_or(u32::MAX), s.to_lowercase())
}

/// Liest eine eingefügte Namensliste: eine Zeile pro Kind, "Nachname, Vorname",
/// "Nachname; Vorname", Tab-getrennt oder "Vorname Nachname".
pub fn namen_parsen(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for zeile in text.lines() {
        let z = zeile.trim().trim_start_matches('\u{feff}');
        if z.is_empty() {
            continue;
        }
        let z = z.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')').trim();
        if z.is_empty() {
            continue;
        }
        let paar = if let Some((nach, vor)) = z.split_once(',').or_else(|| z.split_once(';')).or_else(|| z.split_once('\t')) {
            (vor.trim().to_string(), nach.trim().to_string())
        } else if let Some((vor, nach)) = z.rsplit_once(' ') {
            (vor.trim().to_string(), nach.trim().to_string())
        } else {
            (String::new(), z.to_string())
        };
        if paar.0.eq_ignore_ascii_case("vorname") || paar.1.eq_ignore_ascii_case("nachname") || paar.1.eq_ignore_ascii_case("name") {
            continue;
        }
        out.push(paar);
    }
    out
}

/// Liest eine CSV-Datei mit Kopfzeile (Spalten "Nachname"/"Vorname" oder "Name").
pub fn csv_parsen(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let text = String::from_utf8(bytes.to_vec())
        .unwrap_or_else(|_| bytes.iter().map(|&b| char::from(b)).collect());
    let trenner = {
        let kopf = text.lines().next().unwrap_or("");
        [';', ',', '\t'].into_iter().max_by_key(|t| kopf.matches(*t).count()).unwrap_or(';')
    };
    let mut leser = csv::ReaderBuilder::new()
        .delimiter(trenner as u8)
        .flexible(true)
        .has_headers(true)
        .from_reader(text.as_bytes());
    let kopf: Vec<String> = leser
        .headers()
        .map_err(|e| format!("CSV-Kopfzeile nicht lesbar: {e}"))?
        .iter()
        .map(|h| h.trim().trim_start_matches('\u{feff}').to_lowercase())
        .collect();
    let finde = |namen: &[&str]| kopf.iter().position(|h| namen.iter().any(|n| h == n || h.contains(n)));
    let nach = finde(&["nachname", "familienname", "last"]);
    let vor = finde(&["vorname", "rufname", "first"]);
    let voll = finde(&["name", "schüler", "schueler"]);
    let mut out = Vec::new();
    for zeile in leser.records() {
        let zeile = zeile.map_err(|e| format!("CSV-Zeile nicht lesbar: {e}"))?;
        let feld = |i: Option<usize>| i.and_then(|i| zeile.get(i)).unwrap_or("").trim().to_string();
        match (nach, vor) {
            (Some(_), _) | (_, Some(_)) => {
                let (n, v) = (feld(nach), feld(vor));
                if !n.is_empty() || !v.is_empty() {
                    out.push((v, n));
                }
            }
            _ => {
                let roh = feld(voll.or(Some(0)));
                out.extend(namen_parsen(&roh));
            }
        }
    }
    if out.is_empty() {
        return Err("Keine Namen gefunden. Erwartet wird eine Spalte \"Nachname\" und \"Vorname\" oder \"Name\".".into());
    }
    Ok(out)
}

pub fn datum_text(d: NaiveDate) -> String {
    d.format("%d.%m.%Y").to_string()
}

pub fn datum_kurz(d: NaiveDate) -> String {
    const MONATE: [&str; 12] = ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"];
    format!("{}. {}", d.day(), MONATE[d.month0() as usize])
}

pub fn wochentag(d: NaiveDate) -> &'static str {
    ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][d.weekday().num_days_from_monday() as usize]
}

pub fn datum_parsen(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    NaiveDate::parse_from_str(s, "%d.%m.%Y")
        .or_else(|_| NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .or_else(|_| NaiveDate::parse_from_str(s, "%d.%m.%y"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namensliste_erkennt_beide_schreibweisen() {
        let n = namen_parsen("Müller, Anna\nBen Schmidt\n\n3. Yilmaz; Elif\nNachname, Vorname\nMeier\tTom");
        assert_eq!(
            n,
            vec![
                ("Anna".into(), "Müller".into()),
                ("Ben".into(), "Schmidt".into()),
                ("Elif".into(), "Yilmaz".into()),
                ("Tom".into(), "Meier".into()),
            ]
        );
    }

    #[test]
    fn csv_mit_spalten() {
        let n = csv_parsen("Nr;Nachname;Vorname\n1;Özdemir;Can\n2;Lang;Mia\n".as_bytes()).unwrap();
        assert_eq!(n, vec![("Can".into(), "Özdemir".into()), ("Mia".into(), "Lang".into())]);
    }

    #[test]
    fn halbjahr_aus_datum() {
        let e = Einstellungen::fuer_datum(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap());
        assert_eq!(e.schuljahr, "2026/27");
        assert_eq!(e.halbjahr_von(NaiveDate::from_ymd_opt(2027, 3, 1).unwrap()), 1);
        assert_eq!(e.halbjahr_von(NaiveDate::from_ymd_opt(2026, 9, 1).unwrap()), 0);
    }
}
