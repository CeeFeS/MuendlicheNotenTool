//! Verschlüsselte Datendatei, atomares Schreiben im Hintergrund und rotierende Backups.
//!
//! Aufbau der Datei: `MAGIC`, Länge des Kopfes (u32 LE), Kopf als JSON, Nonce (24 Byte),
//! Chiffretext. Die Daten sind mit einem zufälligen Datenschlüssel (XChaCha20-Poly1305)
//! verschlüsselt; der Kopf ist als zusätzliche Daten authentifiziert. Der Datenschlüssel
//! liegt zweimal verpackt im Kopf: mit dem Passwort und mit dem Wiederherstellungsschlüssel,
//! jeweils über Argon2id abgeleitet.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

use crate::model::Daten;

const MAGIC: &[u8; 8] = b"MNOTEN01";
const DATEI: &str = "daten.mnoten";
const MAX_AUTO_BACKUPS: usize = 10;
const MAX_TAGES_BACKUPS: usize = 60;
const AUTO_BACKUP_ABSTAND: Duration = Duration::from_secs(10 * 60);

#[derive(Clone, Debug)]
pub struct Pfade {
    pub ordner: PathBuf,
}

impl Pfade {
    pub fn standard() -> Pfade {
        if let Ok(dir) = std::env::var("MN_DATEN_DIR")
            && !dir.is_empty()
        {
            return Pfade { ordner: PathBuf::from(dir) };
        }
        let ordner = directories::ProjectDirs::from("de", "MuendlicheNoten", "Muendliche Noten")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("muendliche-noten-daten"));
        Pfade { ordner }
    }

    pub fn datei(&self) -> PathBuf {
        self.ordner.join(DATEI)
    }

    pub fn backups(&self) -> PathBuf {
        self.ordner.join("backups")
    }

    pub fn existiert(&self) -> bool {
        self.datei().is_file()
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Kdf {
    m: u32,
    t: u32,
    p: u32,
}

impl Kdf {
    const STANDARD: Kdf = Kdf { m: 19_456, t: 2, p: 1 };
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Huelle {
    salz: String,
    nonce: String,
    schluessel: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Kopf {
    version: u32,
    kdf: Kdf,
    passwort: Huelle,
    wiederherstellung: Huelle,
}

/// Der entsperrte Zugang: Datenschlüssel plus Kopf. Der Schlüssel wird beim Verwerfen genullt.
pub struct Tresor {
    schluessel: Zeroizing<[u8; 32]>,
    kopf: Kopf,
}

impl std::fmt::Debug for Tresor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tresor { .. }")
    }
}

fn zufall<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("Zufallsquelle des Betriebssystems");
    b
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("Beschädigter Dateikopf".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "Beschädigter Dateikopf".to_string()))
        .collect()
}

fn ableiten(geheim: &[u8], salz: &[u8], kdf: Kdf) -> Result<Zeroizing<[u8; 32]>, String> {
    let params = Params::new(kdf.m, kdf.t, kdf.p, Some(32)).map_err(|e| e.to_string())?;
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(geheim, salz, out.as_mut())
        .map_err(|e| e.to_string())?;
    Ok(out)
}

fn verpacken(datenschluessel: &[u8; 32], geheim: &[u8], kdf: Kdf) -> Result<Huelle, String> {
    let salz: [u8; 16] = zufall();
    let nonce: [u8; 24] = zufall();
    let kek = ableiten(geheim, &salz, kdf)?;
    let ct = XChaCha20Poly1305::new(Key::from_slice(kek.as_ref()))
        .encrypt(XNonce::from_slice(&nonce), datenschluessel.as_slice())
        .map_err(|_| "Verschlüsselung fehlgeschlagen".to_string())?;
    Ok(Huelle { salz: hex(&salz), nonce: hex(&nonce), schluessel: hex(&ct) })
}

fn auspacken(h: &Huelle, geheim: &[u8], kdf: Kdf) -> Result<Zeroizing<[u8; 32]>, String> {
    let kek = ableiten(geheim, &unhex(&h.salz)?, kdf)?;
    let nonce = unhex(&h.nonce)?;
    if nonce.len() != 24 {
        return Err("Beschädigter Dateikopf".into());
    }
    let mut klar = XChaCha20Poly1305::new(Key::from_slice(kek.as_ref()))
        .decrypt(XNonce::from_slice(&nonce), unhex(&h.schluessel)?.as_slice())
        .map_err(|_| "falsch".to_string())?;
    let mut out = Zeroizing::new([0u8; 32]);
    if klar.len() != 32 {
        klar.zeroize();
        return Err("Beschädigter Dateikopf".into());
    }
    out.copy_from_slice(&klar);
    klar.zeroize();
    Ok(out)
}

const BASE32: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Ein neuer Wiederherstellungsschlüssel: 160 Bit, als 8 Vierergruppen geschrieben.
fn neuer_wiederherstellungsschluessel() -> String {
    let b: [u8; 20] = zufall();
    let mut bits: u64 = 0;
    let mut n = 0;
    let mut out = String::new();
    for byte in b {
        bits = (bits << 8) | u64::from(byte);
        n += 8;
        while n >= 5 {
            n -= 5;
            out.push(char::from(BASE32[((bits >> n) & 31) as usize]));
        }
    }
    out.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

/// Vereinheitlicht eine Eingabe des Wiederherstellungsschlüssels (Groß/klein, O/0, I/L/1, Trenner).
pub fn schluessel_normalisieren(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            'U' => 'V',
            c => c,
        })
        .collect()
}

fn kopf_bytes(kopf: &Kopf) -> Vec<u8> {
    serde_json::to_vec(kopf).expect("Kopf serialisierbar")
}

impl Tresor {
    /// Legt einen neuen Tresor an und liefert den einmalig anzuzeigenden Wiederherstellungsschlüssel.
    pub fn neu(passwort: &str) -> Result<(Tresor, String), String> {
        let schluessel = Zeroizing::new(zufall::<32>());
        let wieder = neuer_wiederherstellungsschluessel();
        let kdf = Kdf::STANDARD;
        let kopf = Kopf {
            version: 1,
            kdf,
            passwort: verpacken(&schluessel, passwort.as_bytes(), kdf)?,
            wiederherstellung: verpacken(&schluessel, schluessel_normalisieren(&wieder).as_bytes(), kdf)?,
        };
        Ok((Tresor { schluessel, kopf }, wieder))
    }

    /// Ersetzt das Passwort; der Wiederherstellungsschlüssel bleibt gültig.
    pub fn passwort_aendern(&mut self, neu: &str) -> Result<(), String> {
        self.kopf.passwort = verpacken(&self.schluessel, neu.as_bytes(), self.kopf.kdf)?;
        Ok(())
    }

    pub fn verschluesseln(&self, daten: &Daten) -> Result<Vec<u8>, String> {
        let klar = Zeroizing::new(serde_json::to_vec(daten).map_err(|e| e.to_string())?);
        let kopf = kopf_bytes(&self.kopf);
        let mut aad = MAGIC.to_vec();
        aad.extend_from_slice(&kopf);
        let nonce: [u8; 24] = zufall();
        let ct = XChaCha20Poly1305::new(Key::from_slice(self.schluessel.as_ref()))
            .encrypt(XNonce::from_slice(&nonce), Payload { msg: &klar, aad: &aad })
            .map_err(|_| "Verschlüsselung fehlgeschlagen".to_string())?;
        let mut out = Vec::with_capacity(8 + 4 + kopf.len() + 24 + ct.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(kopf.len() as u32).to_le_bytes());
        out.extend_from_slice(&kopf);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        Ok(out)
    }
}

pub enum Zugang<'a> {
    Passwort(&'a str),
    Wiederherstellung(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
pub enum OeffnenFehler {
    Falsch,
    Beschaedigt(String),
}

impl std::fmt::Display for OeffnenFehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OeffnenFehler::Falsch => f.write_str("Passwort oder Schlüssel ist falsch."),
            OeffnenFehler::Beschaedigt(s) => write!(f, "Die Datei ist beschädigt: {s}"),
        }
    }
}

/// Erkennt eine Datendatei am Dateianfang, ohne sie zu entschlüsseln.
pub fn ist_datendatei(bytes: &[u8]) -> bool {
    bytes.len() > 12 && &bytes[..8] == MAGIC
}

/// Öffnet eine Datendatei mit Passwort oder Wiederherstellungsschlüssel.
pub fn oeffnen(bytes: &[u8], zugang: Zugang<'_>) -> Result<(Tresor, Daten), OeffnenFehler> {
    let kaputt = |s: &str| OeffnenFehler::Beschaedigt(s.to_string());
    if bytes.len() < 12 || &bytes[..8] != MAGIC {
        return Err(kaputt("keine Datei von Mündliche Noten"));
    }
    let len = u32::from_le_bytes(bytes[8..12].try_into().expect("4 Byte")) as usize;
    let rest = &bytes[12..];
    if rest.len() < len + 24 {
        return Err(kaputt("Datei ist abgeschnitten"));
    }
    let kopf_roh = &rest[..len];
    let kopf: Kopf = serde_json::from_slice(kopf_roh).map_err(|_| kaputt("Dateikopf unlesbar"))?;
    let (huelle, geheim) = match zugang {
        Zugang::Passwort(p) => (&kopf.passwort, p.as_bytes().to_vec()),
        Zugang::Wiederherstellung(w) => (&kopf.wiederherstellung, schluessel_normalisieren(w).into_bytes()),
    };
    let geheim = Zeroizing::new(geheim);
    let schluessel = auspacken(huelle, &geheim, kopf.kdf).map_err(|e| {
        if e == "falsch" { OeffnenFehler::Falsch } else { OeffnenFehler::Beschaedigt(e) }
    })?;
    let nonce = &rest[len..len + 24];
    let ct = &rest[len + 24..];
    let mut aad = MAGIC.to_vec();
    aad.extend_from_slice(kopf_roh);
    let klar = Zeroizing::new(
        XChaCha20Poly1305::new(Key::from_slice(schluessel.as_ref()))
            .decrypt(XNonce::from_slice(nonce), Payload { msg: ct, aad: &aad })
            .map_err(|_| kaputt("Inhalt wurde verändert oder ist unvollständig"))?,
    );
    let daten: Daten = serde_json::from_slice(&klar).map_err(|e| kaputt(&format!("Inhalt unlesbar ({e})")))?;
    Ok((Tresor { schluessel, kopf }, daten))
}

/// Schreibt `bytes` atomar: temporäre Datei, auf Platte bringen, umbenennen.
pub fn atomar_schreiben(ziel: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(ordner) = ziel.parent() {
        fs::create_dir_all(ordner)?;
    }
    let tmp = ziel.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, ziel)
}

fn backups_anlegen(pfade: &Pfade, letztes_auto: &mut Option<SystemTime>) -> std::io::Result<()> {
    let datei = pfade.datei();
    if !datei.is_file() {
        return Ok(());
    }
    let ordner = pfade.backups();
    fs::create_dir_all(&ordner)?;
    let jetzt = chrono::Local::now();
    let tag = ordner.join(format!("tag-{}.mnoten", jetzt.format("%Y-%m-%d")));
    if !tag.exists() {
        fs::copy(&datei, &tag)?;
        aufraeumen(&ordner, "tag-", MAX_TAGES_BACKUPS)?;
    }
    let faellig = letztes_auto.is_none_or(|t| t.elapsed().unwrap_or_default() >= AUTO_BACKUP_ABSTAND);
    if faellig {
        fs::copy(&datei, ordner.join(format!("auto-{}.mnoten", jetzt.format("%Y%m%d-%H%M%S"))))?;
        *letztes_auto = Some(SystemTime::now());
        aufraeumen(&ordner, "auto-", MAX_AUTO_BACKUPS)?;
    }
    Ok(())
}

fn aufraeumen(ordner: &Path, praefix: &str, behalten: usize) -> std::io::Result<()> {
    let mut namen: Vec<PathBuf> = fs::read_dir(ordner)?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(praefix)))
        .collect();
    namen.sort();
    if namen.len() > behalten {
        for alt in &namen[..namen.len() - behalten] {
            fs::remove_file(alt)?;
        }
    }
    Ok(())
}

enum Auftrag {
    Schreiben(Vec<u8>),
    Warten(mpsc::Sender<()>),
}

/// Schreibt im Hintergrund, damit der UI-Thread nie auf die Platte wartet.
pub struct Speicherer {
    tx: mpsc::Sender<Auftrag>,
    fehler: Arc<Mutex<Option<String>>>,
}

impl Speicherer {
    pub fn starten(pfade: Pfade) -> Speicherer {
        let (tx, rx) = mpsc::channel::<Auftrag>();
        let fehler = Arc::new(Mutex::new(None));
        let fehler_w = Arc::clone(&fehler);
        std::thread::Builder::new()
            .name("speichern".into())
            .spawn(move || {
                let mut letztes_auto = None;
                while let Ok(auftrag) = rx.recv() {
                    let mut neueste = None;
                    let mut warten = Vec::new();
                    let mut sammeln = |a: Auftrag, neueste: &mut Option<Vec<u8>>| match a {
                        Auftrag::Schreiben(b) => *neueste = Some(b),
                        Auftrag::Warten(w) => warten.push(w),
                    };
                    sammeln(auftrag, &mut neueste);
                    while let Ok(a) = rx.try_recv() {
                        sammeln(a, &mut neueste);
                    }
                    if let Some(bytes) = neueste {
                        let ergebnis = backups_anlegen(&pfade, &mut letztes_auto)
                            .and_then(|()| atomar_schreiben(&pfade.datei(), &bytes));
                        let mut f = fehler_w.lock().unwrap_or_else(|e| e.into_inner());
                        *f = ergebnis.err().map(|e| format!("Speichern fehlgeschlagen: {e}"));
                    }
                    for w in warten {
                        w.send(()).ok();
                    }
                }
            })
            .expect("Speicher-Thread");
        Speicherer { tx, fehler }
    }

    pub fn schreiben(&self, bytes: Vec<u8>) {
        self.tx.send(Auftrag::Schreiben(bytes)).ok();
    }

    /// Wartet, bis alle Aufträge auf der Platte sind (beim Sperren und Beenden).
    pub fn warten(&self) {
        let (tx, rx) = mpsc::channel();
        if self.tx.send(Auftrag::Warten(tx)).is_ok() {
            rx.recv_timeout(Duration::from_secs(10)).ok();
        }
    }

    pub fn fehler(&self) -> Option<String> {
        self.fehler.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn daten() -> Daten {
        let mut d = Daten::neu(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap());
        d.klassen.push(crate::model::Klasse { id: 1, name: "7b".into(), schueler: vec![] });
        d
    }

    #[test]
    fn rundreise_mit_passwort_und_schluessel() {
        let (tresor, wieder) = Tresor::neu("geheim123").unwrap();
        assert_eq!(wieder.len(), 39);
        let bytes = tresor.verschluesseln(&daten()).unwrap();
        let (_, d) = oeffnen(&bytes, Zugang::Passwort("geheim123")).unwrap();
        assert_eq!(d.klassen[0].name, "7b");
        let (_, d) = oeffnen(&bytes, Zugang::Wiederherstellung(&wieder.to_lowercase().replace('-', " "))).unwrap();
        assert_eq!(d.klassen.len(), 1);
    }

    #[test]
    fn falsches_passwort_und_manipulation_werden_erkannt() {
        let (tresor, _) = Tresor::neu("richtig").unwrap();
        let mut bytes = tresor.verschluesseln(&daten()).unwrap();
        assert_eq!(oeffnen(&bytes, Zugang::Passwort("falsch")).unwrap_err(), OeffnenFehler::Falsch);
        let n = bytes.len();
        bytes[n - 3] ^= 1;
        assert!(matches!(oeffnen(&bytes, Zugang::Passwort("richtig")), Err(OeffnenFehler::Beschaedigt(_))));
        assert!(matches!(oeffnen(b"irgendwas", Zugang::Passwort("x")), Err(OeffnenFehler::Beschaedigt(_))));
    }

    #[test]
    fn passwortwechsel_behaelt_den_schluessel() {
        let (mut tresor, wieder) = Tresor::neu("alt").unwrap();
        tresor.passwort_aendern("neu").unwrap();
        let bytes = tresor.verschluesseln(&daten()).unwrap();
        assert_eq!(oeffnen(&bytes, Zugang::Passwort("alt")).unwrap_err(), OeffnenFehler::Falsch);
        assert!(oeffnen(&bytes, Zugang::Passwort("neu")).is_ok());
        assert!(oeffnen(&bytes, Zugang::Wiederherstellung(&wieder)).is_ok());
    }

    #[test]
    fn speicherer_schreibt_atomar_mit_backups() {
        let dir = std::env::temp_dir().join(format!("mn-test-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let pfade = Pfade { ordner: dir.clone() };
        let s = Speicherer::starten(pfade.clone());
        s.schreiben(b"eins".to_vec());
        s.warten();
        s.schreiben(b"zwei".to_vec());
        s.warten();
        assert_eq!(fs::read(pfade.datei()).unwrap(), b"zwei");
        assert!(!pfade.datei().with_extension("tmp").exists());
        let backups: Vec<_> = fs::read_dir(pfade.backups()).unwrap().collect();
        assert!(backups.len() >= 2, "Tages- und Auto-Backup");
        assert!(s.fehler().is_none());
        fs::remove_dir_all(&dir).ok();
    }
}
