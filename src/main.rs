#![forbid(unsafe_code)]

mod app;
mod demo;
mod grading;
mod model;
mod report;
mod store;
mod ui;
mod update;

use rune::{App as RuneApp, AppSpec, PowerEvent};

use app::App;
use store::Pfade;

fn spec() -> AppSpec<App> {
    AppSpec::<App> {
        min_size: Some((980.0, 640.0)),
        fonts: ui::theme::FONTS,
        families: (ui::theme::SANS, "ui-monospace"),
        poll: Some(|s, uhr, tx| s.poll(uhr, tx)),
        scenes: demo::SZENEN,
        ..AppSpec::without_init("Mündliche Noten", (1280.0, 820.0), ui::view)
    }
}

/// Doppelklick auf die `setup.exe`: installiert nach `%LOCALAPPDATA%\Programs` und beendet sich.
/// Bei einem normalen Start kehrt der Aufruf sofort zurück.
#[cfg(windows)]
fn windows_installer() {
    rune_update::win_install::cli::run_if_asked_with_product(
        || {
            let mut produkt = rune_update::win_install::ProductSpec::new(
                "Mündliche Noten",
                "de.muendliche-noten.app",
                "muendliche-noten.exe",
                update::VERSION,
            );
            produkt.homepage = format!("https://github.com/{}", update::REPO);
            Some(produkt)
        },
        || Some(Pfade::standard().ordner),
    );
}

fn main() {
    #[cfg(windows)]
    windows_installer();
    rune::set_app_id("de.muendliche-noten.app");
    let app = RuneApp::new(spec());
    let handle = app.handle();
    let zeiger = handle.clone();
    let bereit = handle.clone();
    app.init(move || {
        if demo::aktiv() {
            return demo::zustand();
        }
        App::neu(Pfade::standard(), Some(handle))
    })
    .on_ready(move |_| bereit.update(|s, tx| {
        if !s.offen() {
            tx.focus_when_shown("passwort", false);
        }
    }))
    .on_key_capture(ui::tasten)
    .on_window_pointer(move |_| {
        zeiger.update_if(|s, tx| {
            if s.offen() {
                s.aktivitaet(tx);
            }
            false
        });
    })
    .on_power(|s, ev, tx| {
        if matches!(ev, PowerEvent::WillSleep | PowerEvent::ScreenLocked) {
            s.sperren(tx);
        }
    })
    .on_quit(|s, _| s.beenden())
    .on_close(|s, _| s.beenden())
    .run();
}

#[cfg(test)]
mod tests;
