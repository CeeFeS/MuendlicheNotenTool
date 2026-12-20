//! Einrichten, Wiederherstellungsschlüssel und Sperrbildschirm.

use rune::{El, Key, KeyEvent, Tx, col, el, icon, row, text};

use super::icons;
use super::theme::{self as t};
use super::widgets::{self, Art, knopf};
use crate::app::{App, leeren};

fn rahmen(inhalt: El) -> El {
    el().key("sperre-rahmen")
        .w_full()
        .h_full()
        .center()
        .child(
            col().key("sperre-karte")
                .w(440.0)
                .padding(32.0)
                .gap(t::S4)
                .fill(t::papier())
                .border(t::RAHMEN, t::tinte())
                .border_layout()
                .child(
                    row().items_end()
                        .gap(t::S2)
                        .child(text("Mündliche").font(t::TITEL.lh(40.0)).color(t::tinte()))
                        .child(text("Noten").font(t::TITEL_HAND.lh(40.0)).color(t::tinte())),
                )
                .child(inhalt),
        )
}

fn bei_enter(f: fn(&mut App, &mut Tx)) -> impl Fn(&mut App, &KeyEvent, &mut Tx) -> bool {
    move |s, ev, tx| {
        if ev.key == Key::Enter {
            f(s, tx);
            return true;
        }
        false
    }
}

pub fn einrichten(s: &App) -> El {
    let mut c = col()
        .gap(t::S3)
        .child(widgets::hinweis(
            &icons::SCHILD,
            "Alle Namen und Bewertungen bleiben auf diesem Rechner und werden mit deinem Passwort verschlüsselt. Es gibt keinen Server und kein Konto.",
            t::tinte(),
        ))
        .child(widgets::feld("passwort", Some("Neues Passwort (mind. 8 Zeichen)"), &s.f.passwort, |s| &mut s.f.passwort, "Passwort").on_key_preview(bei_enter(|_, tx| tx.focus("passwort2", false))))
        .child(widgets::feld("passwort2", Some("Passwort wiederholen"), &s.f.passwort2, |s| &mut s.f.passwort2, "Passwort wiederholen").on_key_preview(bei_enter(App::einrichten)))
        .child(widgets::fehlerzeile(&s.sys.fehler));
    let label = if s.sys.beschaeftigt { "Wird eingerichtet …" } else { "Einrichten" };
    c = c.child(knopf("einrichten", label, Some(&icons::SCHLOSS), Art::Primaer, Some("Enter")).self_end().on_press(|s: &mut App, tx: &mut Tx| s.einrichten(tx)));
    rahmen(c)
}

pub fn schluessel(_s: &App, schluessel: &str) -> El {
    let k = schluessel.to_string();
    let k_druck = k.clone();
    let c = col()
        .gap(t::S3)
        .child(text("Dein Wiederherstellungsschlüssel").font(t::ABSCHNITT).color(t::tinte()))
        .child(
            text("Wenn du dein Passwort vergisst, kommst du nur mit diesem Schlüssel wieder an deine Daten. Er wird nur jetzt angezeigt. Drucke ihn aus oder schreibe ihn auf und bewahre ihn getrennt vom Rechner auf.")
                .font(t::TEXT)
                .color(t::tinte())
                .wrap(),
        )
        .child(
            el().key("schluessel-anzeige")
                .w_full()
                .padding(14.0)
                .fill(t::gelb_weich())
                .border(t::RAHMEN, t::tinte())
                .child(text(k.clone()).font(t::ZAHL_KLEIN.lh(22.0)).color(t::tinte()).wrap().selectable(true)),
        )
        .child(
            row().gap(t::S2)
                .flex_wrap()
                .child(knopf("schluessel-drucken", "Drucken", Some(&icons::DRUCKER), Art::Normal, None).on_press(move |s: &mut App, tx: &mut Tx| {
                    let pdf = crate::report::schluesselblatt(&k_druck);
                    match rune::PrintJob::pdf(pdf).print() {
                        Ok(o) if o.is_unsupported() => s.fehler("Drucken ist hier nicht verfügbar. Bitte den Schlüssel abschreiben.", tx),
                        Ok(_) => {}
                        Err(e) => s.fehler(format!("Drucken fehlgeschlagen: {e}"), tx),
                    }
                }))
                .child(knopf("schluessel-kopieren", "Kopieren", Some(&icons::EINFUEGEN), Art::Normal, None).on_press(move |s: &mut App, tx: &mut Tx| {
                    tx.copy_secret(k.clone(), std::time::Duration::from_secs(60));
                    s.melden("Kopiert. Die Zwischenablage wird nach 60 Sekunden geleert.", tx);
                })),
        )
        .child(
            knopf("schluessel-ok", "Ich habe den Schlüssel sicher notiert", Some(&icons::HAKEN), Art::Primaer, None)
                .self_end()
                .on_press(|s: &mut App, tx: &mut Tx| s.schluessel_bestaetigt(tx)),
        );
    rahmen(c)
}

pub fn gesperrt(s: &App) -> El {
    let mut c = col().gap(t::S3);
    if s.ui.wiederherstellen {
        c = c
            .child(text("Mit dem Wiederherstellungsschlüssel entsperren. Danach vergibst du ein neues Passwort.").font(t::TEXT).color(t::tinte()).wrap())
            .child(
                widgets::feld("wiederherstellung", Some("Wiederherstellungsschlüssel"), &s.f.wiederherstellung, |s| &mut s.f.wiederherstellung, "XXXX-XXXX-XXXX-…")
                    .on_key_preview(bei_enter(App::entsperren)),
            );
    } else {
        c = c.child(widgets::feld("passwort", Some("Passwort"), &s.f.passwort, |s| &mut s.f.passwort, "Passwort").on_key_preview(bei_enter(App::entsperren)));
    }
    c = c.child(widgets::fehlerzeile(&s.sys.fehler));
    let label = if s.sys.beschaeftigt { "Wird geöffnet …" } else { "Entsperren" };
    let wechsel = if s.ui.wiederherstellen { "Zurück zum Passwort" } else { "Passwort vergessen?" };
    c = c.child(
        row().items_center()
            .justify_between()
            .child(
                text(wechsel)
                    .key("wechsel")
                    .font(t::KLEIN)
                    .color(t::tinte_weich())
                    .role("link")
                    .focusable(true)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(|s: &mut App, tx: &mut Tx| {
                        s.ui.wiederherstellen = !s.ui.wiederherstellen;
                        s.sys.fehler = None;
                        leeren(&mut s.f.passwort);
                        leeren(&mut s.f.wiederherstellung);
                        tx.focus_when_shown(if s.ui.wiederherstellen { "wiederherstellung" } else { "passwort" }, false);
                    }),
            )
            .child(knopf("entsperren", label, Some(&icons::SCHLOSS), Art::Primaer, Some("Enter")).on_press(|s: &mut App, tx: &mut Tx| s.entsperren(tx))),
    );
    c = c.child(
        row().gap(t::S2)
            .items_center()
            .mt(6.0)
            .child(icon(&icons::SCHILD, 13.0).color(t::tinte_leise()))
            .child(
                text(format!("Version {} · Daten: {}", crate::update::VERSION, s.sys.pfade.datei().display()))
                    .font(t::WINZIG)
                    .color(t::tinte_leise())
                    .wrap()
                    .shrink(),
            ),
    );
    rahmen(c)
}
