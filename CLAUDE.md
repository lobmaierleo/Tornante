# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Tornante ist eine Trainings-App für Smarttrainer (macOS, Windows, Linux, Android, iPhone, iPad, Apple TV, Fernseher von LG und Samsung, Browser). Code, Kommentare und Doku sind auf Deutsch, die Oberfläche gibt es auf Deutsch, Englisch, Französisch, Italienisch und Spanisch. `README.md` und `CONTRIBUTING.md` sind auf Englisch, `README.de.md` mitpflegen.

## Befehle

Alles in `app/` ausführen. Fehlt `cargo` im PATH: `. ~/.cargo/env`.

| Zweck | Befehl |
|---|---|
| Oberfläche samt WASM-Kern bauen | `npm --prefix ui run build` |
| Entwickeln, `localhost:5199` | `npm --prefix ui run dev` |
| Gebaute Version, `localhost:5198` | `npm --prefix ui run preview` |
| Typen und Übersetzungen prüfen, Warnungen sind Fehler | `npm --prefix ui run check` |
| Alle Rust-Tests (macOS, Windows; sonst `-p kern`) | `cargo test --workspace --exclude kern-wasm` |
| Ein Test | `cargo test -p kern <Name>`, Ablauftests mit `--test einheit <Name>` |
| Kern nativ gegen WASM, Byte für Byte | `node pruefung/abgleich.mjs` |
| Ganze Fahrt in Chrome, vorher bauen | `node pruefung/browser.mjs <Ordner>` |
| Demo in allen Sprachen in Chrome, vorher bauen | `node pruefung/sprachen.mjs <Ordner>` |
| Ganze Fahrt in der App (Mac, Windows in Git-Bash) | `pruefung/mac.sh <absoluter Ordner>` |
| Handy, Tablet, Fernseher und Fernbedienung in Chrome, vorher bauen | `node pruefung/formate.mjs <Ordner>` |
| Schwierige Fälle (lange Namen, fehlende Werte, viele Hinweise) auf 21 Bildschirmgrößen, vorher bauen | `node pruefung/grenzen.mjs <Ordner> [Muster]` |
| Apps für LG und Samsung bauen und am nachgebauten Fernseher prüfen | `node tv/baue.mjs && node pruefung/tv.mjs <Ordner>` |
| Texte der Apple-TV-App prüfen | `node appletv/texte.mjs` |
| App bauen, nach der Oberfläche | `cd mac && ../ui/node_modules/.bin/tauri build` |
| Lizenzliste und Lizenztexte erneuern | `python3 pruefung/lizenzen.py` |
| README-Bilder neu aufnehmen (ffmpeg) | `node pruefung/bilder.mjs` |

- `npm run dev` und `build` bauen den Kern einmal nach `ui/public/kern.wasm`. Nach Änderungen am Kern neu starten.
- `?demo&tempo=20` startet mit simulierten Geräten, Beispiel-Workouts und eigenem Speicher.
- Die Browser-Prüfung nicht neben einem Bau laufen lassen, sie hat feste Fristen.

## Aufbau

**Der Kern (`kern/`) entscheidet alles**, kennt aber weder Bluetooth noch Uhr, Speicher oder Oberfläche. Einziger Einstieg ist `App::aufruf` in `app.rs`: JSON-Eingabe (`{art: …}`) und Uhrzeit hinein, `ansicht` (kompletter Bildschirmstand), `wirkungen`, `antwort` und `fehler` heraus.

**Wirkungen führt die Plattform aus** (verbinden, schreiben, speichern, Ton, wach bleiben):
- Browser: `wasm/` (drei Funktionen, kein wasm-bindgen), `ui/src/plattform/browser.ts`, Web Bluetooth und IndexedDB.
- App für Mac und Windows, beide in `mac/`: `mac/src/lib.rs` hält den Kern in einem eigenen Faden, unabhängig vom Fenster; `btleplug` und SQLite. `ui/src/plattform/desktop.ts` reicht nur durch. Windows überschreibt Teile der Konfiguration in `tauri.windows.conf.json`; Listen wie `windows` ersetzt es ganz, also beide pflegen.
- Linux, Android und iOS bauen aus demselben `mac/`: `mac/src/lib.rs` mit `android.rs`, die Kotlin-Hülle in `mac/gen/android` ist eingecheckt und von Hand geändert, `mac/gen/apple` entsteht neu.
- Fernseher von LG und Samsung: die Browser-Fassung als `file://` (`tv/`, `ui/vite.tv.ts`), Bluetooth der Hersteller in `ui/src/plattform/tv.ts` in der Form von Web Bluetooth.
- Apple TV: `appletv/` in SwiftUI, weil tvOS keinen WebView hat. Spricht mit demselben Kern über `wasm/` als Bibliothek. Neue Eingaben, Wirkungen und Felder der Ansicht dort mitpflegen, eigene Texte in `appletv/texte.json`.
- Musik (was auf dem Rechner gerade spielt): nur in der App, `mac/src/musik.rs` mit `musik.js` und `musik_windows.rs`; Logik und Demo-Nachbau in `kern/src/musik.rs`. Auf jeden Befehl muss genau ein `musik_stand` folgen.
- Eine neue Wirkung oder ein neuer Speicherzugriff muss auf beiden Seiten ankommen. Beide speichern dieselben Schlüssel-Wert-Tabellen.

**Die Oberfläche (`ui/`)** zeigt `z.a` (die letzte Ansicht) und schickt Eingaben mit `tu(art, daten)` aus `zustand.svelte.ts`. Logik und Berechnungen gehören in den Kern. `typen.ts` spiegelt die Rust-Strukturen von Hand; beide zusammen ändern, für den Apple TV auch `Typen.swift`.

**Texte:** Im Code steht der deutsche Text, `t('…')` in der Oberfläche und `t("…")` oder `tf("… {} …", &[…])` im Kern übersetzen ihn. Jeder neue Text braucht alle Sprachen: `ui/src/sprachen/*.ts` oder die Tabelle in `kern/src/sprache.rs`; Typprüfung und Kerntest melden fehlende. Gleiche deutsche Wörter mit verschiedener Bedeutung trennt ein Zusatz (`Pause#Abschnitt`). Zahlen und Prozent über `komma`, `prozent` und `pz`. Konstanten außerhalb von Komponenten enthalten nur Schlüssel, sonst bleibt beim Umschalten die alte Sprache stehen.

**Simulierte Geräte** (`kern/src/simulation.rs`) sprechen dieselben Bytes wie echte. Demo, Kerntests und alle Prüfungen in `pruefung/` hängen daran. Sie beweisen nichts über echte Hardware.

## Regeln

- **Keinen Code anderer Trainings-Apps lesen oder übernehmen**, auch nicht Auuki. Protokollwissen nur aus Spezifikationen und Beschreibungen; jede Quelle in `docs/quellen.md` eintragen.
- **Widerstand ist sicherheitskritisch.** Steuerbefehle laufen nur über `trainer.rs`. Pause, Ende, Fehler und Beenden müssen die Last lösen; dafür braucht jede Änderung einen Test.
- **Zwifts Sperre am linken Click-Teil nicht umgehen**, nur erkennen und melden.
- **Alte Daten bleiben lesbar.** `kern/tests/daten/v1.json` prüft das. Kennung `local.indoor-cycling`, `indoor-cycling.sqlite` und der IndexedDB-Name `indoor-cycling` stammen vom alten App-Namen und dürfen sich nicht ändern, sonst verlieren Nutzer ihre Daten. Android, iOS und LG heißen `io.github.lobmaierleo.tornante`, Apple TV mit `.tv`; auch die bleiben.
- **Pfade in der Oberfläche relativ halten** (`./…`), `pruefung/browser.mjs` prüft das in einem Unterordner.
- **Gestaltung:** Kräftige Farbe heißt immer Leistungszone, alles andere bleibt neutral. Leistung zuerst in Watt, % der FTP nur auf Wunsch. Die Bibliothek startet leer.
- **Neue Abhängigkeit:** danach `lizenzen.py` ausführen, die Texte liegen der App bei.
- In der README nur Belegtes behaupten und an echten Geräten Ungetestetes so nennen.

Gründe für das meiste davon stehen in `docs/entscheidungen.md`.

## Veröffentlichen

`main` ist geschützt: Änderungen kommen nur über einen Pull Request mit grüner CI hinein, danach den Zweig löschen. Jede Übernahme ist öffentlich. Die Browser-Version wird nicht mehr gehostet, sie dient nur noch Entwicklung und Prüfungen. Für eine neue Version die Nummer in `app/Cargo.toml`, `app/mac/tauri.conf.json`, `app/ui/package.json`, `app/tv/appinfo.json`, `app/tv/config.xml` und `app/appletv/Einstellungen.xcconfig` erhöhen, `.github/release.md` anpassen und die Marke `vX.Y.Z` pushen; sie muss zu `tauri.conf.json` passen. Beginnt `release.md` mit `**Test version`, erscheint sie als Vorabversion und „Latest“ bleibt die alte. Wie Leute an die Testversion kommen, steht in `docs/testversion.md` und auf Englisch in `docs/test-version.md`; beide zusammen ändern. Android kommt nur mit, wenn die Geheimnisse `ANDROID_SCHLUESSEL` und `ANDROID_KENNWORT` im Repo hinterlegt sind (siehe CONTRIBUTING.md). iPhone, iPad, Apple TV und Samsung liegen unsigniert bei (`app/apple.sh`, `.wgt`), wer sie installiert, signiert sie selbst.

TestFlight (iPhone und iPad): `app/mac/testflight.txt` ändern und pushen, dann lädt `testflight.yml` hoch. Braucht die Geheimnisse `APPLE_API_ISSUER`, `APPLE_API_KEY` und `APPLE_API_P8`.

`app/neue-version.sh` legt den Bau aus `app/target/neu` (mit `CARGO_TARGET_DIR` dorthin bauen) als `/Applications/Tornante.app` ab, die alte App kommt in den Papierkorb und `target/neu` wird gelöscht. Dort liegt die einzige lokal benutzte App; keine alten Bauten herumliegen lassen. Eine laufende App nie beenden.
