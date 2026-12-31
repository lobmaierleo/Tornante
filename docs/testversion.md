# So bekommst du die Testversion

[English](test-version.md)

Alle Dateien liegen auf der [Seite mit den Versionen](https://github.com/lobmaierleo/Tornante/releases) beim neuesten Eintrag mit der Marke „Pre-release“, unter „Assets“. Fehlt dort die Datei für dein Gerät, gibt es sie in dieser Testversion noch nicht.

**Das ist eine Testversion.** Außer auf dem Mac wurde Tornante bisher nur mit simulierten Trainern geprüft. Bleib bei der ersten Fahrt in der Nähe des Trainers, beginne mit wenig Widerstand und prüfe, ob „Pause“ die Last löst. [Schreib uns](https://github.com/lobmaierleo/Tornante/issues/new/choose), was klappt und was nicht.

| Dein Gerät | Datei | Aufwand |
|---|---|---|
| Mac ab macOS 13 | `…-mac.zip` | gering |
| Windows-PC | `…-windows.exe` | gering |
| Linux-PC | `…-linux.deb` oder `…-linux.rpm` | gering |
| Raspberry Pi und andere ARM-Rechner | `…-linux-arm64.deb` oder `…-linux-arm64.rpm` | gering |
| Android-Handy und -Tablet | `…-android.apk` | gering |
| Android TV, Google TV | `…-android.apk` | mittel |
| iPhone, iPad | `…-ios.ipa` | mittel, alle 7 Tage erneuern |
| Apple TV | `…-appletv.ipa` | hoch, alle 7 Tage erneuern |
| LG-Fernseher ab webOS 24 (2024) | `…-lg.ipk` | hoch |
| Samsung-Fernseher ab Tizen 8 (2024) | `…-samsung.wgt` | hoch, nicht jedes Modell |

**Du hast einen anderen Fernseher?** Ältere Modelle von LG und Samsung und andere Marken ohne Google TV werden nicht unterstützt. Steck einen Stick oder eine Box mit Google TV an, schließ einen Rechner per HDMI an oder spiegle dein Handy.

**Nicht unterstützt:** Apple Watch und Apple Vision Pro.

## Mac
1. Entpacke die Datei und lege Tornante in „Programme“.
2. Beim ersten Start warnt macOS, weil die App nicht von Apple beglaubigt ist. Erlaube sie unter Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“.

## Windows
Starte den Installer. Er ist nicht signiert, deshalb warnt Windows zuerst: „Weitere Informationen“ → „Trotzdem ausführen“.

## Linux
Die `.deb` ist für Debian ab 12, Ubuntu ab 22.04 und Raspberry Pi OS (64 Bit) ab 12, die `.rpm` für Fedora. Öffne sie mit der Softwareverwaltung oder installiere sie im Terminal:

```bash
sudo apt install ./Tornante-*-linux.deb     # Fedora: sudo dnf install ./Tornante-*-linux.rpm
```

## Android-Handy und -Tablet
Du brauchst Android 7 oder neuer.

1. Lade die `.apk` auf dem Handy herunter und öffne sie.
2. Erlaube deinem Browser, Apps zu installieren, wenn Android danach fragt.
3. Erlaube beim ersten Verbinden den Zugriff auf Geräte in der Nähe, vor Android 12 heißt das „Standort“.

Bleibt die Seite leer oder meldet Tornante eine zu alte Browser-Komponente, aktualisiere „Android System WebView“ im Play Store. Google führt 2027 schrittweise strengere Regeln für Apps außerhalb des Play Store ein. Verlangt dein Handy dafür einen Entwickler, der bei Google registriert ist, hilft die [Anleitung von Google](https://developer.android.com/developer-verification).

## Android TV und Google TV
Der Fernseher oder Stick braucht Bluetooth. Bring die `.apk` mit einer App zum Übertragen von Dateien auf den Fernseher, etwa mit „Send files to TV“, und öffne sie dort mit einem Dateimanager. Erlaube dabei die Installation unbekannter Apps. Bedient wird Tornante mit der Fernbedienung.

## iPhone und iPad
Tornante läuft auf iPhone und iPad nur im Querformat. Du brauchst iOS 16 oder neuer, einen Mac oder Windows-PC und einen Apple-Account. Ein kostenloser reicht. Im App Store gibt es Tornante nicht.

1. Installiere [Sideloadly](https://sideloadly.io) auf dem Rechner und schließ das iPhone per Kabel an.
2. Zieh die `.ipa` in Sideloadly, melde dich mit deinem Apple-Account an und starte die Installation.
3. Schalte am iPhone unter Einstellungen → Datenschutz & Sicherheit den Entwicklermodus ein.
4. Vertraue deinem Account unter Einstellungen → Allgemein → VPN & Geräteverwaltung.

Mit einem kostenlosen Account läuft die App 7 Tage. Installiere sie danach mit demselben Account noch einmal darüber, dann bleiben deine Daten erhalten. Sideloadly kommt nicht von uns; nimm dafür am besten einen eigenen Apple-Account.

## Apple TV
Du brauchst tvOS 17 oder neuer, einen Rechner im selben Netz und einen Apple-Account.

1. Installiere [atvloadly](https://github.com/bitxeno/atvloadly) auf dem Rechner.
2. Öffne am Apple TV Einstellungen → Fernbedienungen und Geräte → Remote-App und -Geräte.
3. Wähle den Apple TV in atvloadly aus und gib den angezeigten Code ein.
4. Wähle die `.ipa` und installiere sie.

Auch hier läuft die App mit einem kostenlosen Account 7 Tage. atvloadly kann sie erneuern, solange es auf dem Rechner läuft. Es kommt nicht von uns; nimm auch dafür am besten einen eigenen Apple-Account. Workouts und Fahrten kommen über dein Handy im selben WLAN auf den Fernseher und zurück.

## LG-Fernseher
Du brauchst webOS 24 oder neuer, einen Rechner im selben Netz und ein kostenloses [Entwicklerkonto bei LG](https://webostv.developer.lge.com).

1. Installiere am Fernseher die App „Developer Mode“ aus dem LG Content Store, melde dich an und schalte „Dev Mode“ ein. Der Fernseher startet neu.
2. Öffne die App noch einmal und schalte „Key Server“ ein.
3. Installiere am Rechner den [Dev Manager](https://github.com/webosbrew/dev-manager-desktop) und füge den Fernseher hinzu.
4. Klick dort auf „Install“ und wähle die `.ipk`.

Der Entwicklermodus läuft nach 1000 Stunden ab, dann löscht der Fernseher die App samt deinen Fahrten. Verlängere ihn rechtzeitig in der App „Developer Mode“. Dateien importieren und exportieren kann diese Fassung nicht.

## Samsung-Fernseher
Du brauchst Tizen 8 oder neuer, einen Rechner im selben Netz und ein Samsung-Konto. Samsung überlässt es jedem Modell, ob Apps Bluetooth nutzen dürfen. Ob deins dabei ist, zeigt sich erst beim Ausprobieren.

1. Öffne am Fernseher „Apps“, gib auf der Fernbedienung 12345 ein, schalte den „Developer mode“ ein und trag die IP-Adresse deines Rechners ein. Starte den Fernseher neu.
2. Installiere am Rechner [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung).
3. Wähle dort die eigene Datei `.wgt` und installiere sie. Beim ersten Mal meldest du dich mit deinem Samsung-Konto an, damit das Programm die App für deinen Fernseher signieren kann.

Dateien importieren und exportieren kann diese Fassung nicht.
