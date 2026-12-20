//! Bewertungsblatt als PDF: Einträge, Rechenweg und Umrechnungstabelle zum Ausdrucken oder Weitergeben.

use std::fmt::Write as _;

use crate::grading::{self, auswerten};
use crate::model::{Daten, Id, datum_text};

const BREITE: f32 = 595.0;
const HOEHE: f32 = 842.0;
const RAND: f32 = 50.0;

/// Ein minimaler PDF-Schreiber für Text, Linien und Flächen (A4, Helvetica, WinAnsi).
struct Pdf {
    seiten: Vec<String>,
    inhalt: String,
    y: f32,
}

fn winansi(c: char) -> Vec<u8> {
    let u = c as u32;
    match c {
        '€' => vec![0x80],
        '‚' => vec![0x82],
        '„' => vec![0x84],
        '…' => vec![0x85],
        '‘' => vec![0x91],
        '’' => vec![0x92],
        '“' => vec![0x93],
        '”' => vec![0x94],
        '•' => vec![0x95],
        '–' => vec![0x96],
        '—' => vec![0x97],
        '−' => vec![b'-'],
        '→' => b"->".to_vec(),
        '(' | ')' | '\\' => vec![b'\\', u as u8],
        _ if u < 0x20 => vec![b' '],
        _ if u < 0x7f || (0xa0..=0xff).contains(&u) => vec![u as u8],
        _ => vec![b'?'],
    }
}

fn kodieren(s: &str) -> Vec<u8> {
    s.chars().flat_map(winansi).collect()
}

impl Pdf {
    fn neu() -> Pdf {
        Pdf { seiten: Vec::new(), inhalt: String::new(), y: HOEHE - RAND }
    }

    fn text(&mut self, x: f32, y: f32, groesse: f32, fett: bool, s: &str) {
        let font = if fett { "F2" } else { "F1" };
        let roh: String = kodieren(s).into_iter().map(char::from).collect();
        writeln!(self.inhalt, "BT /{font} {groesse} Tf {x:.1} {y:.1} Td ({roh}) Tj ET").ok();
    }

    fn linie(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, staerke: f32) {
        writeln!(self.inhalt, "{staerke} w {x1:.1} {y1:.1} m {x2:.1} {y2:.1} l S").ok();
    }

    fn flaeche(&mut self, x: f32, y: f32, w: f32, h: f32, grau: f32) {
        writeln!(self.inhalt, "{grau} g {x:.1} {y:.1} {w:.1} {h:.1} re f 0 g").ok();
    }

    fn platz(&mut self, h: f32) {
        if self.y - h < RAND + 20.0 {
            self.neue_seite();
        }
    }

    fn neue_seite(&mut self) {
        self.seiten.push(std::mem::take(&mut self.inhalt));
        self.y = HOEHE - RAND;
    }

    /// Schreibt umbrochenen Text ab der aktuellen Zeile und rückt `y` weiter.
    fn absatz(&mut self, x: f32, breite: f32, groesse: f32, fett: bool, s: &str) {
        for zeile in umbrechen(s, breite, groesse) {
            self.platz(groesse * 1.4);
            self.text(x, self.y, groesse, fett, &zeile);
            self.y -= groesse * 1.4;
        }
    }

    fn bytes(mut self) -> Vec<u8> {
        if !self.inhalt.is_empty() || self.seiten.is_empty() {
            self.neue_seite();
        }
        let n = self.seiten.len();
        let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut offsets = Vec::new();
        let mut obj = |out: &mut Vec<u8>, inhalt: &[u8]| {
            offsets.push(out.len());
            let nr = offsets.len();
            out.extend_from_slice(format!("{nr} 0 obj\n").as_bytes());
            out.extend_from_slice(inhalt);
            out.extend_from_slice(b"\nendobj\n");
        };
        obj(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
        let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + i * 2)).collect();
        obj(&mut out, format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).as_bytes());
        obj(&mut out, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>");
        obj(&mut out, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>");
        for (i, seite) in self.seiten.iter().enumerate() {
            let fuss = format!(
                "BT /F1 8 Tf {RAND} 28 Td (Seite {} von {n} - erstellt mit Muendliche Noten) Tj ET\n",
                i + 1
            );
            let strom: Vec<u8> = seite.chars().map(|c| c as u32 as u8).chain(fuss.bytes()).collect();
            obj(
                &mut out,
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {BREITE} {HOEHE}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                    6 + i * 2
                )
                .as_bytes(),
            );
            let mut s = format!("<< /Length {} >>\nstream\n", strom.len()).into_bytes();
            s.extend_from_slice(&strom);
            s.extend_from_slice(b"\nendstream");
            obj(&mut out, &s);
        }
        let xref = out.len();
        let mut x = format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1);
        for o in &offsets {
            writeln!(x, "{o:010} 00000 n ").ok();
        }
        write!(x, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).ok();
        out.extend_from_slice(x.as_bytes());
        out
    }
}

fn umbrechen(s: &str, breite: f32, groesse: f32) -> Vec<String> {
    let max = ((breite / (groesse * 0.5)) as usize).max(10);
    let mut zeilen = Vec::new();
    let mut z = String::new();
    for wort in s.split_whitespace() {
        if !z.is_empty() && z.chars().count() + 1 + wort.chars().count() > max {
            zeilen.push(std::mem::take(&mut z));
        }
        if !z.is_empty() {
            z.push(' ');
        }
        z.push_str(wort);
    }
    if !z.is_empty() || zeilen.is_empty() {
        zeilen.push(z);
    }
    zeilen
}

/// Das Bewertungsblatt eines Kindes in einem Kurs für ein Halbjahr.
pub fn schuelerblatt(daten: &Daten, kurs_id: Id, schueler_id: Id, hj: usize) -> Vec<u8> {
    let e = &daten.einstellungen;
    let zeitraum = e.zeitraum(hj);
    let index = daten.index(kurs_id);
    let a = auswerten(&index, schueler_id, Some(zeitraum));
    let mut pdf = Pdf::neu();
    let breite = BREITE - 2.0 * RAND;

    pdf.text(RAND, pdf.y, 9.0, false, &format!("Schuljahr {} - {}", e.schuljahr, e.halbjahre[hj.min(1)].name));
    pdf.y -= 26.0;
    pdf.text(RAND, pdf.y, 22.0, true, &daten.schueler_name(schueler_id));
    pdf.y -= 20.0;
    pdf.text(RAND, pdf.y, 12.0, false, &format!("Mündliche Mitarbeit in {}", daten.kurs_name(kurs_id)));
    pdf.y -= 14.0;
    pdf.text(
        RAND,
        pdf.y,
        9.0,
        false,
        &format!(
            "Zeitraum {} bis {} - erstellt am {}",
            datum_text(zeitraum.0),
            datum_text(zeitraum.1),
            chrono::Local::now().format("%d.%m.%Y %H:%M")
        ),
    );
    pdf.y -= 22.0;

    let schnitt = a.schnitt().map_or("-".into(), |s| format!("{s:+.2}").replace('.', ","));
    let vorschlag = a.vorschlag(&e.grenzen, e.min_bewertungen).map_or("noch keiner".into(), |n| n.to_string());
    let karten = [
        ("Bewertungen", a.n.to_string()),
        ("Punkteschnitt", schnitt),
        ("Notenvorschlag", vorschlag),
        ("Abwesend", a.abwesend.to_string()),
    ];
    let kw = breite / 4.0;
    pdf.flaeche(RAND, pdf.y - 44.0, breite, 50.0, 0.95);
    for (i, (titel, wert)) in karten.iter().enumerate() {
        let x = RAND + kw * i as f32 + 10.0;
        pdf.text(x, pdf.y - 8.0, 8.0, false, titel);
        pdf.text(x, pdf.y - 32.0, 18.0, true, wert);
    }
    pdf.y -= 66.0;
    if let Some(n) = daten.endnote(kurs_id, schueler_id, hj as u8) {
        let vermerk = if n.vermerk.is_empty() { String::new() } else { format!(" - Vermerk: {}", n.vermerk) };
        pdf.absatz(RAND, breite, 11.0, true, &format!("Festgelegte Endnote: {}{vermerk}", n.note));
        pdf.y -= 6.0;
    }

    pdf.absatz(RAND, breite, 12.0, true, "So wird gerechnet");
    for z in grading::rechenweg(&a, &e.grenzen, e.min_bewertungen) {
        pdf.absatz(RAND + 8.0, breite - 8.0, 10.0, false, &format!("• {z}"));
    }
    pdf.y -= 8.0;
    pdf.absatz(RAND, breite, 12.0, true, "Umrechnungstabelle (für alle Kinder gleich)");
    for (note, bereich) in grading::tabelle(&e.grenzen) {
        pdf.platz(14.0);
        pdf.text(RAND + 8.0, pdf.y, 10.0, true, &format!("Note {note}"));
        pdf.text(RAND + 70.0, pdf.y, 10.0, false, &bereich);
        pdf.y -= 14.0;
    }
    pdf.absatz(
        RAND + 8.0,
        breite - 8.0,
        9.0,
        false,
        "Skala je Stunde: -2 Schlecht, -1 Eher schwach, 0 Neutral, +1 Eher gut, +2 Gut. Abwesenheit und Stunden ohne Bewertung zählen nicht. Tendenzen (+/-) ergeben sich aus dem oberen bzw. unteren Drittel des Bereichs.",
    );
    pdf.y -= 10.0;

    pdf.absatz(RAND, breite, 12.0, true, "Alle Einträge");
    pdf.platz(20.0);
    let spalten = [RAND, RAND + 80.0, RAND + 190.0];
    pdf.text(spalten[0], pdf.y, 9.0, true, "Datum");
    pdf.text(spalten[1], pdf.y, 9.0, true, "Bewertung");
    pdf.text(spalten[2], pdf.y, 9.0, true, "Notiz / Verlauf");
    pdf.y -= 5.0;
    pdf.linie(RAND, pdf.y, RAND + breite, pdf.y, 0.6);
    pdf.y -= 12.0;
    let mut irgendwas = false;
    for st in index.stunden_im(zeitraum.0, zeitraum.1) {
        let verlauf = daten.verlauf(st.id, schueler_id);
        let Some(letzter) = verlauf.last() else { continue };
        irgendwas = true;
        pdf.platz(14.0);
        pdf.text(spalten[0], pdf.y, 9.5, false, &datum_text(st.datum));
        pdf.text(spalten[1], pdf.y, 9.5, true, &letzter.wert.lang());
        let mut notiz = letzter.notiz.clone();
        if verlauf.len() > 1 {
            let alt: Vec<String> = verlauf[..verlauf.len() - 1].iter().map(|e| e.wert.kurz()).collect();
            let grund = if letzter.grund.is_empty() { String::new() } else { format!(", Grund: {}", letzter.grund) };
            if !notiz.is_empty() {
                notiz.push_str(" - ");
            }
            notiz.push_str(&format!(
                "korrigiert am {} (vorher {}{grund})",
                letzter.erfasst.format("%d.%m.%Y"),
                alt.join(" → ")
            ));
        }
        let zeilen = umbrechen(&notiz, breite - 190.0, 9.0);
        for (i, z) in zeilen.iter().enumerate() {
            if i > 0 {
                pdf.y -= 12.0;
                pdf.platz(12.0);
            }
            pdf.text(spalten[2], pdf.y, 9.0, false, z);
        }
        pdf.y -= 14.0;
    }
    if !irgendwas {
        pdf.absatz(RAND, breite, 10.0, false, "Keine Einträge in diesem Zeitraum.");
    }
    pdf.bytes()
}

/// Ein Blatt mit dem Wiederherstellungsschlüssel zum Ausdrucken und sicheren Aufbewahren.
pub fn schluesselblatt(schluessel: &str) -> Vec<u8> {
    let mut pdf = Pdf::neu();
    let breite = BREITE - 2.0 * RAND;
    pdf.text(RAND, pdf.y, 22.0, true, "Mündliche Noten");
    pdf.y -= 26.0;
    pdf.text(RAND, pdf.y, 14.0, false, "Wiederherstellungsschlüssel");
    pdf.y -= 40.0;
    pdf.flaeche(RAND, pdf.y - 14.0, breite, 40.0, 0.93);
    pdf.text(RAND + 14.0, pdf.y, 16.0, true, schluessel);
    pdf.y -= 50.0;
    pdf.absatz(
        RAND,
        breite,
        10.5,
        false,
        "Mit diesem Schlüssel lassen sich die verschlüsselten Daten öffnen, falls das Passwort vergessen wurde. Bewahre dieses Blatt getrennt vom Rechner an einem sicheren Ort auf (z. B. im Ordner mit den Zeugnisunterlagen). Wer diesen Schlüssel und die Datendatei hat, kann alle Bewertungen lesen.",
    );
    pdf.y -= 8.0;
    pdf.absatz(RAND, breite, 10.0, false, &format!("Erstellt am {}", chrono::Local::now().format("%d.%m.%Y %H:%M")));
    pdf.bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_ist_gueltig_und_kodiert_umlaute() {
        let mut p = Pdf::neu();
        p.text(50.0, 700.0, 12.0, true, "Größe (Übung) – 5 €");
        let b = p.bytes();
        assert!(b.starts_with(b"%PDF-1.4"));
        assert!(b.ends_with(b"%%EOF\n"));
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains("/Count 1"));
        assert!(b.windows(4).any(|w| w == [b'G', b'r', 0xf6, 0xdf]));
        assert!(s.contains("\\(") && s.contains("\\)"));
    }

    #[test]
    fn schuelerblatt_aus_beispieldaten() {
        let d = crate::demo::daten();
        let kurs = d.kurse_sortiert()[0].id;
        let kind = d.kurs_klasse(kurs).unwrap().aktive()[0].id;
        let hj = d.einstellungen.halbjahr_von(crate::app::heute());
        let pdf = schuelerblatt(&d, kurs, kind, hj);
        assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
        let s = String::from_utf8_lossy(&pdf);
        assert!(s.contains("Anna Albrecht"));
        assert!(s.contains("Umrechnungstabelle"));
        if let Ok(ziel) = std::env::var("MN_PDF_OUT") {
            std::fs::write(ziel, &pdf).unwrap();
        }
    }

    #[test]
    fn umbruch() {
        let z = umbrechen("eins zwei drei vier fünf sechs sieben acht neun zehn", 60.0, 10.0);
        assert!(z.len() > 1);
        assert!(z.iter().all(|l| l.chars().count() <= 12));
    }
}
