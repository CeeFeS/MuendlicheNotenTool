# Mündliche Noten

**Mündliche Mitarbeit schnell, fair und nachvollziehbar festhalten – direkt nach der Stunde, in unter einer Minute pro Klasse.**

Mündliche Noten ist ein kleines Programm für Lehrkräfte. Nach jeder Stunde gehst du mit der Tastatur einmal durch deine Klasse und vergibst pro Kind eine Einschätzung von **−2 (schlecht) bis +2 (gut)**. Daraus berechnet das Programm einen transparenten Notenvorschlag, den du jedem Kind und jeder Mutter erklären kannst.

- Läuft auf **Windows, Mac und Linux**, ohne Internet, ohne Konto, ohne Server
- Alle Daten bleiben **verschlüsselt auf deinem Rechner**
- Kostenlos und quelloffen

![Bewerten nach der Stunde](docs/bilder/bewerten.png)

---

## Herunterladen

Lade die passende Datei für deinen Rechner herunter:

| Dein Rechner | Datei |
| --- | --- |
| **Windows** 10 / 11 | [Installationsprogramm (.exe)](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-windows-x86_64-setup.exe) |
| **Mac** mit Apple-Chip (M1, M2, M3, M4) | [Mac-Version (.dmg)](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-macos-aarch64.dmg) |
| **Mac** mit Intel-Prozessor (ältere Geräte) | [Mac-Version Intel (.dmg)](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-macos-x86_64.dmg) |
| **Linux** (alle Distributionen) | [AppImage](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-linux-x86_64.AppImage) |
| **Linux** (Ubuntu, Debian, Mint) | [Paket (.deb)](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-linux-x86_64.deb) |

Ohne Installationsrechte unter Windows (z. B. auf einem Dienstgerät): [Portable Version (.zip)](https://github.com/CeeFeS/MuendlicheNotenTool/releases/latest/download/muendliche-noten-windows-x86_64.zip) – entpacken und `muendliche-noten.exe` starten.

Welcher Mac? Klicke oben links auf das Apfel-Symbol → **Über diesen Mac**. Steht dort „Chip Apple M…“, nimm die Apple-Chip-Version, steht dort „Prozessor Intel“, die Intel-Version.

Alle Versionen und Änderungen: [Releases](https://github.com/CeeFeS/MuendlicheNotenTool/releases)

---

## Installieren

### Windows

1. Die heruntergeladene `.exe` doppelklicken.
2. Windows zeigt eventuell **„Der Computer wurde durch Windows geschützt“**. Das liegt daran, dass das Programm (noch) nicht kostenpflichtig signiert ist. Klicke auf **Weitere Informationen** → **Trotzdem ausführen**.
3. Danach findest du „Mündliche Noten“ im Startmenü.

### Mac

1. Die `.dmg`-Datei doppelklicken.
2. Das Symbol **Mündliche Noten** in den Ordner **Programme** ziehen.
3. Beim ersten Start meldet macOS, dass die App von einem „nicht verifizierten Entwickler“ stammt. Öffne dann **Systemeinstellungen → Datenschutz & Sicherheit**, scrolle nach unten und klicke bei „Mündliche Noten“ auf **Dennoch öffnen**. Das ist nur einmal nötig.

### Linux

- **AppImage:** Rechtsklick → Eigenschaften → „Als Programm ausführen“ erlauben (oder `chmod +x muendliche-noten-linux-x86_64.AppImage`), dann doppelklicken.
- **.deb:** Doppelklicken und in der Softwareverwaltung installieren, oder `sudo apt install ./muendliche-noten-linux-x86_64.deb`.

---

## Erste Schritte

1. **Passwort festlegen.** Beim ersten Start vergibst du ein Passwort (mindestens 8 Zeichen). Damit werden alle Daten verschlüsselt.
2. **Wiederherstellungsschlüssel aufbewahren.** Danach zeigt das Programm einmalig einen Schlüssel wie `7K2M-…`. **Drucke ihn aus oder schreibe ihn ab** und lege ihn zu deinen Unterlagen. Ohne Passwort und ohne diesen Schlüssel kommt niemand – auch du nicht – mehr an die Daten.
3. **Klasse anlegen.** Klassenname eingeben (z. B. `7b`) und die Namensliste einfügen – einfach aus Excel, WebUntis oder der Schulverwaltung kopieren und auf **Aus Zwischenablage einfügen** klicken. Erkannt werden „Nachname, Vorname“ und „Vorname Nachname“, eine Zeile pro Kind. Eine CSV-Datei geht auch.
4. **Fach hinzufügen.** Zum Beispiel `Mathe`. Unterrichtest du die Klasse in mehreren Fächern, legst du einfach mehrere Fächer an – die Namensliste wird geteilt.

Fertig. Ab jetzt reicht nach jeder Stunde der Durchgang unten.

---

## Nach der Stunde bewerten

Öffne den Kurs (in der linken Leiste oder mit **Strg+1**, **Strg+2** …). Das erste Kind ist markiert.

| Taste | Bedeutung |
| --- | --- |
| **1** | Schlecht (−2) |
| **2** | Eher schwach (−1) |
| **3** | Neutral (0) |
| **4** | Eher gut (+1) |
| **5** | Gut (+2) |
| **A** | Abwesend – zählt nicht |
| **Leertaste** | Überspringen – keine Wertung in dieser Stunde |
| **↑ ↓** | Anderes Kind wählen |
| **N** | Kurze Notiz zum Kind (z. B. „Referat“) |
| **Entf** | Eingabe des Kindes löschen |
| **Strg+Z** | Letzte Eingabe rückgängig |
| **Enter** | Stunde abschließen |

Nach jeder Taste springt die Markierung automatisch zum nächsten Kind. Gespeichert wird sofort, einen Speichern-Knopf gibt es nicht. Mit der Maus geht natürlich alles auch.

Beim **Abschließen** siehst du eine kurze Zusammenfassung: wie viele Kinder bewertet, abwesend oder ohne Wertung sind. Bis dahin kannst du alles frei ändern.

Weitere Kürzel überall im Programm:

| Taste | Bedeutung |
| --- | --- |
| **Strg+K** | Kind oder Kurs suchen |
| **Strg+B** / **Strg+U** | Bewerten / Übersicht |
| **Strg+L** | Sofort sperren (z. B. wenn Schüler an den Rechner kommen) |
| **?** | Alle Tastenkürzel anzeigen |

Auf dem Mac gilt **⌘** statt **Strg**.

---

## Übersicht und Notenvorschlag

![Übersicht eines Kurses](docs/bilder/uebersicht.png)

Die **Übersicht** zeigt pro Kurs alle Kinder und alle Stunden des Halbjahres als farbiges Raster – rot für schwache, grün für gute Mitarbeit, grau für abwesend. Rechts stehen Anzahl, Punkteschnitt und Notenvorschlag.

Darunter weisen **Fairness-Hinweise** auf Kinder hin, die auffällig selten bewertet wurden oder lange nicht dran waren – damit niemand untergeht.

### So wird die Note berechnet

Die Rechnung ist für alle Kinder gleich und steht auf jedem Schülerblatt:

1. Alle Bewertungen des Halbjahres werden zusammengezählt und durch ihre Anzahl geteilt (**Punkteschnitt** zwischen −2 und +2).
2. **Abwesenheit und Stunden ohne Wertung zählen nicht** – sie werden nicht als 0 gewertet.
3. Der Schnitt wird nach dieser Tabelle in eine Note umgerechnet:

| Punkteschnitt | Note |
| --- | --- |
| +1,50 bis +2,00 | 1 |
| +0,75 bis unter +1,50 | 2 |
| 0,00 bis unter +0,75 | 3 |
| −0,75 bis unter 0,00 | 4 |
| −1,50 bis unter −0,75 | 5 |
| unter −1,50 | 6 |

Liegt der Schnitt im oberen Drittel eines Bereichs, gibt es ein **+**, im unteren Drittel ein **−** (z. B. „2+“).

Ein Vorschlag erscheint erst ab **5 Bewertungen**, damit keine Note auf zu dünner Grundlage entsteht. Tabelle und Mindestanzahl kannst du unter **Einstellungen** anpassen.

Der Vorschlag ist ein **Vorschlag**: Die Endnote legst du selbst fest – auf Wunsch mit einem Vermerk, warum du abweichst.

---

## Wenn ein Kind nachfragt

![Schülerblatt](docs/bilder/schueler.png)

Klicke in der Übersicht auf das Kind (oder **Strg+K** und Namen tippen). Das **Schülerblatt** zeigt:

- jede Stunde mit Datum, Bewertung und Notiz,
- den Rechenweg in ganzen Sätzen („Summe +21 ÷ 15 Bewertungen = 1,40 …“),
- die Umrechnungstabelle.

Mit **Drucken** oder **Als PDF speichern** gibst du das Blatt weiter.

**Korrekturen sind sichtbar.** Nach Stundenende wird keine Bewertung still überschrieben. Willst du etwas ändern (z. B. Kinder verwechselt), klickst du auf **Korrigieren**, wählst den neuen Wert und gibst einen Grund an. Der alte Wert, das Datum und der Grund bleiben im Schülerblatt stehen. So ist jederzeit nachvollziehbar, was wann warum geändert wurde.

---

## Datenschutz und Sicherheit

- **Nur auf deinem Rechner.** Namen und Bewertungen verlassen den Rechner nie. Die einzige Internetverbindung ist die abschaltbare Update-Suche: Sie fragt bei GitHub nach der neuesten Version und lädt sie gegebenenfalls herunter.
- **Verschlüsselt.** Namen und Bewertungen liegen in einer verschlüsselten Datei (XChaCha20-Poly1305, Schlüssel per Argon2id aus deinem Passwort). Ohne Passwort oder Wiederherstellungsschlüssel ist sie nicht lesbar.
- **Automatische Sperre** nach 10 Minuten ohne Eingabe (einstellbar), beim Zuklappen des Laptops und mit **Strg+L**.
- **Automatische Sicherungen:** Bei jeder Änderung wird sofort gespeichert. Zusätzlich hebt das Programm die letzten 10 Stände und eine Sicherung pro Tag auf.
- **Löschen zum Schuljahresende:** Unter **Klassen & Kurse** lässt sich eine Klasse mit allen Bewertungen endgültig löschen.

Wo die Datei liegt, steht unter **Einstellungen → Sicherheit und Sicherung**.

Bitte kläre mit deiner Schulleitung bzw. den Vorgaben deines Bundeslandes, ob die Verarbeitung von Schülerdaten auf deinem Gerät genehmigt werden muss. Die Verschlüsselung erfüllt die übliche Anforderung, personenbezogene Daten auf privaten Geräten verschlüsselt zu speichern.

---

## Neuer Rechner oder Sicherung

1. Auf dem alten Rechner: **Einstellungen → Sicherung exportieren**. Die Datei ist verschlüsselt, du kannst sie also auf einem USB-Stick transportieren.
2. Auf dem neuen Rechner das Programm installieren, ein beliebiges Passwort festlegen und dann **Einstellungen → Sicherung einspielen** wählen.
3. Danach mit dem **Passwort des alten Rechners** entsperren.

---

## Updates

Das Programm sucht nach dem Entsperren selbstständig nach einer neuen Version (höchstens alle sechs Stunden) und lädt sie im Hintergrund herunter. Ist sie bereit, erscheint oben ein gelber Balken:

- **Windows:** **Jetzt installieren** klicken – das Programm schließt sich, der Installer startet. Deine Daten bleiben erhalten.
- **Mac:** **Jetzt installieren** klicken und im geöffneten Fenster „Mündliche Noten“ erneut in **Programme** ziehen (ersetzen).
- **Linux (AppImage):** Das Update wird automatisch eingespielt, **Jetzt neu starten** genügt.

Unter **Einstellungen → Updates** kannst du jederzeit **Nach Updates suchen** oder die automatische Suche abschalten.

---

## Häufige Fragen

**Ich habe mein Passwort vergessen.**
Auf dem Sperrbildschirm auf **Passwort vergessen?** klicken und den Wiederherstellungsschlüssel eingeben. Danach vergibst du ein neues Passwort.

**Was ist der Unterschied zwischen „Abwesend“ und „Überspringen“?**
Beides zählt nicht in die Note. „Abwesend“ wird zusätzlich vermerkt (grau im Raster), „Überspringen“ bedeutet nur, dass du dieses Kind in dieser Stunde nicht eingeschätzt hast.

**Ist es nicht unfair, dass immer dieselben Kinder am Ende der Liste stehen?**
Deshalb beginnt der Durchgang jede Stunde an einer anderen Stelle der Klasse (abschaltbar in den Einstellungen). Die Fairness-Hinweise in der Übersicht zeigen außerdem, wer zu selten bewertet wurde.

**Ein Kind hat die Klasse verlassen.**
Unter **Klassen & Kurse** bei dem Kind auf **ausgetreten** klicken. Es verschwindet aus dem Durchgang, seine Bewertungen bleiben erhalten.

**Mac: „Die App ist beschädigt und kann nicht geöffnet werden“.**
Das ist die macOS-Meldung für nicht signierte Programme aus dem Internet. Öffne das Programm **Terminal** und gib ein:
`xattr -cr "/Applications/Mündliche Noten.app"` – danach startet es normal.

**Kann ich das Programm erst einmal ausprobieren, ohne echte Daten?**
Ja, mit Beispielklassen, die nicht gespeichert werden: Programm mit der Umgebungsvariable `MN_DEMO=1` starten (Linux/Mac: `MN_DEMO=1 muendliche-noten` im Terminal).

**Ich habe einen Fehler gefunden oder einen Wunsch.**
Gern als [Issue auf GitHub](https://github.com/CeeFeS/MuendlicheNotenTool/issues) melden.

---

## Für Entwicklerinnen und Entwickler

Geschrieben in Rust mit dem UI-Framework [Rune](https://github.com/anomalyco/rune).

```bash
# Rust installieren: https://rustup.rs
cargo run                 # starten
MN_DEMO=1 cargo run       # mit Beispieldaten, ohne zu speichern
cargo test                # Tests
```

Ansichten ohne Fenster rendern (Debug-Build):

```bash
target/debug/muendliche-noten --list-scenes
target/debug/muendliche-noten --scene uebersicht --snap uebersicht.png --settle --size 1280x820
```

**Neue Version veröffentlichen:** In `Cargo.toml` die `version` erhöhen, oben in `CHANGELOG.md` einen Abschnitt `## <Version>` ergänzen, committen und auf `main` pushen. Der Workflow [`release.yml`](.github/workflows/release.yml) testet, baut alle Pakete (Windows, macOS Apple Silicon und Intel, Linux) und veröffentlicht sie als GitHub Release. Installierte Programme finden das Update danach von selbst.

Aufbau des Quellcodes:

| Datei | Inhalt |
| --- | --- |
| `src/model.rs` | Datenmodell: Klassen, Kurse, Stunden, Protokoll |
| `src/grading.rs` | Schnitt, Notenvorschlag, Rechenweg, Fairness |
| `src/store.rs` | Verschlüsselung, Speichern, Backups |
| `src/app.rs` | Zustand und alle Aktionen |
| `src/update.rs` | Update-Suche und Download |
| `src/report.rs` | Schülerblatt als PDF |
| `src/ui/` | Oberfläche |

Lizenz: [Apache 2.0](LICENSE). Schriften: Archivo und Caveat unter der SIL Open Font License (`assets/fonts/`).
