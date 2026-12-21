# Mündliche Noten

**Mündliche Mitarbeit schnell, fair und nachvollziehbar festhalten – direkt nach der Stunde, in unter einer Minute pro Klasse.**

Mündliche Noten ist ein kleines Programm für Lehrkräfte. Nach jeder Stunde gehst du mit der Tastatur einmal durch deine Lerngruppe und vergibst allen Schülerinnen und Schülern (SuS) eine Einschätzung von **−2 (schlecht) bis +2 (gut)**. Daraus berechnet das Programm einen transparenten Notenvorschlag, den du SuS und Eltern jederzeit erklären kannst.

> **Alles bleibt auf deinem PC.** Namen und Bewertungen werden ausschließlich lokal und verschlüsselt auf deinem Rechner gespeichert – keine Cloud, kein Server, kein Konto, keine Weitergabe an Dritte. Das Programm ist nach den Grundsätzen der **DSGVO** gebaut (Datenschutz durch Technikgestaltung, Art. 25 DSGVO) und damit datenschutzkonform einsetzbar. [Details zu Datenschutz und DSGVO](#datenschutz-und-dsgvo)

- **Datenschutz zuerst:** lokal, verschlüsselt, automatische Sperre, keine Telemetrie
- Läuft auf **Windows, Mac und Linux**, ohne Internet, ohne Konto, ohne Server
- Kostenlos und quelloffen – jede Zeile Code ist öffentlich überprüfbar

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
3. Beim ersten Start meldet macOS, dass die Herkunft der App nicht überprüft werden konnte. Öffne dann **Systemeinstellungen → Datenschutz & Sicherheit**, scrolle nach unten und klicke bei „Mündliche Noten“ auf **Dennoch öffnen**. Das ist nur einmal nötig.

### Linux

- **AppImage:** Rechtsklick → Eigenschaften → „Als Programm ausführen“ erlauben (oder `chmod +x muendliche-noten-linux-x86_64.AppImage`), dann doppelklicken.
- **.deb:** Doppelklicken und in der Softwareverwaltung installieren, oder `sudo apt install ./muendliche-noten-linux-x86_64.deb`.

---

## Erste Schritte

1. **Passwort festlegen.** Beim ersten Start vergibst du ein Passwort (mindestens 8 Zeichen). Damit werden alle Daten verschlüsselt.
2. **Wiederherstellungsschlüssel aufbewahren.** Danach zeigt das Programm einmalig einen Schlüssel wie `7K2M-…`. **Drucke ihn aus oder schreibe ihn ab** und lege ihn zu deinen Unterlagen. Ohne Passwort und ohne diesen Schlüssel kommt niemand – auch du nicht – mehr an die Daten.
3. **Klasse anlegen.** Klassenname eingeben (z. B. `7b`) und die Namensliste einfügen – einfach aus Excel, WebUntis oder der Schulverwaltung kopieren und auf **Aus Zwischenablage einfügen** klicken. Erkannt werden „Nachname, Vorname“ und „Vorname Nachname“, ein Name pro Zeile. Eine CSV-Datei geht auch.
4. **Fach hinzufügen.** Zum Beispiel `Mathe`. Unterrichtest du die Klasse in mehreren Fächern, legst du einfach mehrere Fächer an – die Namensliste wird geteilt.

Fertig. Ab jetzt reicht nach jeder Stunde der Durchgang unten.

---

## Nach der Stunde bewerten

Öffne den Kurs (in der linken Leiste oder mit **Strg+1**, **Strg+2** …). Der erste Name ist markiert.

In welcher **Reihenfolge** die SuS drankommen, stellst du unter **Einstellungen → Fairness und Ablauf** ein:

| Reihenfolge | Wofür |
| --- | --- |
| Alphabetisch nach Nachname | Feste Reihenfolge, leicht zu finden (Standard) |
| Alphabetisch nach Vorname | Feste Reihenfolge nach Rufnamen |
| Wie beim Import | Reihenfolge der eingefügten Liste, z. B. nach Sitzplan |
| Zufällig, jede Stunde neu | Niemand steht immer am Anfang oder Ende |
| Wenigste Bewertungen zuerst | Gleicht die Anzahl der Bewertungen aus |
| Am längsten nicht bewertet zuerst | Holt SuS nach vorn, die lange nicht dran waren |

Die Reihenfolge bleibt während einer Stunde gleich – auch bei den fairnessbasierten Varianten springt beim Bewerten niemand um.

| Taste | Bedeutung |
| --- | --- |
| **1** | Schlecht (−2) |
| **2** | Eher schwach (−1) |
| **3** | Neutral (0) |
| **4** | Eher gut (+1) |
| **5** | Gut (+2) |
| **A** | Abwesend – zählt nicht |
| **Leertaste** | Überspringen – keine Wertung in dieser Stunde |
| **↑ ↓** | Anderen Namen wählen |
| **N** | Kurze Notiz (z. B. „Referat“) |
| **Entf** | Eingabe löschen |
| **Strg+Z** | Letzte Eingabe rückgängig |
| **Enter** | Stunde abschließen |

Nach jeder Taste springt die Markierung automatisch zum nächsten Namen. Gespeichert wird sofort, einen Speichern-Knopf gibt es nicht. Mit der Maus geht natürlich alles auch.

Beim **Abschließen** siehst du eine kurze Zusammenfassung: wie viele SuS bewertet, abwesend oder ohne Wertung sind. Bis dahin kannst du alles frei ändern.

Weitere Kürzel überall im Programm:

| Taste | Bedeutung |
| --- | --- |
| **Strg+K** | Namen oder Kurs suchen |
| **Strg+B** / **Strg+U** | Bewerten / Übersicht |
| **Strg+L** | Sofort sperren (z. B. wenn SuS an den Rechner kommen) |
| **?** | Alle Tastenkürzel anzeigen |

Auf dem Mac gilt **⌘** statt **Strg**.

---

## Übersicht und Notenvorschlag

![Übersicht eines Kurses](docs/bilder/uebersicht.png)

Die **Übersicht** zeigt pro Kurs alle SuS und alle Stunden des Halbjahres als farbiges Raster – rot für schwache, grün für gute Mitarbeit, grau für abwesend. Rechts stehen Anzahl, Punkteschnitt und Notenvorschlag.

Darunter weisen **Fairness-Hinweise** auf SuS hin, die auffällig selten bewertet wurden oder lange nicht dran waren – damit niemand untergeht.

### So wird die Note berechnet

Die Rechnung ist für alle SuS gleich und steht auf jedem Bewertungsblatt:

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

## Wenn SuS nachfragen

![Bewertungsblatt](docs/bilder/schueler.png)

Klicke in der Übersicht auf den Namen (oder **Strg+K** und Namen tippen). Das **Bewertungsblatt** zeigt:

- jede Stunde mit Datum, Bewertung und Notiz,
- den Rechenweg in ganzen Sätzen („Summe +21 ÷ 15 Bewertungen = 1,40 …“),
- die Umrechnungstabelle.

Mit **Drucken** oder **Als PDF speichern** gibst du das Blatt weiter, etwa an SuS oder Eltern.

**Korrekturen sind sichtbar.** Nach Stundenende wird keine Bewertung still überschrieben. Willst du etwas ändern (z. B. bei einer Verwechslung), klickst du auf **Korrigieren**, wählst den neuen Wert und gibst einen Grund an. Der alte Wert, das Datum und der Grund bleiben im Bewertungsblatt stehen. So ist jederzeit nachvollziehbar, was wann warum geändert wurde.

---

## Datenschutz und DSGVO

**Kurz gesagt: Die Daten deiner SuS verlassen deinen PC nie.** Es gibt keine Cloud, keinen Server, kein Benutzerkonto, keine Telemetrie und keine Werbung. Niemand außer dir – auch nicht die Personen, die dieses Programm entwickeln – kann die Daten sehen.

### So erfüllt Mündliche Noten die Grundsätze der DSGVO

| Grundsatz der DSGVO | Umsetzung im Programm |
| --- | --- |
| **Datenschutz durch Technikgestaltung und datenschutzfreundliche Voreinstellungen** (Art. 25) | Alles läuft lokal. Verschlüsselung und automatische Sperre sind von Anfang an eingeschaltet und lassen sich nicht abschalten. |
| **Vertraulichkeit und Sicherheit der Verarbeitung** (Art. 5 Abs. 1 lit. f, Art. 32) | Die Datei ist mit XChaCha20-Poly1305 verschlüsselt, der Schlüssel wird per Argon2id aus deinem Passwort abgeleitet. Automatische Sperre nach 10 Minuten ohne Eingabe, beim Zuklappen des Laptops und per **Strg+L**. Beim Sperren werden die Daten aus dem Arbeitsspeicher entfernt. |
| **Keine Weitergabe, keine Auftragsverarbeitung, keine Drittlandübermittlung** (Art. 28, Art. 44 ff.) | Es gibt keinen Dienstleister, der Daten verarbeitet, und keinen Server – also auch keinen Auftragsverarbeitungsvertrag und keine Übermittlung ins Ausland. |
| **Datenminimierung** (Art. 5 Abs. 1 lit. c) | Gespeichert werden nur Vor- und Nachname, Klasse, Fach, die Bewertungen und deine optionalen Notizen. Keine Fotos, Geburtsdaten, Adressen oder Kontaktdaten. |
| **Transparenz und Richtigkeit** (Art. 5 Abs. 1 lit. a und d) | Rechenweg und Umrechnungstabelle sind offen und für alle SuS gleich. Korrekturen sind nur mit Grund möglich und bleiben nachvollziehbar. |
| **Auskunftsrecht** (Art. 15) | Das Bewertungsblatt zeigt alle gespeicherten Einträge zu einer Person und lässt sich als PDF ausdrucken oder weitergeben. |
| **Recht auf Berichtigung** (Art. 16) | Jeder Eintrag lässt sich korrigieren; Datum, alter Wert und Grund werden protokolliert. |
| **Recht auf Löschung und Speicherbegrenzung** (Art. 17, Art. 5 Abs. 1 lit. e) | Einzelne SuS oder ganze Klassen lassen sich unter **Klassen & Kurse** mit allen Bewertungen endgültig löschen. Automatische Sicherungen rotieren von selbst (die letzten 10 Stände und Tagessicherungen der letzten 60 Tage). |

**Die einzige Internetverbindung** ist die Update-Suche. Sie fragt bei GitHub nach der neuesten Programmversion und lädt sie gegebenenfalls herunter. Dabei werden **keinerlei Schülerdaten** übertragen; GitHub sieht wie bei jedem Webseitenaufruf nur die IP-Adresse deines Rechners. Wer auch das vermeiden möchte, schaltet die Suche unter **Einstellungen → Updates** ab.

**Weitere Sicherheit:** Bei jeder Änderung wird sofort gespeichert, zusätzlich legt das Programm verschlüsselte Sicherungen an. Wo die Datei liegt, steht unter **Einstellungen → Sicherheit und Sicherung**.

### Was du als Lehrkraft noch beachten solltest

Ein Programm allein macht eine Datenverarbeitung nicht automatisch rechtmäßig – verantwortlich im Sinne der DSGVO bleibt die Schule. Mündliche Noten ist so gebaut, dass du die Anforderungen ohne zusätzlichen Aufwand erfüllen kannst. In vielen Bundesländern muss die Nutzung privater Geräte für Schülerdaten von der Schulleitung genehmigt werden; die Verschlüsselung erfüllt die dafür übliche Bedingung. Kläre das am besten kurz mit Schulleitung oder dem bzw. der Datenschutzbeauftragten.

<details>
<summary><strong>Vorlage: Angaben für das Verzeichnis von Verarbeitungstätigkeiten</strong></summary>

| Angabe | Inhalt |
| --- | --- |
| Zweck | Dokumentation der mündlichen Mitarbeit als Grundlage der mündlichen Note |
| Betroffene | Schülerinnen und Schüler der eigenen Lerngruppen |
| Datenkategorien | Vor- und Nachname, Klasse, Fach, Datum der Stunde, Einschätzung (−2 bis +2), Abwesenheit, optionale Notiz, Endnote |
| Empfänger | keine; Weitergabe nur durch die Lehrkraft selbst (z. B. ausgedrucktes Bewertungsblatt) |
| Drittlandübermittlung | keine |
| Speicherort | lokal auf dem Gerät der Lehrkraft, verschlüsselte Datei |
| Löschfrist | nach Ablauf der schulrechtlichen Aufbewahrungsfrist durch Löschen der Klasse im Programm |
| Technische und organisatorische Maßnahmen | Verschlüsselung (XChaCha20-Poly1305, Argon2id), Passwortschutz, automatische Sperre, Sperre bei Ruhezustand, verschlüsselte Sicherungen, keine Netzwerkübertragung von Schülerdaten |

</details>

---

## Neuer Rechner oder Sicherung

1. Auf dem alten Rechner: **Einstellungen → Sicherung exportieren**. Die Datei ist verschlüsselt, du kannst sie also auf einem USB-Stick transportieren.
2. Auf dem neuen Rechner das Programm installieren, ein beliebiges Passwort festlegen und dann **Einstellungen → Sicherung einspielen** wählen.
3. Danach mit dem **Passwort des alten Rechners** entsperren.

---

## Updates

Das Programm sucht nach dem Entsperren selbstständig nach einer neuen Version (höchstens alle sechs Stunden) und lädt sie im Hintergrund herunter. Ist sie bereit, erscheint oben ein gelber Balken:

- **Windows:** **Jetzt installieren** klicken – das Programm schließt sich, das Installationsprogramm startet. Deine Daten bleiben erhalten.
- **Mac:** **Jetzt installieren** klicken und im geöffneten Fenster „Mündliche Noten“ erneut in **Programme** ziehen (ersetzen).
- **Linux (AppImage):** Das Update wird automatisch eingespielt, **Jetzt neu starten** genügt.

Unter **Einstellungen → Updates** kannst du jederzeit **Nach Updates suchen** oder die automatische Suche abschalten.

---

## Häufige Fragen

**Ich habe mein Passwort vergessen.**
Auf dem Sperrbildschirm auf **Passwort vergessen?** klicken und den Wiederherstellungsschlüssel eingeben. Danach vergibst du ein neues Passwort.

**Was ist der Unterschied zwischen „Abwesend“ und „Überspringen“?**
Beides zählt nicht in die Note. „Abwesend“ wird zusätzlich vermerkt (grau im Raster), „Überspringen“ bedeutet nur, dass du in dieser Stunde keine Einschätzung abgegeben hast.

**Stehen nicht immer dieselben SuS am Ende der Liste?**
Nein: Bei fester Reihenfolge beginnt der Durchgang jede Stunde an einer anderen Stelle der Klasse. Alternativ kannst du die Reihenfolge zufällig mischen oder SuS mit den wenigsten Bewertungen nach vorn holen lassen (Einstellungen → Fairness und Ablauf). Die Fairness-Hinweise in der Übersicht zeigen außerdem, wer zu selten bewertet wurde.

**Jemand hat die Klasse verlassen.**
Unter **Klassen & Kurse** beim Namen auf **ausgetreten** klicken. Der Name verschwindet aus dem Durchgang, die bisherigen Bewertungen bleiben erhalten. Sollen die Daten ganz verschwinden, klickst du stattdessen auf den Papierkorb: Dann wird die Person mit allen Bewertungen endgültig gelöscht.

**Mac: „Die App ist beschädigt und kann nicht geöffnet werden“.**
Das ist die macOS-Meldung für nicht signierte Programme aus dem Internet. Öffne das Programm **Terminal** und gib ein:
`xattr -cr "/Applications/Mündliche Noten.app"` – danach startet es normal.

**Kann ich das Programm erst einmal ausprobieren, ohne echte Daten?**
Ja, mit Beispielklassen, die nicht gespeichert werden: Programm mit der Umgebungsvariable `MN_DEMO=1` starten (Linux/Mac: `MN_DEMO=1 muendliche-noten` im Terminal).

**Ich habe einen Fehler gefunden oder einen Wunsch.**
Gern als [Issue auf GitHub](https://github.com/CeeFeS/MuendlicheNotenTool/issues) melden.

---

## Mitentwickeln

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

**Neue Version veröffentlichen:** Einfach auf `main` pushen. Der Workflow [`release.yml`](.github/workflows/release.yml) vergibt bei jedem Push mit Code-Änderungen automatisch die nächste Patch-Version (0.1.0 → 0.1.1 → …), schreibt sie ins Programm, baut alle Pakete (Windows, macOS Apple Silicon und Intel, Linux) und veröffentlicht sie als GitHub Release – aber nur, wenn alle Plattformen erfolgreich gebaut wurden. Installierte Programme finden das Update danach von selbst.

- **Größere Versionssprünge** (z. B. 0.2.0 oder 1.0.0): `version` in `Cargo.toml` erhöhen; ist sie höher als das letzte Release, wird sie übernommen.
- **Versionshinweise:** Steht in `CHANGELOG.md` ein Abschnitt `## <Version>`, wird er verwendet, sonst die Commit-Nachrichten seit dem letzten Release – also aussagekräftige deutsche Commit-Nachrichten schreiben, die Lehrkräfte in der App unter „Was ist neu“ sehen.
- **Nur Doku geändert** (`*.md`, `docs/`): Es wird getestet, aber kein Release erstellt.
- Fehlen in einem Release Pakete (z. B. nach einem fehlgeschlagenen Build), ergänzt der nächste Lauf sie.

Aufbau des Quellcodes:

| Datei | Inhalt |
| --- | --- |
| `src/model.rs` | Datenmodell: Klassen, Kurse, Stunden, Protokoll |
| `src/grading.rs` | Schnitt, Notenvorschlag, Rechenweg, Fairness |
| `src/store.rs` | Verschlüsselung, Speichern, Backups |
| `src/app.rs` | Zustand und alle Aktionen |
| `src/update.rs` | Update-Suche und Download |
| `src/report.rs` | Bewertungsblatt als PDF |
| `src/ui/` | Oberfläche |

Lizenz: [Apache 2.0](LICENSE). Schriften: Archivo und Caveat unter der SIL Open Font License (`assets/fonts/`).
