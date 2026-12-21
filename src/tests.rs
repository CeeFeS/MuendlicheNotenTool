//! Headless-Tests: echte Tastatureingaben durch die App, ohne Fenster.

use rune::{App as RuneApp, Env, Key, KeyEvent, Mods, Runtime};

use crate::app::{App, Overlay, Phase, Screen, setzen};
use crate::model::Wert;
use crate::store::Pfade;

fn laufzeit(app: App) -> Runtime<App> {
    let mut rt = RuneApp::new(super::spec())
        .with_state(app)
        .on_key_capture(crate::ui::tasten)
        .headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt
}

fn taste(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(1.0 / 60.0);
}

fn tippe(rt: &mut Runtime<App>, s: &str) {
    taste(rt, Key::Text(s.into()), Mods::NONE);
}

fn wert(app: &App, index: usize) -> Option<Wert> {
    let kind = app.kinder()[index].id;
    let st = app.offene_stunde()?.id;
    app.daten()?.aktuell(st, kind).map(|e| e.wert)
}

#[test]
fn durchgang_per_tastatur() {
    let mut rt = laufzeit(crate::demo::zustand());
    assert_eq!(rt.state.ui.cursor, 9);

    tippe(&mut rt, "5");
    assert_eq!(wert(&rt.state, 9), Some(Wert::Punkte(2)));
    assert_eq!(rt.state.ui.cursor, 10, "springt automatisch weiter");

    tippe(&mut rt, "a");
    assert_eq!(wert(&rt.state, 10), Some(Wert::Abwesend));

    tippe(&mut rt, " ");
    assert_eq!(rt.state.ui.cursor, 12, "Leertaste überspringt ohne Wertung");
    assert_eq!(wert(&rt.state, 11), None);

    tippe(&mut rt, "1");
    assert_eq!(wert(&rt.state, 12), Some(Wert::Punkte(-2)));

    taste(&mut rt, Key::Command('z'), Mods::CMD);
    assert_eq!(wert(&rt.state, 12), None, "Strg+Z nimmt die letzte Eingabe zurück");
    assert_eq!(rt.state.ui.cursor, 12);

    taste(&mut rt, Key::Up, Mods::NONE);
    assert_eq!(rt.state.ui.cursor, 11);
    tippe(&mut rt, "3");
    assert_eq!(wert(&rt.state, 11), Some(Wert::Punkte(0)));

    taste(&mut rt, Key::Enter, Mods::NONE);
    assert_eq!(rt.state.ui.overlay, Overlay::Abschluss);
    taste(&mut rt, Key::Enter, Mods::NONE);
    assert_eq!(rt.state.ui.overlay, Overlay::Keins);
    assert!(rt.state.offene_stunde().is_none(), "Stunde ist abgeschlossen");
    assert!(rt.state.ui.undo.is_empty());

    tippe(&mut rt, "4");
    let st = rt.state.offene_stunde().expect("neue Stunde beginnt mit der ersten Taste");
    assert_ne!(st.start, 0, "Startposition rotiert");
}

#[test]
fn rueckgaengig_stellt_geloeschte_eingabe_wieder_her() {
    let mut rt = laufzeit(crate::demo::zustand());
    taste(&mut rt, Key::Up, Mods::NONE);
    let vorher = wert(&rt.state, 8);
    assert!(vorher.is_some());
    taste(&mut rt, Key::Delete, Mods::NONE);
    assert_eq!(wert(&rt.state, 8), None);
    taste(&mut rt, Key::Command('z'), Mods::CMD);
    assert_eq!(wert(&rt.state, 8), vorher);
}

#[test]
fn korrektur_wird_protokolliert_und_braucht_einen_grund() {
    let mut rt = laufzeit(crate::demo::zustand());
    let kind = rt.state.kinder()[3].id;
    let stunde = rt.state.daten().unwrap().stunden.iter().find(|s| s.abgeschlossen.is_some() && s.kurs_id == rt.state.ui.kurs.unwrap()).unwrap().id;
    let alt = rt.state.daten().unwrap().aktuell(stunde, kind).map(|e| (e.id, e.wert));
    rt.update(move |s, tx| {
        s.ui.screen = Screen::Schueler(kind);
        s.korrektur_oeffnen(stunde, kind, tx);
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    tippe(&mut rt, "1");
    assert!(matches!(rt.state.ui.overlay, Overlay::Korrektur { wert: Some(Wert::Punkte(-2)), .. }));

    let anzahl = rt.state.daten().unwrap().eintraege.len();
    rt.update(|s, tx| s.korrektur_speichern(tx));
    assert_eq!(rt.state.daten().unwrap().eintraege.len(), anzahl, "ohne Grund keine Korrektur");

    rt.update(|s, tx| {
        setzen(&mut s.f.grund, "Kind verwechselt");
        s.korrektur_speichern(tx);
    });
    let d = rt.state.daten().unwrap();
    let neu = d.aktuell(stunde, kind).unwrap();
    assert_eq!(neu.wert, Wert::Punkte(-2));
    assert_eq!(neu.grund, "Kind verwechselt");
    assert_eq!(neu.ersetzt, alt.map(|(id, _)| id));
    assert_eq!(d.verlauf(stunde, kind).len(), if alt.is_some() { 2 } else { 1 }, "alter Wert bleibt erhalten");
}

#[test]
fn schnellsuche_oeffnet_schuelerblatt() {
    let mut rt = laufzeit(crate::demo::zustand());
    taste(&mut rt, Key::Command('k'), Mods::CMD);
    assert_eq!(rt.state.ui.overlay, Overlay::Suche);
    rt.update(|s, _| setzen(&mut s.f.suche, "klara"));
    rt.frame(1.0 / 60.0);
    taste(&mut rt, Key::Enter, Mods::NONE);
    let klara = rt.state.daten().unwrap().klassen[0].schueler.iter().find(|k| k.vorname == "Klara").unwrap().id;
    assert_eq!(rt.state.ui.screen, Screen::Schueler(klara));
    assert_eq!(rt.state.ui.overlay, Overlay::Keins);
}

fn tippe_text(rt: &mut Runtime<App>, s: &str) {
    for ch in s.chars() {
        tippe(rt, &ch.to_string());
    }
}

#[test]
fn enter_im_fokussierten_feld_legt_fach_an() {
    let mut app = crate::demo::zustand();
    app.ui.screen = Screen::Klassen;
    app.ui.klasse = app.daten().and_then(|d| d.klassen.first().map(|k| k.id));
    let mut rt = laufzeit(app);
    rt.update(|_, tx| tx.focus("fach", false));
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    tippe_text(&mut rt, "Kunst 2");
    assert_eq!(rt.state.f.fach.text, "Kunst 2", "Ziffern landen im Feld, nicht in der Bewertung");
    let vorher = rt.state.daten().unwrap().kurse.len();
    taste(&mut rt, Key::Enter, Mods::NONE);
    let d = rt.state.daten().unwrap();
    assert_eq!(d.kurse.len(), vorher + 1);
    assert!(d.kurse.iter().any(|k| k.fach == "Kunst 2"));
}

#[test]
fn schueler_endgueltig_loeschen_entfernt_alle_daten() {
    let mut rt = laufzeit(crate::demo::zustand());
    let kind = rt.state.kinder()[0].id;
    assert!(rt.state.daten().unwrap().eintraege.iter().any(|e| e.schueler_id == kind));
    rt.update(move |s, tx| {
        s.ui.overlay = Overlay::SchuelerLoeschen { schueler: kind };
        s.schueler_loeschen(tx);
    });
    let d = rt.state.daten().unwrap();
    assert!(d.schueler(kind).is_none());
    assert!(!d.eintraege.iter().any(|e| e.schueler_id == kind));
    assert!(!d.endnoten.iter().any(|n| n.schueler_id == kind));
    assert_eq!(rt.state.ui.overlay, Overlay::Keins);
}

fn namen(app: &App) -> Vec<String> {
    app.kinder().iter().map(|k| k.name()).collect()
}

#[test]
fn feste_reihenfolgen() {
    use crate::model::Sortierung;
    let mut rt = laufzeit(crate::demo::zustand());
    rt.update(|s, tx| s.sortierung_setzen(Sortierung::Vorname, tx));
    let n = namen(&rt.state);
    let mut sortiert = n.clone();
    sortiert.sort_by_key(|s| s.to_lowercase());
    assert_eq!(n, sortiert, "nach Vorname sortiert");

    rt.update(|s, tx| {
        let klasse = s.daten().unwrap().kurs_klasse(s.ui.kurs.unwrap()).unwrap().id;
        if let Some(k) = s.sitzung.as_mut().unwrap().daten.klasse_mut(klasse) {
            k.schueler.reverse();
        }
        s.sortierung_setzen(Sortierung::Import, tx);
    });
    assert_eq!(namen(&rt.state).first().map(String::as_str), Some("Zoe Zimmermann"), "Reihenfolge wie in der Liste");
    assert_eq!(rt.state.kinder_liste().first().map(|k| k.name()).as_deref(), Some("Zoe Zimmermann"));
}

#[test]
fn zufall_ist_je_stunde_stabil_und_wechselt_danach() {
    use crate::model::Sortierung;
    let mut rt = laufzeit(crate::demo::zustand());
    rt.update(|s, tx| s.sortierung_setzen(Sortierung::Zufall, tx));
    let vorher = namen(&rt.state);
    let mut alphabetisch = vorher.clone();
    alphabetisch.sort();
    assert_ne!(vorher, alphabetisch, "gemischt");
    assert_eq!(rt.state.ui.cursor, 0, "Zufall beginnt oben");
    let erster = vorher[0].clone();
    tippe(&mut rt, "4");
    assert_eq!(namen(&rt.state), vorher, "während der Stunde unverändert");
    let kind = rt.state.kinder().iter().find(|k| k.name() == erster).map(|k| k.id).unwrap();
    let st = rt.state.offene_stunde().unwrap().id;
    assert_eq!(rt.state.daten().unwrap().aktuell(st, kind).map(|e| e.wert), Some(Wert::Punkte(1)), "bewertet wird, wer oben steht");
    taste(&mut rt, Key::Enter, Mods::NONE);
    taste(&mut rt, Key::Enter, Mods::NONE);
    assert!(rt.state.offene_stunde().is_none());
    assert_ne!(namen(&rt.state), vorher, "nächste Stunde neu gemischt");
}

#[test]
fn wenigste_bewertungen_zuerst() {
    use crate::model::Sortierung;
    let mut rt = laufzeit(crate::demo::zustand());
    rt.update(|s, tx| s.sortierung_setzen(Sortierung::WenigsteZuerst, tx));
    let reihenfolge = namen(&rt.state);
    assert_eq!(reihenfolge[0], "Quirin Quast", "Quirin hat in den Beispieldaten die wenigsten Bewertungen");
    tippe(&mut rt, "5");
    tippe(&mut rt, "5");
    assert_eq!(namen(&rt.state), reihenfolge, "die laufende Stunde verschiebt niemanden");
}

#[test]
fn kurs_wechsel_mit_strg_ziffer() {
    let mut rt = laufzeit(crate::demo::zustand());
    let zweiter = rt.state.daten().unwrap().kurse_sortiert()[1].id;
    taste(&mut rt, Key::Command('2'), Mods::CMD);
    assert_eq!(rt.state.ui.kurs, Some(zweiter));
    assert_eq!(rt.state.ui.screen, Screen::Bewerten);
}

#[test]
fn einrichten_speichern_sperren_entsperren() {
    let ordner = std::env::temp_dir().join(format!("mn-ablauf-{}", std::process::id()));
    std::fs::remove_dir_all(&ordner).ok();
    let pfade = Pfade { ordner: ordner.clone() };
    let mut rt = laufzeit(App::neu(pfade.clone(), None));
    assert!(matches!(rt.state.phase, Phase::Einrichten));

    rt.update(|s, tx| {
        setzen(&mut s.f.passwort, "kurz");
        setzen(&mut s.f.passwort2, "kurz");
        s.einrichten(tx);
    });
    assert!(rt.state.sys.fehler.is_some(), "zu kurzes Passwort wird abgelehnt");

    rt.update(|s, tx| {
        setzen(&mut s.f.passwort, "geheim-123");
        setzen(&mut s.f.passwort2, "geheim-123");
        s.einrichten(tx);
    });
    let Phase::Schluessel(schluessel) = &rt.state.phase else { panic!("Schlüssel wird angezeigt") };
    let schluessel = schluessel.clone();
    assert!(pfade.existiert());

    rt.update(|s, tx| {
        s.schluessel_bestaetigt(tx);
        setzen(&mut s.f.klassenname, "5c");
        setzen(&mut s.f.namen, "Albers, Jan\nBirk, Lena\nCosta, Rui");
        s.klasse_anlegen(tx);
        setzen(&mut s.f.fach, "Englisch");
        s.kurs_anlegen(tx);
    });
    assert_eq!(rt.state.kinder().len(), 3);
    taste(&mut rt, Key::Command('b'), Mods::CMD);
    tippe(&mut rt, "4");
    taste(&mut rt, Key::Command('l'), Mods::CMD);
    assert!(matches!(rt.state.phase, Phase::Gesperrt));
    assert!(rt.state.sitzung.is_none(), "Daten sind aus dem Speicher entfernt");

    rt.update(|s, tx| {
        setzen(&mut s.f.passwort, "falsch-123");
        s.entsperren(tx);
    });
    assert_eq!(rt.state.sys.fehler.as_deref(), Some("Das Passwort ist falsch."));

    rt.update(|_, tx| tx.focus("passwort", false));
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    tippe_text(&mut rt, "geheim-123");
    taste(&mut rt, Key::Enter, Mods::NONE);
    assert!(rt.state.offen(), "Passwort tippen und Enter entsperrt");
    let d = rt.state.daten().unwrap();
    assert_eq!(d.klassen[0].name, "5c");
    assert_eq!(d.eintraege.len(), 1, "die Bewertung vor dem Sperren ist gespeichert");

    rt.update(|s, tx| s.sperren(tx));
    rt.update(move |s, tx| {
        s.ui.wiederherstellen = true;
        setzen(&mut s.f.wiederherstellung, &schluessel.to_lowercase());
        s.entsperren(tx);
    });
    assert!(rt.state.offen());
    assert_eq!(rt.state.ui.overlay, Overlay::NeuesPasswort, "nach Wiederherstellung ist ein neues Passwort Pflicht");
    std::fs::remove_dir_all(&ordner).ok();
}

#[test]
fn sperrt_automatisch_nach_inaktivitaet() {
    let mut rt = laufzeit(crate::demo::zustand());
    rt.update(|s, tx| s.aktivitaet(tx));
    let grenze = f64::from(rt.state.daten().unwrap().einstellungen.sperre_minuten) * 60.0;
    rt.update(move |s, tx| {
        let jetzt = s.sys.aktiv + grenze - 5.0;
        s.poll(jetzt, tx);
    });
    assert!(rt.state.offen(), "kurz vor der Grenze noch offen");
    rt.update(move |s, tx| {
        let spaeter = s.sys.aktiv + grenze + 1.0;
        s.poll(spaeter, tx);
    });
    assert!(matches!(rt.state.phase, Phase::Gesperrt));
}
