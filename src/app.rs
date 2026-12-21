//! App-Zustand und alle Aktionen: Entsperren, Bewerten, Korrigieren, Speichern, Sperren.

use std::time::Duration;

use chrono::{Local, NaiveDate};
use rune::{AppHandle, TextEdit, Tx, WakeKey};

use crate::model::{Daten, Eintrag, Endnote, Id, Klasse, Kurs, Schueler, Stunde, Wert};
use crate::store::{self, OeffnenFehler, Pfade, Speicherer, Tresor, Zugang};
use crate::update::Status as UpdateStatus;

pub const WAKE_SPEICHERN: WakeKey = WakeKey::new(1);
pub const WAKE_SPERRE: WakeKey = WakeKey::new(2);
pub const WAKE_TOAST: WakeKey = WakeKey::new(3);
const SPEICHER_VERZUG: f64 = 0.8;

pub enum Phase {
    Einrichten,
    /// Nach dem Einrichten: der Wiederherstellungsschlüssel wird genau einmal gezeigt.
    Schluessel(String),
    Gesperrt,
    Offen,
}

pub struct Sitzung {
    pub tresor: Tresor,
    pub daten: Daten,
    pub dirty: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Bewerten,
    Uebersicht,
    Schueler(Id),
    Klassen,
    Einstellungen,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Overlay {
    Keins,
    Suche,
    Hilfe,
    Abschluss,
    /// Korrektur oder Nachtrag einer Bewertung in einer Stunde.
    Korrektur { stunde: Id, schueler: Id, wert: Option<Wert> },
    Endnote { schueler: Id },
    KlasseLoeschen { klasse: Id },
    SchuelerLoeschen { schueler: Id },
    KursLoeschen { kurs: Id },
    Import { bytes: Vec<u8> },
    /// Nach dem Entsperren mit dem Wiederherstellungsschlüssel: neues Passwort ist Pflicht.
    NeuesPasswort,
}

/// Eine rückgängig machbare Eingabe in der offenen Stunde.
#[derive(Clone, Debug)]
pub struct Undo {
    pub stunde: Id,
    pub schueler: Id,
    pub vorher: Option<Wert>,
    pub cursor: usize,
    pub stunde_neu: bool,
}

pub struct Toast {
    pub text: String,
    pub bis: f64,
    pub fehler: bool,
}

pub struct Ui {
    pub screen: Screen,
    pub kurs: Option<Id>,
    pub hj: usize,
    pub cursor: usize,
    pub undo: Vec<Undo>,
    pub overlay: Overlay,
    pub suche_auswahl: usize,
    pub klasse: Option<Id>,
    pub neue_klasse: bool,
    pub notiz_offen: bool,
    pub wiederherstellen: bool,
    pub einstellungen_fehler: Option<String>,
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            screen: Screen::Bewerten,
            kurs: None,
            hj: 0,
            cursor: 0,
            undo: Vec::new(),
            overlay: Overlay::Keins,
            suche_auswahl: 0,
            klasse: None,
            neue_klasse: false,
            notiz_offen: false,
            wiederherstellen: false,
            einstellungen_fehler: None,
        }
    }
}

fn zeile() -> TextEdit {
    let mut t = TextEdit::new("");
    t.set_single_line(true);
    t
}

fn geheim() -> TextEdit {
    let mut t = TextEdit::new("").secure();
    t.set_single_line(true);
    t
}

/// Alle Eingabefelder. Liegen flach im Zustand, damit `on_edit` sie direkt binden kann.
pub struct Felder {
    pub passwort: TextEdit,
    pub passwort2: TextEdit,
    pub wiederherstellung: TextEdit,
    pub suche: TextEdit,
    pub notiz: TextEdit,
    pub grund: TextEdit,
    pub endnote: TextEdit,
    pub vermerk: TextEdit,
    pub klassenname: TextEdit,
    pub namen: TextEdit,
    pub fach: TextEdit,
    pub bestaetigung: TextEdit,
    pub schuljahr: TextEdit,
    pub hj: [TextEdit; 4],
    pub grenzen: [TextEdit; 5],
    pub min_bewertungen: TextEdit,
    pub sperre: TextEdit,
}

impl Default for Felder {
    fn default() -> Self {
        Felder {
            passwort: geheim(),
            passwort2: geheim(),
            wiederherstellung: zeile(),
            suche: zeile(),
            notiz: zeile(),
            grund: zeile(),
            endnote: zeile(),
            vermerk: zeile(),
            klassenname: zeile(),
            namen: TextEdit::new(""),
            fach: zeile(),
            bestaetigung: zeile(),
            schuljahr: zeile(),
            hj: std::array::from_fn(|_| zeile()),
            grenzen: std::array::from_fn(|_| zeile()),
            min_bewertungen: zeile(),
            sperre: zeile(),
        }
    }
}

pub fn leeren(t: &mut TextEdit) {
    t.clear();
}

pub fn setzen(t: &mut TextEdit, s: &str) {
    t.clear();
    t.replace_text_recorded(s);
}

pub struct Sys {
    pub handle: Option<AppHandle<App>>,
    pub pfade: Pfade,
    pub speicher: Option<Speicherer>,
    pub beschaeftigt: bool,
    pub fehler: Option<String>,
    pub toast: Option<Toast>,
    pub aktiv: f64,
    pub speichern_um: Option<f64>,
    pub uhr: f64,
    pub update: crate::update::Status,
    pub update_ausgeblendet: bool,
    pub update_geprueft: Option<f64>,
}

pub struct App {
    pub phase: Phase,
    pub sitzung: Option<Box<Sitzung>>,
    pub f: Felder,
    pub ui: Ui,
    pub sys: Sys,
}

pub fn heute() -> NaiveDate {
    Local::now().date_naive()
}

impl App {
    pub fn neu(pfade: Pfade, handle: Option<AppHandle<App>>) -> App {
        let phase = if pfade.existiert() { Phase::Gesperrt } else { Phase::Einrichten };
        let speicher = Some(Speicherer::starten(pfade.clone()));
        App {
            phase,
            sitzung: None,
            f: Felder::default(),
            ui: Ui::default(),
            sys: Sys {
                handle,
                pfade,
                speicher,
                beschaeftigt: false,
                fehler: None,
                toast: None,
                aktiv: 0.0,
                speichern_um: None,
                uhr: 0.0,
                update: crate::update::Status::Unbekannt,
                update_ausgeblendet: false,
                update_geprueft: None,
            },
        }
    }

    /// Ein entsperrter Zustand mit vorgegebenen Daten, für Tests und Szenen.
    pub fn mit_daten(daten: Daten) -> App {
        let (tresor, _) = Tresor::neu("test").expect("Tresor");
        let pfade = Pfade { ordner: std::env::temp_dir().join("muendliche-noten-szene") };
        let mut app = App::neu(pfade, None);
        app.sys.speicher = None;
        app.phase = Phase::Offen;
        app.ui.kurs = daten.kurse_sortiert().first().map(|k| k.id);
        app.sitzung = Some(Box::new(Sitzung { tresor, daten, dirty: false }));
        app.cursor_auf_start();
        app
    }

    pub fn daten(&self) -> Option<&Daten> {
        self.sitzung.as_ref().map(|s| &s.daten)
    }

    pub fn offen(&self) -> bool {
        matches!(self.phase, Phase::Offen) && self.sitzung.is_some()
    }

    // ----- Aktivität, Speichern, Meldungen -------------------------------------------------

    pub fn aktivitaet(&mut self, tx: &mut Tx) {
        self.sys.aktiv = tx.clock();
        if let Some(d) = self.daten() {
            let min = d.einstellungen.sperre_minuten.max(1);
            tx.wake_after_key(WAKE_SPERRE, Duration::from_secs(u64::from(min) * 60 + 1));
        }
    }

    pub fn geaendert(&mut self, tx: &mut Tx) {
        if let Some(s) = self.sitzung.as_mut() {
            s.dirty = true;
            self.sys.speichern_um = Some(tx.clock() + SPEICHER_VERZUG);
            tx.wake_after_key(WAKE_SPEICHERN, Duration::from_secs_f64(SPEICHER_VERZUG));
        }
    }

    pub fn speichern_jetzt(&mut self) {
        self.sys.speichern_um = None;
        let Some(s) = self.sitzung.as_mut() else { return };
        if !s.dirty {
            return;
        }
        match s.tresor.verschluesseln(&s.daten) {
            Ok(bytes) => {
                if let Some(sp) = &self.sys.speicher {
                    sp.schreiben(bytes);
                }
                s.dirty = false;
            }
            Err(e) => self.sys.fehler = Some(e),
        }
    }

    pub fn melden(&mut self, text: impl Into<String>, tx: &mut Tx) {
        self.toast(text.into(), false, tx);
    }

    pub fn fehler(&mut self, text: impl Into<String>, tx: &mut Tx) {
        self.toast(text.into(), true, tx);
    }

    fn toast(&mut self, text: String, fehler: bool, tx: &mut Tx) {
        let dauer = if fehler { 6.0 } else { 3.0 };
        self.sys.toast = Some(Toast { text, bis: tx.clock() + dauer, fehler });
        tx.wake_after_key(WAKE_TOAST, Duration::from_secs_f64(dauer + 0.05));
    }

    /// Läuft zu Beginn jedes Frames: fälliges Speichern, abgelaufene Meldungen, Auto-Sperre.
    pub fn poll(&mut self, uhr: f64, tx: &mut Tx) -> bool {
        self.sys.uhr = uhr;
        let mut geaendert = false;
        if self.sys.speichern_um.is_some_and(|t| uhr >= t) {
            self.speichern_jetzt();
        }
        if let Some(sp) = &self.sys.speicher
            && let Some(f) = sp.fehler()
            && self.sys.toast.as_ref().is_none_or(|t| t.text != f)
        {
            self.fehler(f, tx);
            geaendert = true;
        }
        if self.sys.toast.as_ref().is_some_and(|t| uhr >= t.bis) {
            self.sys.toast = None;
            geaendert = true;
        }
        if self.offen()
            && let Some(d) = self.daten()
        {
            let grenze = f64::from(d.einstellungen.sperre_minuten.max(1)) * 60.0;
            if uhr - self.sys.aktiv >= grenze {
                self.sperren(tx);
                self.melden("Automatisch gesperrt", tx);
                geaendert = true;
            }
        }
        geaendert
    }

    // ----- Einrichten, Entsperren, Sperren --------------------------------------------------

    pub fn einrichten(&mut self, tx: &mut Tx) {
        if self.sys.beschaeftigt {
            return;
        }
        let pw = self.f.passwort.text.clone();
        if pw.chars().count() < 8 {
            self.sys.fehler = Some("Das Passwort braucht mindestens 8 Zeichen.".into());
            return;
        }
        if pw != self.f.passwort2.text {
            self.sys.fehler = Some("Die beiden Passwörter stimmen nicht überein.".into());
            return;
        }
        self.sys.fehler = None;
        self.sys.beschaeftigt = true;
        let pfade = self.sys.pfade.clone();
        let arbeit = move || -> Result<(Tresor, Daten, String), String> {
            let (tresor, schluessel) = Tresor::neu(&pw)?;
            let daten = Daten::neu(heute());
            let bytes = tresor.verschluesseln(&daten)?;
            store::atomar_schreiben(&pfade.datei(), &bytes).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
            Ok((tresor, daten, schluessel))
        };
        self.im_hintergrund(tx, arbeit, |s, ergebnis, tx| {
            s.sys.beschaeftigt = false;
            match ergebnis {
                Ok((tresor, daten, schluessel)) => {
                    leeren(&mut s.f.passwort);
                    leeren(&mut s.f.passwort2);
                    s.sitzung = Some(Box::new(Sitzung { tresor, daten, dirty: false }));
                    s.phase = Phase::Schluessel(schluessel);
                    s.aktivitaet(tx);
                }
                Err(e) => s.sys.fehler = Some(e),
            }
        });
    }

    pub fn schluessel_bestaetigt(&mut self, tx: &mut Tx) {
        self.phase = Phase::Offen;
        self.ui.screen = Screen::Klassen;
        self.ui.neue_klasse = true;
        self.aktivitaet(tx);
        self.update_automatisch(tx);
        tx.focus_when_shown("klassenname", false);
    }

    pub fn entsperren(&mut self, tx: &mut Tx) {
        if self.sys.beschaeftigt {
            return;
        }
        let wiederherstellung = self.ui.wiederherstellen;
        let geheim = if wiederherstellung { self.f.wiederherstellung.text.clone() } else { self.f.passwort.text.clone() };
        if geheim.trim().is_empty() {
            return;
        }
        self.sys.fehler = None;
        self.sys.beschaeftigt = true;
        let datei = self.sys.pfade.datei();
        let arbeit = move || -> Result<(Tresor, Daten), String> {
            let bytes = std::fs::read(&datei).map_err(|e| format!("Datei nicht lesbar: {e}"))?;
            let zugang = if wiederherstellung { Zugang::Wiederherstellung(&geheim) } else { Zugang::Passwort(&geheim) };
            store::oeffnen(&bytes, zugang).map_err(|e| match e {
                OeffnenFehler::Falsch if wiederherstellung => "Der Wiederherstellungsschlüssel ist falsch.".into(),
                OeffnenFehler::Falsch => "Das Passwort ist falsch.".into(),
                e => e.to_string(),
            })
        };
        self.im_hintergrund(tx, arbeit, move |s, ergebnis, tx| {
            s.sys.beschaeftigt = false;
            match ergebnis {
                Ok((tresor, daten)) => {
                    leeren(&mut s.f.passwort);
                    leeren(&mut s.f.wiederherstellung);
                    s.sitzung = Some(Box::new(Sitzung { tresor, daten, dirty: false }));
                    s.phase = Phase::Offen;
                    s.ui.wiederherstellen = false;
                    s.kurs_pruefen();
                    s.cursor_auf_start();
                    s.aktivitaet(tx);
                    s.update_automatisch(tx);
                    if wiederherstellung {
                        s.ui.overlay = Overlay::NeuesPasswort;
                        tx.focus_when_shown("pw-neu", false);
                    }
                }
                Err(e) => {
                    s.sys.fehler = Some(e);
                    tx.focus_when_shown(if wiederherstellung { "wiederherstellung" } else { "passwort" }, false);
                }
            }
        });
    }

    /// Führt `arbeit` (Argon2, Dateizugriff) abseits des UI-Threads aus und liefert das Ergebnis
    /// über den AppHandle zurück; ohne Handle (Tests) läuft sie direkt.
    fn im_hintergrund<T: Send + 'static>(
        &mut self,
        tx: &mut Tx,
        arbeit: impl FnOnce() -> T + Send + 'static,
        fertig: impl FnOnce(&mut App, T, &mut Tx) + Send + 'static,
    ) {
        match self.sys.handle.clone() {
            Some(handle) => {
                std::thread::spawn(move || {
                    let ergebnis = arbeit();
                    handle.update(move |s, tx| fertig(s, ergebnis, tx));
                });
            }
            None => {
                let ergebnis = arbeit();
                fertig(self, ergebnis, tx);
            }
        }
    }

    pub fn sperren(&mut self, tx: &mut Tx) {
        if !self.offen() {
            return;
        }
        self.speichern_jetzt();
        if let Some(sp) = &self.sys.speicher {
            sp.warten();
        }
        self.sitzung = None;
        self.f = Felder::default();
        self.ui.overlay = Overlay::Keins;
        self.ui.undo.clear();
        self.ui.notiz_offen = false;
        self.phase = Phase::Gesperrt;
        self.sys.fehler = None;
        tx.instant();
        tx.focus_when_shown("passwort", false);
    }

    pub fn beenden(&mut self) {
        self.speichern_jetzt();
        if let Some(sp) = &self.sys.speicher {
            sp.warten();
        }
    }

    pub fn passwort_setzen(&mut self, tx: &mut Tx) {
        let pw = self.f.passwort.text.clone();
        if pw.chars().count() < 8 {
            self.ui.einstellungen_fehler = Some("Das Passwort braucht mindestens 8 Zeichen.".into());
            return;
        }
        if pw != self.f.passwort2.text {
            self.ui.einstellungen_fehler = Some("Die beiden Passwörter stimmen nicht überein.".into());
            return;
        }
        let Some(s) = self.sitzung.as_mut() else { return };
        match s.tresor.passwort_aendern(&pw) {
            Ok(()) => {
                s.dirty = true;
                leeren(&mut self.f.passwort);
                leeren(&mut self.f.passwort2);
                self.ui.einstellungen_fehler = None;
                if self.ui.overlay == Overlay::NeuesPasswort {
                    self.ui.overlay = Overlay::Keins;
                }
                self.speichern_jetzt();
                self.melden("Neues Passwort gespeichert", tx);
            }
            Err(e) => self.ui.einstellungen_fehler = Some(e),
        }
    }

    // ----- Kurs und Durchgang ---------------------------------------------------------------

    pub fn kurs_pruefen(&mut self) {
        let Some(d) = self.daten() else { return };
        let gueltig = self.ui.kurs.is_some_and(|k| d.kurs(k).is_some());
        let erster = d.kurse_sortiert().first().map(|k| k.id);
        let hj = d.einstellungen.halbjahr_von(heute());
        if !gueltig {
            self.ui.kurs = erster;
        }
        self.ui.hj = hj;
    }

    pub fn kurs_waehlen(&mut self, kurs: Id, screen: Screen, tx: &mut Tx) {
        if self.ui.kurs != Some(kurs) {
            self.ui.undo.clear();
            self.ui.notiz_offen = false;
        }
        self.ui.kurs = Some(kurs);
        self.ui.screen = screen;
        self.cursor_auf_start();
        tx.instant();
    }

    /// SuS des Kurses in der eingestellten Reihenfolge des Durchgangs.
    pub fn kinder(&self) -> Vec<&Schueler> {
        let Some(d) = self.daten() else { return Vec::new() };
        self.ui.kurs.map(|k| d.durchgang(k)).unwrap_or_default()
    }

    /// SuS des Kurses in fester Reihenfolge für Übersichten.
    pub fn kinder_liste(&self) -> Vec<&Schueler> {
        let Some(d) = self.daten() else { return Vec::new() };
        let sortierung = d.einstellungen.sortierung;
        self.ui.kurs.and_then(|k| d.kurs_klasse(k)).map(|k| k.aktive_nach(sortierung)).unwrap_or_default()
    }

    pub fn sortierung_setzen(&mut self, sortierung: crate::model::Sortierung, tx: &mut Tx) {
        let Some(s) = self.sitzung.as_mut() else { return };
        s.daten.einstellungen.sortierung = sortierung;
        self.cursor_auf_start();
        self.geaendert(tx);
    }

    pub fn offene_stunde(&self) -> Option<&Stunde> {
        let d = self.daten()?;
        d.offene_stunde(self.ui.kurs?)
    }

    /// Startposition für eine neue Stunde: rotiert pro Stunde um ein Viertel der Klasse.
    fn startposition(&self) -> usize {
        let Some(d) = self.daten() else { return 0 };
        let Some(kurs) = self.ui.kurs else { return 0 };
        let n = self.kinder().len();
        if n == 0 || !d.einstellungen.rotation || !d.einstellungen.sortierung.fest() {
            return 0;
        }
        let bisher = d.stunden.iter().filter(|s| s.kurs_id == kurs).count();
        let schritt = n.div_ceil(4).max(1);
        (bisher * schritt) % n
    }

    pub fn cursor_auf_start(&mut self) {
        let start = match self.offene_stunde() {
            Some(st) => st.start,
            None => self.startposition(),
        };
        let n = self.kinder().len();
        self.ui.cursor = if n == 0 { 0 } else { start % n };
        if let Some(i) = self.naechstes_offenes(self.ui.cursor, true) {
            self.ui.cursor = i;
        }
    }

    /// Nächstes Kind ohne Eintrag in der offenen Stunde, zyklisch ab `ab` (einschließlich).
    fn naechstes_offenes(&self, ab: usize, einschliesslich: bool) -> Option<usize> {
        let kinder = self.kinder();
        let n = kinder.len();
        if n == 0 {
            return None;
        }
        let d = self.daten()?;
        let st = self.offene_stunde();
        let erster = if einschliesslich { 0 } else { 1 };
        (erster..n + erster).map(|o| (ab + o) % n).find(|&i| match st {
            Some(st) => d.aktuell(st.id, kinder[i].id).is_none(),
            None => true,
        })
    }

    pub fn aktuelles_kind(&self) -> Option<Id> {
        self.kinder().get(self.ui.cursor).map(|k| k.id)
    }

    fn stunde_sicherstellen(&mut self) -> Option<(Id, bool)> {
        if let Some(st) = self.offene_stunde() {
            return Some((st.id, false));
        }
        let kurs = self.ui.kurs?;
        let start = self.startposition();
        let s = self.sitzung.as_mut()?;
        let id = s.daten.id();
        let jetzt = Local::now();
        s.daten.stunden.push(Stunde { id, kurs_id: kurs, datum: jetzt.date_naive(), beginn: jetzt, abgeschlossen: None, start });
        Some((id, true))
    }

    /// Setzt den Wert für das aktuelle Kind in der offenen Stunde und springt weiter.
    pub fn bewerten(&mut self, wert: Wert, tx: &mut Tx) {
        let Some(kind) = self.aktuelles_kind() else { return };
        let Some((stunde, neu)) = self.stunde_sicherstellen() else { return };
        let cursor = self.ui.cursor;
        let Some(s) = self.sitzung.as_mut() else { return };
        let vorher = s.daten.aktuell(stunde, kind).map(|e| e.wert);
        let notiz = std::mem::take(&mut self.f.notiz.text);
        if let Some(e) = s.daten.eintraege.iter_mut().rev().find(|e| e.stunde_id == stunde && e.schueler_id == kind) {
            e.wert = wert;
            e.erfasst = Local::now();
            if !notiz.trim().is_empty() {
                e.notiz = notiz.trim().to_string();
            }
        } else {
            let id = s.daten.id();
            s.daten.eintraege.push(Eintrag {
                id,
                stunde_id: stunde,
                schueler_id: kind,
                wert,
                notiz: notiz.trim().to_string(),
                erfasst: Local::now(),
                ersetzt: None,
                grund: String::new(),
            });
        }
        leeren(&mut self.f.notiz);
        self.ui.notiz_offen = false;
        self.ui.undo.push(Undo { stunde, schueler: kind, vorher, cursor, stunde_neu: neu });
        if let Some(i) = self.naechstes_offenes(cursor, false) {
            self.ui.cursor = i;
        }
        self.cursor_sichtbar(tx);
        self.geaendert(tx);
    }

    /// Löscht die Eingabe des aktuellen Kindes in der offenen Stunde (rückgängig machbar).
    pub fn eintrag_entfernen(&mut self, tx: &mut Tx) {
        let Some(kind) = self.aktuelles_kind() else { return };
        let Some(stunde) = self.offene_stunde().map(|s| s.id) else { return };
        let cursor = self.ui.cursor;
        let Some(s) = self.sitzung.as_mut() else { return };
        let Some(pos) = s.daten.eintraege.iter().rposition(|e| e.stunde_id == stunde && e.schueler_id == kind) else {
            return;
        };
        let vorher = s.daten.eintraege.remove(pos).wert;
        self.ui.undo.push(Undo { stunde, schueler: kind, vorher: Some(vorher), cursor, stunde_neu: false });
        self.geaendert(tx);
    }

    pub fn ueberspringen(&mut self, tx: &mut Tx) {
        if let Some(i) = self.naechstes_offenes(self.ui.cursor, false) {
            self.ui.cursor = i;
        } else {
            let n = self.kinder().len().max(1);
            self.ui.cursor = (self.ui.cursor + 1) % n;
        }
        self.ui.notiz_offen = false;
        self.cursor_sichtbar(tx);
    }

    pub fn cursor_bewegen(&mut self, delta: isize, tx: &mut Tx) {
        let n = self.kinder().len() as isize;
        if n == 0 {
            return;
        }
        self.ui.cursor = (self.ui.cursor as isize + delta).rem_euclid(n) as usize;
        self.ui.notiz_offen = false;
        self.cursor_sichtbar(tx);
    }

    pub fn cursor_setzen(&mut self, i: usize, tx: &mut Tx) {
        self.ui.cursor = i;
        self.ui.notiz_offen = false;
        tx.instant();
    }

    fn cursor_sichtbar(&self, tx: &mut Tx) {
        if let Some(k) = self.aktuelles_kind() {
            tx.scroll_into_view(format!("kind-{k}"));
        }
    }

    /// Nimmt die letzte Eingabe der offenen Stunde zurück.
    pub fn rueckgaengig(&mut self, tx: &mut Tx) {
        let Some(u) = self.ui.undo.pop() else {
            self.melden("Nichts zum Rückgängigmachen", tx);
            return;
        };
        let Some(s) = self.sitzung.as_mut() else { return };
        let offen = s.daten.stunde(u.stunde).is_some_and(|st| st.abgeschlossen.is_none());
        if !offen {
            self.ui.undo.clear();
            return;
        }
        let pos = s.daten.eintraege.iter().rposition(|e| e.stunde_id == u.stunde && e.schueler_id == u.schueler);
        match (u.vorher, pos) {
            (Some(w), Some(i)) => s.daten.eintraege[i].wert = w,
            (None, Some(i)) => {
                s.daten.eintraege.remove(i);
            }
            (Some(w), None) => {
                let id = s.daten.id();
                s.daten.eintraege.push(Eintrag {
                    id,
                    stunde_id: u.stunde,
                    schueler_id: u.schueler,
                    wert: w,
                    notiz: String::new(),
                    erfasst: Local::now(),
                    ersetzt: None,
                    grund: String::new(),
                });
            }
            (None, None) => {}
        }
        if u.stunde_neu && !s.daten.eintraege.iter().any(|e| e.stunde_id == u.stunde) {
            s.daten.stunden.retain(|st| st.id != u.stunde);
        }
        self.ui.cursor = u.cursor;
        self.cursor_sichtbar(tx);
        self.geaendert(tx);
        self.melden("Rückgängig gemacht", tx);
    }

    pub fn notiz_speichern(&mut self, tx: &mut Tx) {
        let Some(kind) = self.aktuelles_kind() else { return };
        let notiz = self.f.notiz.text.trim().to_string();
        let stunde = self.offene_stunde().map(|s| s.id);
        let Some(s) = self.sitzung.as_mut() else { return };
        let eintrag = stunde.and_then(|st| s.daten.eintraege.iter_mut().rev().find(|e| e.stunde_id == st && e.schueler_id == kind));
        match eintrag {
            Some(e) => {
                e.notiz = notiz;
                leeren(&mut self.f.notiz);
                self.ui.notiz_offen = false;
                tx.blur();
                self.geaendert(tx);
                self.melden("Notiz gespeichert", tx);
            }
            None => {
                self.ui.notiz_offen = false;
                tx.blur();
                self.melden("Notiz wird mit der nächsten Bewertung gespeichert", tx);
            }
        }
    }

    pub fn abschliessen(&mut self, tx: &mut Tx) {
        let Some(st) = self.offene_stunde().map(|s| s.id) else {
            self.ui.overlay = Overlay::Keins;
            return;
        };
        let Some(s) = self.sitzung.as_mut() else { return };
        if let Some(stunde) = s.daten.stunden.iter_mut().find(|x| x.id == st) {
            stunde.abgeschlossen = Some(Local::now());
        }
        self.ui.undo.clear();
        self.ui.overlay = Overlay::Keins;
        self.ui.notiz_offen = false;
        self.geaendert(tx);
        self.speichern_jetzt();
        self.cursor_auf_start();
        self.melden("Stunde abgeschlossen und gespeichert", tx);
    }

    /// Zählt für die offene Stunde: (bewertet, abwesend, offen).
    pub fn durchgang(&self) -> (usize, usize, usize) {
        let kinder = self.kinder();
        let (Some(d), Some(st)) = (self.daten(), self.offene_stunde()) else { return (0, 0, kinder.len()) };
        let mut z = (0, 0, 0);
        for k in &kinder {
            match d.aktuell(st.id, k.id).map(|e| e.wert) {
                Some(Wert::Punkte(_)) => z.0 += 1,
                Some(Wert::Abwesend) => z.1 += 1,
                _ => z.2 += 1,
            }
        }
        z
    }

    // ----- Korrekturen und Endnoten ---------------------------------------------------------

    /// Öffnet den Korrekturdialog mit Fokus auf der Wertauswahl, damit 1–5/A/Entf sofort wirken.
    pub fn korrektur_oeffnen(&mut self, stunde: Id, schueler: Id, tx: &mut Tx) {
        leeren(&mut self.f.grund);
        self.ui.overlay = Overlay::Korrektur { stunde, schueler, wert: None };
        tx.focus_when_shown("korr-wahl", false);
    }

    pub fn korrektur_speichern(&mut self, tx: &mut Tx) {
        let Overlay::Korrektur { stunde, schueler, wert } = self.ui.overlay.clone() else { return };
        let Some(wert) = wert else {
            self.fehler("Bitte zuerst den neuen Wert wählen (Tasten 1–5, A oder Entf).", tx);
            return;
        };
        let grund = self.f.grund.text.trim().to_string();
        if grund.is_empty() {
            self.fehler("Eine Korrektur braucht einen Grund. Er bleibt im Protokoll sichtbar.", tx);
            return;
        }
        let Some(s) = self.sitzung.as_mut() else { return };
        let ersetzt = s.daten.aktuell(stunde, schueler).map(|e| e.id);
        if ersetzt.is_none() && wert == Wert::Entfernt {
            self.ui.overlay = Overlay::Keins;
            return;
        }
        let id = s.daten.id();
        s.daten.eintraege.push(Eintrag {
            id,
            stunde_id: stunde,
            schueler_id: schueler,
            wert,
            notiz: String::new(),
            erfasst: Local::now(),
            ersetzt,
            grund,
        });
        leeren(&mut self.f.grund);
        self.ui.overlay = Overlay::Keins;
        self.geaendert(tx);
        self.melden(if ersetzt.is_some() { "Korrektur protokolliert" } else { "Nachtrag protokolliert" }, tx);
    }

    pub fn endnote_oeffnen(&mut self, schueler: Id, tx: &mut Tx) {
        let hj = self.ui.hj as u8;
        let (note, vermerk) = self
            .ui
            .kurs
            .and_then(|k| self.daten().and_then(|d| d.endnote(k, schueler, hj)))
            .map(|n| (n.note.clone(), n.vermerk.clone()))
            .unwrap_or_default();
        setzen(&mut self.f.endnote, &note);
        setzen(&mut self.f.vermerk, &vermerk);
        self.ui.overlay = Overlay::Endnote { schueler };
        tx.focus_when_shown("endnote", false);
    }

    pub fn endnote_speichern(&mut self, tx: &mut Tx) {
        let Overlay::Endnote { schueler } = self.ui.overlay else { return };
        let Some(kurs) = self.ui.kurs else { return };
        let note = self.f.endnote.text.trim().to_string();
        if note.is_empty() {
            self.fehler("Bitte eine Note eintragen.", tx);
            return;
        }
        let vermerk = self.f.vermerk.text.trim().to_string();
        let hj = self.ui.hj as u8;
        let Some(s) = self.sitzung.as_mut() else { return };
        let id = s.daten.id();
        s.daten.endnoten.push(Endnote { id, kurs_id: kurs, schueler_id: schueler, halbjahr: hj, note, vermerk, erfasst: Local::now() });
        self.ui.overlay = Overlay::Keins;
        self.geaendert(tx);
        self.melden("Endnote gespeichert", tx);
    }

    // ----- Klassen und Kurse ----------------------------------------------------------------

    pub fn klasse_anlegen(&mut self, tx: &mut Tx) {
        let name = self.f.klassenname.text.trim().to_string();
        if name.is_empty() {
            self.fehler("Bitte einen Klassennamen eingeben, z. B. 7b.", tx);
            tx.focus("klassenname", false);
            return;
        }
        let namen = crate::model::namen_parsen(&self.f.namen.text);
        let Some(s) = self.sitzung.as_mut() else { return };
        if s.daten.klassen.iter().any(|k| k.name.eq_ignore_ascii_case(&name)) {
            self.fehler(format!("Die Klasse {name} gibt es schon."), tx);
            return;
        }
        let id = s.daten.id();
        let schueler = namen
            .into_iter()
            .map(|(vorname, nachname)| Schueler { id: s.daten.id(), vorname, nachname, ausgetreten: false })
            .collect::<Vec<_>>();
        let anzahl = schueler.len();
        s.daten.klassen.push(Klasse { id, name: name.clone(), schueler });
        leeren(&mut self.f.klassenname);
        leeren(&mut self.f.namen);
        self.ui.klasse = Some(id);
        self.ui.neue_klasse = false;
        self.geaendert(tx);
        self.melden(format!("Klasse {name} mit {anzahl} Kindern angelegt. Jetzt ein Fach hinzufügen."), tx);
        tx.focus_when_shown("fach", false);
    }

    pub fn namen_hinzufuegen(&mut self, tx: &mut Tx) {
        let Some(klasse) = self.ui.klasse else { return };
        let namen = crate::model::namen_parsen(&self.f.namen.text);
        if namen.is_empty() {
            self.fehler("Keine Namen erkannt. Eine Zeile pro Kind.", tx);
            return;
        }
        let Some(s) = self.sitzung.as_mut() else { return };
        let mut neu = Vec::new();
        for (vorname, nachname) in namen {
            let doppelt = s.daten.klasse(klasse).is_some_and(|k| {
                k.schueler.iter().any(|x| !x.ausgetreten && x.vorname == vorname && x.nachname == nachname)
            });
            if !doppelt {
                neu.push(Schueler { id: s.daten.id(), vorname, nachname, ausgetreten: false });
            }
        }
        let anzahl = neu.len();
        if let Some(k) = s.daten.klasse_mut(klasse) {
            k.schueler.extend(neu);
        }
        leeren(&mut self.f.namen);
        self.geaendert(tx);
        self.melden(format!("{anzahl} Kinder hinzugefügt"), tx);
    }

    pub fn ausgetreten_umschalten(&mut self, schueler: Id, tx: &mut Tx) {
        let Some(s) = self.sitzung.as_mut() else { return };
        for k in &mut s.daten.klassen {
            if let Some(x) = k.schueler.iter_mut().find(|x| x.id == schueler) {
                x.ausgetreten = !x.ausgetreten;
            }
        }
        self.cursor_auf_start();
        self.geaendert(tx);
    }

    /// Löscht ein Kind endgültig mit allen Bewertungen, Notizen und Endnoten (Art. 17 DSGVO).
    pub fn schueler_loeschen(&mut self, tx: &mut Tx) {
        let Overlay::SchuelerLoeschen { schueler } = self.ui.overlay else { return };
        let Some(s) = self.sitzung.as_mut() else { return };
        let name = s.daten.schueler_name(schueler);
        s.daten.loeschen_schueler(schueler);
        self.ui.overlay = Overlay::Keins;
        self.ui.undo.retain(|u| u.schueler != schueler);
        if self.ui.screen == Screen::Schueler(schueler) {
            self.ui.screen = Screen::Klassen;
        }
        self.cursor_auf_start();
        self.geaendert(tx);
        self.speichern_jetzt();
        self.melden(format!("{name} endgültig gelöscht"), tx);
    }

    pub fn kurs_anlegen(&mut self, tx: &mut Tx) {
        let Some(klasse) = self.ui.klasse else { return };
        let fach = self.f.fach.text.trim().to_string();
        if fach.is_empty() {
            self.fehler("Bitte ein Fach eingeben, z. B. Mathe.", tx);
            return;
        }
        let Some(s) = self.sitzung.as_mut() else { return };
        if s.daten.kurse.iter().any(|k| k.klasse_id == klasse && k.fach.eq_ignore_ascii_case(&fach)) {
            self.fehler(format!("{fach} gibt es in dieser Klasse schon."), tx);
            return;
        }
        let id = s.daten.id();
        let farbe = s.daten.freie_farbe();
        s.daten.kurse.push(Kurs { id, klasse_id: klasse, fach: fach.clone(), farbe });
        let name = s.daten.kurs_name(id);
        leeren(&mut self.f.fach);
        self.ui.kurs = Some(id);
        self.ui.undo.clear();
        self.cursor_auf_start();
        self.geaendert(tx);
        self.melden(format!("Kurs {name} angelegt. Antippen oder Strg+B zum Bewerten."), tx);
    }

    pub fn kurs_loeschen(&mut self, kurs: Id, tx: &mut Tx) {
        let Some(s) = self.sitzung.as_mut() else { return };
        let name = s.daten.kurs_name(kurs);
        s.daten.kurs_loeschen(kurs);
        self.ui.overlay = Overlay::Keins;
        if self.ui.kurs == Some(kurs) {
            self.ui.kurs = None;
            self.ui.undo.clear();
        }
        self.kurs_pruefen();
        self.cursor_auf_start();
        self.geaendert(tx);
        self.melden(format!("Kurs {name} gelöscht"), tx);
    }

    pub fn klasse_loeschen(&mut self, tx: &mut Tx) {
        let Overlay::KlasseLoeschen { klasse } = self.ui.overlay else { return };
        let Some(s) = self.sitzung.as_mut() else { return };
        let Some(name) = s.daten.klasse(klasse).map(|k| k.name.clone()) else { return };
        if self.f.bestaetigung.text.trim() != name {
            self.fehler(format!("Zur Bestätigung bitte genau \"{name}\" eingeben."), tx);
            return;
        }
        s.daten.klasse_loeschen(klasse);
        leeren(&mut self.f.bestaetigung);
        self.ui.overlay = Overlay::Keins;
        self.ui.klasse = None;
        self.ui.undo.clear();
        self.kurs_pruefen();
        self.cursor_auf_start();
        self.geaendert(tx);
        self.speichern_jetzt();
        self.melden(format!("Klasse {name} endgültig gelöscht"), tx);
    }

    // ----- Einstellungen --------------------------------------------------------------------

    pub fn einstellungen_laden(&mut self) {
        let Some(e) = self.daten().map(|d| d.einstellungen.clone()) else { return };
        setzen(&mut self.f.schuljahr, &e.schuljahr);
        let daten = [e.halbjahre[0].start, e.halbjahre[0].ende, e.halbjahre[1].start, e.halbjahre[1].ende];
        for (f, d) in self.f.hj.iter_mut().zip(daten) {
            setzen(f, &crate::model::datum_text(d));
        }
        for (f, g) in self.f.grenzen.iter_mut().zip(e.grenzen) {
            setzen(f, &format!("{g:.2}").replace('.', ","));
        }
        setzen(&mut self.f.min_bewertungen, &e.min_bewertungen.to_string());
        setzen(&mut self.f.sperre, &e.sperre_minuten.to_string());
        self.ui.einstellungen_fehler = None;
    }

    pub fn grenzen_aus_feldern(&self) -> Option<[f32; 5]> {
        let mut g = [0.0f32; 5];
        for (i, f) in self.f.grenzen.iter().enumerate() {
            g[i] = f.text.trim().replace(',', ".").parse().ok()?;
        }
        crate::grading::grenzen_gueltig(&g).then_some(g)
    }

    pub fn einstellungen_uebernehmen(&mut self, tx: &mut Tx) {
        let fehler = |s: &mut App, t: &str| s.ui.einstellungen_fehler = Some(t.to_string());
        let daten: Vec<Option<NaiveDate>> = self.f.hj.iter().map(|f| crate::model::datum_parsen(&f.text)).collect();
        let [Some(a), Some(b), Some(c), Some(d)] = [daten[0], daten[1], daten[2], daten[3]] else {
            return fehler(self, "Bitte alle Halbjahresdaten als TT.MM.JJJJ eingeben.");
        };
        if !(a <= b && b < c && c <= d) {
            return fehler(self, "Die Halbjahre müssen nacheinander liegen.");
        }
        let Some(grenzen) = self.grenzen_aus_feldern() else {
            return fehler(self, "Die Notengrenzen müssen von Note 1 bis 5 fallen und zwischen -2 und +2 liegen.");
        };
        let Ok(min) = self.f.min_bewertungen.text.trim().parse::<u32>() else {
            return fehler(self, "Mindestanzahl: bitte eine ganze Zahl eingeben.");
        };
        let Ok(sperre) = self.f.sperre.text.trim().parse::<u32>() else {
            return fehler(self, "Sperrzeit: bitte Minuten als ganze Zahl eingeben.");
        };
        if !(1..=240).contains(&sperre) {
            return fehler(self, "Die Sperrzeit muss zwischen 1 und 240 Minuten liegen.");
        }
        let schuljahr = self.f.schuljahr.text.trim().to_string();
        let Some(s) = self.sitzung.as_mut() else { return };
        let e = &mut s.daten.einstellungen;
        e.schuljahr = schuljahr;
        e.halbjahre[0].start = a;
        e.halbjahre[0].ende = b;
        e.halbjahre[1].start = c;
        e.halbjahre[1].ende = d;
        e.grenzen = grenzen;
        e.min_bewertungen = min.max(1);
        e.sperre_minuten = sperre;
        self.ui.einstellungen_fehler = None;
        self.kurs_pruefen();
        self.geaendert(tx);
        self.aktivitaet(tx);
        self.melden("Einstellungen übernommen", tx);
    }

    pub fn rotation_umschalten(&mut self, tx: &mut Tx) {
        let Some(s) = self.sitzung.as_mut() else { return };
        s.daten.einstellungen.rotation = !s.daten.einstellungen.rotation;
        self.geaendert(tx);
    }

    // ----- Updates --------------------------------------------------------------------------

    /// Automatische Prüfung nach dem Entsperren, höchstens alle sechs Stunden.
    pub fn update_automatisch(&mut self, tx: &mut Tx) {
        let an = self.daten().is_some_and(|d| d.einstellungen.auto_update);
        let faellig = self.sys.update_geprueft.is_none_or(|t| tx.clock() - t > 6.0 * 3600.0);
        if an && faellig && matches!(self.sys.update, UpdateStatus::Unbekannt | UpdateStatus::Aktuell | UpdateStatus::Fehler(_)) {
            self.update_pruefen(false, tx);
        }
    }

    pub fn update_pruefen(&mut self, manuell: bool, tx: &mut Tx) {
        if matches!(self.sys.update, UpdateStatus::Pruefe | UpdateStatus::Laedt { .. }) {
            return;
        }
        let Some(handle) = self.sys.handle.clone() else {
            if manuell {
                self.sys.update = UpdateStatus::Fehler("Im Demo- und Testmodus nicht verfügbar.".into());
            }
            return;
        };
        self.sys.update = UpdateStatus::Pruefe;
        self.sys.update_geprueft = Some(tx.clock());
        std::thread::spawn(move || {
            let ergebnis = crate::update::pruefen();
            handle.update(move |s, tx| match ergebnis {
                Ok(None) => {
                    s.sys.update = UpdateStatus::Aktuell;
                    if manuell {
                        s.melden(format!("Version {} ist aktuell", crate::update::VERSION), tx);
                    }
                }
                Ok(Some(release)) => {
                    let laden = release.paket.is_some() && s.daten().is_some_and(|d| d.einstellungen.auto_update);
                    s.sys.update = UpdateStatus::Verfuegbar(release);
                    s.sys.update_ausgeblendet = false;
                    if laden {
                        s.update_laden(tx);
                    }
                }
                Err(e) => s.sys.update = if manuell { UpdateStatus::Fehler(e) } else { UpdateStatus::Unbekannt },
            });
        });
    }

    pub fn update_laden(&mut self, tx: &mut Tx) {
        let UpdateStatus::Verfuegbar(release) = self.sys.update.clone() else { return };
        let Some(paket) = release.paket.clone() else {
            tx.open_url(&release.seite).ok();
            return;
        };
        let Some(handle) = self.sys.handle.clone() else { return };
        self.sys.update = UpdateStatus::Laedt { release: release.clone(), geladen: 0, gesamt: paket.groesse };
        std::thread::spawn(move || {
            let melder = handle.clone();
            let ergebnis = crate::update::herunterladen(&paket, |geladen, gesamt| {
                melder.update_if(move |s, _| {
                    if let UpdateStatus::Laedt { geladen: g, gesamt: t, .. } = &mut s.sys.update {
                        *g = geladen;
                        *t = gesamt;
                        return true;
                    }
                    false
                });
            });
            let ergebnis = ergebnis.and_then(|pfad| {
                if crate::update::dieses_system() == crate::update::System::LinuxAppImage {
                    crate::update::appimage_ersetzen(&pfad).map(|p| (p, true))
                } else {
                    Ok((pfad, false))
                }
            });
            handle.update(move |s, tx| match ergebnis {
                Ok((pfad, true)) => {
                    s.sys.update = UpdateStatus::Ersetzt { release, pfad };
                    s.sys.update_ausgeblendet = false;
                }
                Ok((pfad, false)) => {
                    s.sys.update = UpdateStatus::Bereit { release, pfad };
                    s.sys.update_ausgeblendet = false;
                }
                Err(e) => {
                    s.sys.update = UpdateStatus::Fehler(e.clone());
                    s.fehler(e, tx);
                }
            });
        });
    }

    /// Öffnet das heruntergeladene Paket (Setup, DMG, .deb) oder startet das ersetzte AppImage neu.
    pub fn update_installieren(&mut self, tx: &mut Tx) {
        match self.sys.update.clone() {
            UpdateStatus::Bereit { pfad, .. } => {
                self.beenden();
                let ist_exe = pfad.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
                if cfg!(target_os = "windows") && ist_exe {
                    match std::process::Command::new(&pfad).spawn() {
                        Ok(_) => tx.quit(),
                        Err(e) => self.fehler(format!("Installer konnte nicht starten: {e}. Er liegt unter {}", pfad.display()), tx),
                    }
                    return;
                }
                match tx.open_path(&pfad) {
                    Ok(()) if cfg!(target_os = "macos") => {
                        self.melden("Im geöffneten Fenster „Mündliche Noten“ in „Programme“ ziehen und ersetzen, dann neu starten.", tx)
                    }
                    Ok(()) => self.melden("Installation geöffnet. Danach Mündliche Noten neu starten.", tx),
                    Err(e) => self.fehler(format!("Paket konnte nicht geöffnet werden ({e:?}). Es liegt unter {}", pfad.display()), tx),
                }
            }
            UpdateStatus::Ersetzt { pfad, .. } => {
                self.beenden();
                match std::process::Command::new(&pfad).spawn() {
                    Ok(_) => tx.quit(),
                    Err(e) => self.fehler(format!("Neustart fehlgeschlagen: {e}. Bitte manuell neu starten."), tx),
                }
            }
            UpdateStatus::Verfuegbar(_) => self.update_laden(tx),
            _ => {}
        }
    }

    pub fn auto_update_umschalten(&mut self, tx: &mut Tx) {
        let Some(s) = self.sitzung.as_mut() else { return };
        s.daten.einstellungen.auto_update = !s.daten.einstellungen.auto_update;
        self.geaendert(tx);
    }

    /// Ersetzt die Datendatei durch eine importierte Sicherung und sperrt danach.
    pub fn import_ausfuehren(&mut self, tx: &mut Tx) {
        let Overlay::Import { bytes } = std::mem::replace(&mut self.ui.overlay, Overlay::Keins) else { return };
        self.speichern_jetzt();
        if let Some(sp) = &self.sys.speicher {
            sp.warten();
        }
        let pfade = self.sys.pfade.clone();
        let sicherung = pfade.backups().join(format!("vor-import-{}.mnoten", Local::now().format("%Y%m%d-%H%M%S")));
        let ergebnis = std::fs::create_dir_all(pfade.backups())
            .and_then(|()| std::fs::copy(pfade.datei(), &sicherung).map(|_| ()))
            .and_then(|()| store::atomar_schreiben(&pfade.datei(), &bytes));
        match ergebnis {
            Ok(()) => {
                if let Some(s) = self.sitzung.as_mut() {
                    s.dirty = false;
                }
                self.sperren(tx);
                self.melden("Sicherung eingespielt. Bitte mit dem Passwort dieser Sicherung entsperren.", tx);
            }
            Err(e) => self.fehler(format!("Import fehlgeschlagen: {e}"), tx),
        }
    }
}
