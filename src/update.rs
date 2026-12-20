//! Updates über GitHub Releases: neueste Version abfragen, passendes Paket für dieses System
//! wählen, herunterladen und zur Installation öffnen. Ein AppImage ersetzt sich selbst.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

pub const REPO: &str = "CeeFeS/MuendlicheNotenTool";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn release_seite() -> String {
    format!("https://github.com/{REPO}/releases")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paket {
    pub name: String,
    pub url: String,
    pub groesse: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub notizen: String,
    pub seite: String,
    pub paket: Option<Paket>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Unbekannt,
    Pruefe,
    Aktuell,
    Verfuegbar(Release),
    Laedt { release: Release, geladen: u64, gesamt: u64 },
    Bereit { release: Release, pfad: PathBuf },
    /// Das AppImage wurde ersetzt; ein Neustart startet die neue Version.
    Ersetzt { release: Release, pfad: PathBuf },
    Fehler(String),
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

fn version_teile(v: &str) -> (u64, u64, u64) {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let kern = v.split(['-', '+']).next().unwrap_or("");
    let mut it = kern.split('.').map(|t| t.parse::<u64>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

/// Ob `neu` eine höhere Version als `alt` ist (Major.Minor.Patch).
pub fn ist_neuer(neu: &str, alt: &str) -> bool {
    version_teile(neu) > version_teile(alt)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Windows,
    Mac { arm: bool },
    LinuxAppImage,
    LinuxDeb,
    LinuxTar,
}

pub fn dieses_system() -> System {
    if cfg!(target_os = "windows") {
        System::Windows
    } else if cfg!(target_os = "macos") {
        System::Mac { arm: cfg!(target_arch = "aarch64") }
    } else if std::env::var_os("APPIMAGE").is_some() {
        System::LinuxAppImage
    } else if Path::new("/usr/bin/dpkg").exists() {
        System::LinuxDeb
    } else {
        System::LinuxTar
    }
}

/// Wählt das passende Paket: Windows Setup, macOS-DMG der richtigen Architektur, unter Linux
/// AppImage, .deb oder .tar.gz je nach Installationsart.
pub fn paket_waehlen(namen: &[(String, String, u64)], system: System) -> Option<Paket> {
    let endungen: Vec<&str> = match system {
        System::Windows => vec!["-setup.exe", ".msix", "windows-x86_64.zip"],
        System::Mac { arm: true } => vec!["macos-aarch64.dmg", "macos-arm64.dmg", ".dmg"],
        System::Mac { arm: false } => vec!["macos-x86_64.dmg", ".dmg"],
        System::LinuxAppImage => vec![".AppImage"],
        System::LinuxDeb => vec![".deb", ".AppImage"],
        System::LinuxTar => vec!["linux-x86_64.tar.gz", ".AppImage"],
    };
    endungen.iter().find_map(|e| {
        namen.iter().find(|(n, _, _)| n.ends_with(e)).map(|(n, u, g)| Paket { name: n.clone(), url: u.clone(), groesse: *g })
    })
}

fn agent() -> ureq::Agent {
    // aws-lc-rs (der Post-Quanten-Provider) bräuchte cmake und NASM im Windows-Build.
    #[allow(deprecated)]
    rustls::crypto::ring::default_provider().install_default().ok();
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(600)))
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent(format!("MuendlicheNoten/{VERSION}"))
        .build()
        .into()
}

/// Fragt das neueste Release ab. `Ok(None)` heißt: diese Version ist aktuell.
pub fn pruefen() -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let mut antwort = agent()
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => "Es gibt noch keine veröffentlichte Version.".to_string(),
            ureq::Error::StatusCode(403) => "GitHub hat zu viele Anfragen gemeldet. Bitte später erneut versuchen.".to_string(),
            e => format!("Keine Verbindung zum Update-Server ({e})."),
        })?;
    let text = antwort.body_mut().read_to_string().map_err(|e| format!("Antwort nicht lesbar: {e}"))?;
    let rel: GhRelease = serde_json::from_str(&text).map_err(|e| format!("Antwort nicht lesbar: {e}"))?;
    if rel.draft || rel.prerelease || !ist_neuer(&rel.tag_name, VERSION) {
        return Ok(None);
    }
    let namen: Vec<(String, String, u64)> = rel.assets.into_iter().map(|a| (a.name, a.browser_download_url, a.size)).collect();
    Ok(Some(Release {
        version: rel.tag_name.trim_start_matches(['v', 'V']).to_string(),
        notizen: rel.body.unwrap_or_default().trim().to_string(),
        seite: rel.html_url,
        paket: paket_waehlen(&namen, dieses_system()),
    }))
}

fn download_ordner() -> PathBuf {
    directories::UserDirs::new()
        .and_then(|u| u.download_dir().map(Path::to_path_buf))
        .unwrap_or_else(std::env::temp_dir)
}

/// Lädt ein Paket in den Download-Ordner; `fortschritt(geladen, gesamt)` wird laufend gerufen.
pub fn herunterladen(paket: &Paket, mut fortschritt: impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    let antwort = agent().get(&paket.url).call().map_err(|e| format!("Download fehlgeschlagen ({e})."))?;
    let gesamt = antwort
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(paket.groesse);
    let ziel = download_ordner().join(&paket.name);
    let teil = ziel.with_extension("download");
    let mut leser = antwort.into_body().into_with_config().limit(2 * 1024 * 1024 * 1024).reader();
    let mut datei = std::fs::File::create(&teil).map_err(|e| format!("Datei nicht anlegbar: {e}"))?;
    let mut puffer = vec![0u8; 64 * 1024];
    let mut geladen = 0u64;
    let mut gemeldet = 0u64;
    loop {
        let n = leser.read(&mut puffer).map_err(|e| format!("Download abgebrochen ({e})."))?;
        if n == 0 {
            break;
        }
        datei.write_all(&puffer[..n]).map_err(|e| format!("Schreiben fehlgeschlagen: {e}"))?;
        geladen += n as u64;
        if geladen - gemeldet >= 256 * 1024 {
            gemeldet = geladen;
            fortschritt(geladen, gesamt);
        }
    }
    datei.sync_all().map_err(|e| format!("Schreiben fehlgeschlagen: {e}"))?;
    drop(datei);
    if paket.groesse > 0 && geladen != paket.groesse {
        std::fs::remove_file(&teil).ok();
        return Err("Der Download ist unvollständig. Bitte erneut versuchen.".into());
    }
    std::fs::rename(&teil, &ziel).map_err(|e| format!("Datei nicht ablegbar: {e}"))?;
    fortschritt(geladen, gesamt);
    Ok(ziel)
}

/// Ersetzt das laufende AppImage durch das heruntergeladene (gleiches Verzeichnis, atomar).
pub fn appimage_ersetzen(neu: &Path) -> Result<PathBuf, String> {
    let alt = PathBuf::from(std::env::var_os("APPIMAGE").ok_or("Kein AppImage")?);
    let tmp = alt.with_extension("neu");
    std::fs::copy(neu, &tmp).map_err(|e| format!("Kopieren fehlgeschlagen: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, &alt).map_err(|e| format!("Ersetzen fehlgeschlagen: {e}"))?;
    std::fs::remove_file(neu).ok();
    Ok(alt)
}

pub fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0).replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versionen_vergleichen() {
        assert!(ist_neuer("v0.2.0", "0.1.9"));
        assert!(ist_neuer("1.0.0", "0.99.99"));
        assert!(ist_neuer("0.1.10", "0.1.9"));
        assert!(!ist_neuer("v0.1.0", "0.1.0"));
        assert!(!ist_neuer("0.1.0-beta", "0.1.0"));
        assert!(!ist_neuer("0.0.9", "0.1.0"));
    }

    #[test]
    #[ignore = "braucht Internet"]
    fn live_gegen_github() {
        let ergebnis = pruefen();
        println!("{ergebnis:?}");
        assert!(ergebnis.is_ok() || ergebnis.as_ref().is_err_and(|e| e.contains("noch keine")));
    }

    #[test]
    fn passendes_paket() {
        let n = |s: &str| (s.to_string(), format!("https://x/{s}"), 1);
        let alle = vec![
            n("muendliche-noten-windows-x86_64-setup.exe"),
            n("muendliche-noten-windows-x86_64.zip"),
            n("muendliche-noten-windows-x86_64.msix"),
            n("muendliche-noten-macos-aarch64.dmg"),
            n("muendliche-noten-macos-x86_64.dmg"),
            n("muendliche-noten-linux-x86_64.AppImage"),
            n("muendliche-noten-linux-x86_64.deb"),
            n("muendliche-noten-linux-x86_64.tar.gz"),
        ];
        let name = |s| paket_waehlen(&alle, s).map(|p| p.name);
        assert_eq!(name(System::Windows).as_deref(), Some("muendliche-noten-windows-x86_64-setup.exe"));
        assert_eq!(name(System::Mac { arm: true }).as_deref(), Some("muendliche-noten-macos-aarch64.dmg"));
        assert_eq!(name(System::Mac { arm: false }).as_deref(), Some("muendliche-noten-macos-x86_64.dmg"));
        assert_eq!(name(System::LinuxAppImage).as_deref(), Some("muendliche-noten-linux-x86_64.AppImage"));
        assert_eq!(name(System::LinuxDeb).as_deref(), Some("muendliche-noten-linux-x86_64.deb"));
        assert_eq!(name(System::LinuxTar).as_deref(), Some("muendliche-noten-linux-x86_64.tar.gz"));
        assert_eq!(paket_waehlen(&[n("readme.txt")], System::Windows), None);
    }
}
