<div align="center">

<img src="app/ui/public/icon.svg" width="72" alt="">

# Tornante

Eine kostenlose, quelloffene Trainings-App für Smarttrainer.<br>
Läuft auf dem Mac und unter Windows. Linux, Handys, Tablets und Fernseher sind in Vorbereitung. Ohne Konto.

[Herunterladen](https://github.com/lobmaierleo/Tornante/releases/latest) · [English](README.md)

<img src="docs/bilder/fahrt.webp" alt="Ein Workout im Zeitraffer: Leistung, Ziel, Trittfrequenz und Puls über dem Plan" width="100%">

</div>

## Funktionen

- Strukturierte Workouts im ERG-Modus, freies Fahren mit Steigung oder festem Widerstand
- Workout-Editor in Watt, mit ZWO-Import und -Export
- Funktioniert mit Zwift Cog und Click: virtuelle Gänge und Bedienung am Lenker
- Fahrten werden laufend gesichert und lassen sich nach einem Absturz fortsetzen
- Verlauf und FIT-Export; deine Daten bleiben auf deinem Gerät
- Zeigt und steuert, was auf dem Rechner gerade spielt, etwa Spotify, Apple Music oder ein Browser-Tab (Mac- und Windows-App)

Die Oberfläche gibt es auf Deutsch, Englisch, Französisch, Italienisch und Spanisch. Sie folgt dem System und lässt sich im Profil umstellen.

<img src="docs/bilder/editor.webp" alt="Workout-Editor: Blöcke ziehen, um Leistung und Dauer zu ändern" width="100%">

## Installieren

- **Mac (ab macOS 13):** den [Download](https://github.com/lobmaierleo/Tornante/releases/latest) entpacken und Tornante in „Programme“ legen. Die App ist nicht von Apple beglaubigt; erlaube den ersten Start unter Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“.
- **Windows:** den [Installer](https://github.com/lobmaierleo/Tornante/releases/latest) starten. Er ist nicht signiert, deshalb warnt Windows zuerst.

### In Vorbereitung

Diese Fassungen werden automatisch gebaut und mit simulierten Trainern geprüft. **Noch keine davon ist mit einem echten Trainer erprobt.** Wie du sie baust und installierst, steht in [CONTRIBUTING.md](CONTRIBUTING.md#phones-tablets-and-tvs).

| Gerät | Was du wissen musst |
|---|---|
| Linux | Pakete für Debian, Ubuntu und Fedora |
| Android-Handys und -Tablets | ab Android 7 mit aktueller „Android System WebView“; nicht im Play Store |
| Android TV, Google TV | Bedienung mit der Fernbedienung |
| iPhone, iPad | braucht Xcode und einen Apple-Account; nicht im App Store |
| Apple TV | eigene Oberfläche; Workouts und Fahrten gehen über das Handy; braucht Xcode und einen Apple-Account |
| LG-Fernseher ab webOS 24 (2024) | braucht den Entwicklermodus von LG; kein Import und Export von Dateien |
| Samsung-Fernseher ab Tizen 8 (2024) | nur Modelle, die Bluetooth für Apps freigeben; braucht Samsungs Entwicklerwerkzeuge; kein Import und Export von Dateien |

Andere Fernseher: Schließ einen Rechner per HDMI an oder spiegle dein Handy.

Schließ andere Trainings-Apps vor dem Verbinden; die meisten Trainer erlauben nur eine Verbindung.

## Geräte

| Gerät | Unterstützt | Am echten Gerät erprobt |
|---|---|---|
| Smarttrainer mit Bluetooth FTMS | ERG, Steigung, Widerstand | Van Rysel |
| Tacx und ältere Wahoo-Trainer ohne FTMS | ERG, Steigung, bis 400 W | noch nicht |
| Sensoren für Leistung, Puls, Trittfrequenz und Tempo | Bluetooth | Garmin Rally, HRM 600 |
| Zwift Click | einteilig und zweiteilig | zweiteilig |
| Lenkertasten mit [OpenBikeControl](https://github.com/OpenBikeControl/openbikecontrol-protocol) | Schalten | noch nicht |
| CORE | Kern- und Hauttemperatur | noch nicht |

ANT+ wird nicht unterstützt. Erprobt wurde mit der Mac-App. Die Windows-App und alle Fassungen in Vorbereitung sind bisher nur mit simulierten Geräten getestet.

Der linke Teil des zweiteiligen Click sperrt sich, wenn Zwift ihn nicht ab und zu freigibt. Tornante umgeht das nicht; der rechte Teil übernimmt dann die wichtigsten Funktionen.

[Berichte zu anderen Geräten](https://github.com/lobmaierleo/Tornante/issues/new/choose) sind willkommen.

## Entwicklung

Ein Rust-Kern enthält die ganze Logik, dazu kommen eine Oberfläche in Svelte und Tauri für die Apps auf Rechner, Android und iOS. Der Apple TV hat eine eigene Oberfläche in SwiftUI. Wie du es baust, steht in [CONTRIBUTING.md](CONTRIBUTING.md). Hintergründe: [Entscheidungen](docs/entscheidungen.md), [Quellen der Protokolle](docs/quellen.md).

## Lizenz

[AGPL-3.0](LICENSE)

Tornante ist ein unabhängiges Projekt und steht in keiner Verbindung zu Zwift, Spotify, Garmin, Decathlon, Tacx, Wahoo, CORE, Apple, Google, LG oder Samsung. Die Namen gehören ihren Inhabern und beschreiben nur die Kompatibilität.
