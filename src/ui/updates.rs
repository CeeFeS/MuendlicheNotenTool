//! Update-Hinweis oben im Blatt und der Abschnitt "Updates" in den Einstellungen.

use rune::{El, Tx, col, el, icon, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, knopf};
use crate::app::App;
use crate::update::{self, Status};

fn statuszeile(s: &App) -> (String, Option<f32>) {
    match &s.sys.update {
        Status::Unbekannt => ("Noch nicht geprüft.".into(), None),
        Status::Pruefe => ("Suche nach Updates …".into(), None),
        Status::Aktuell => (format!("Version {} ist aktuell.", update::VERSION), None),
        Status::Verfuegbar(r) => match &r.paket {
            Some(p) => (format!("Version {} ist verfügbar ({}).", r.version, update::mb(p.groesse)), None),
            None => (format!("Version {} ist verfügbar. Für dieses System bitte von der Download-Seite laden.", r.version), None),
        },
        Status::Laedt { release, geladen, gesamt } => {
            let anteil = if *gesamt > 0 { *geladen as f32 / *gesamt as f32 } else { 0.0 };
            (format!("Version {} wird geladen: {} von {}", release.version, update::mb(*geladen), update::mb(*gesamt)), Some(anteil))
        }
        Status::Bereit { release, .. } => (format!("Version {} ist heruntergeladen und bereit zur Installation.", release.version), None),
        Status::Ersetzt { release, .. } => (format!("Version {} ist installiert. Ein Neustart aktiviert sie.", release.version), None),
        Status::Fehler(e) => (e.clone(), None),
    }
}

fn aktion(s: &App) -> El {
    match &s.sys.update {
        Status::Verfuegbar(r) if r.paket.is_some() => {
            knopf("update-laden", "Herunterladen", Some(&icons::HERUNTER), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.update_laden(tx))
        }
        Status::Verfuegbar(r) => {
            let seite = r.seite.clone();
            knopf("update-seite", "Download-Seite öffnen", Some(&icons::HERUNTER), Art::Primaer, None).on_press(move |_: &mut App, tx: &mut Tx| {
                tx.open_url(&seite).ok();
            })
        }
        Status::Bereit { .. } => {
            let label = if cfg!(target_os = "windows") { "Jetzt installieren (App schließt sich)" } else { "Jetzt installieren" };
            knopf("update-installieren", label, Some(&icons::HAKEN), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.update_installieren(tx))
        }
        Status::Ersetzt { .. } => {
            knopf("update-neustart", "Jetzt neu starten", Some(&icons::HAKEN), Art::Primaer, None).on_press(|s: &mut App, tx: &mut Tx| s.update_installieren(tx))
        }
        _ => el(),
    }
}

/// Hinweisbalken oben im Blatt, solange ein Update verfügbar, im Download oder bereit ist.
pub fn balken(s: &App) -> El {
    let sichtbar = matches!(s.sys.update, Status::Verfuegbar(_) | Status::Laedt { .. } | Status::Bereit { .. } | Status::Ersetzt { .. });
    if !sichtbar || s.sys.update_ausgeblendet {
        return el();
    }
    let (zeile, anteil) = statuszeile(s);
    let mut mitte = col().grow(1.0).shrink().min_w(0.0).gap(t::S2).child(text(zeile).font(t::TEXT_FETT).color(t::tinte()).truncate());
    if let Some(a) = anteil {
        mitte = mitte.child(widgets::fortschritt(a, 6.0).max_w(360.0));
    }
    row().key("update-balken")
        .w_full()
        .px(20.0)
        .py(10.0)
        .gap(t::S3)
        .items_center()
        .fill(t::gelb_weich())
        .border_sides([0.0, 0.0, 1.2, 0.0], t::tinte())
        .child(icon(&icons::HERUNTER, 18.0).color(t::tinte()))
        .child(mitte)
        .child(aktion(s))
        .child(knopf("update-spaeter", "Später", None, Art::Leise, None).on_press(|s: &mut App, _: &mut Tx| s.sys.update_ausgeblendet = true))
}

/// Abschnitt in den Einstellungen.
pub fn abschnitt(s: &App) -> El {
    let auto = s.daten().is_some_and(|d| d.einstellungen.auto_update);
    let (zeile, anteil) = statuszeile(s);
    let fehler = matches!(s.sys.update, Status::Fehler(_));
    let mut c = widgets::kasten()
        .key("updates")
        .child(widgets::abschnitt("Updates"))
        .child(text(format!("Installierte Version: {}", update::VERSION)).font(t::TEXT).color(t::tinte()))
        .child(widgets::kontrollkaestchen(
            "auto-update",
            auto,
            "Automatisch nach Updates suchen und im Hintergrund herunterladen",
            |s, tx| s.auto_update_umschalten(tx),
        ))
        .child(if fehler { widgets::hinweis(&icons::WARNUNG, &zeile, t::rot()) } else { text(zeile).font(t::TEXT).color(t::tinte_weich()).wrap() });
    if let Some(a) = anteil {
        c = c.child(widgets::fortschritt(a, 6.0).max_w(360.0));
    }
    let notizen = match &s.sys.update {
        Status::Verfuegbar(r) | Status::Laedt { release: r, .. } | Status::Bereit { release: r, .. } | Status::Ersetzt { release: r, .. } => {
            Some(r.notizen.clone())
        }
        _ => None,
    };
    if let Some(n) = notizen.filter(|n| !n.is_empty()) {
        let kurz: String = n.chars().take(900).collect();
        c = c.child(
            col().gap(t::S1)
                .padding(12.0)
                .fill(t::zelle())
                .radius(t::R)
                .child(text("Was ist neu").font(t::KLEIN_FETT).color(t::tinte_weich()))
                .child(text(kurz).font(t::KLEIN).color(t::tinte()).wrap()),
        );
    }
    c.child(
        row().gap(t::S2)
            .flex_wrap()
            .child(knopf("update-suchen", "Nach Updates suchen", Some(&icons::SUCHE), Art::Normal, None).on_press(|s: &mut App, tx: &mut Tx| s.update_pruefen(true, tx)))
            .child(aktion(s))
            .child(knopf("update-alle", "Alle Versionen", None, Art::Leise, None).on_press(|_: &mut App, tx: &mut Tx| {
                tx.open_url(&update::release_seite()).ok();
            })),
    )
}
