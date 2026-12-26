<div align="center">

<img src="app/ui/public/icon.svg" width="84" alt="">

# Tornante

**Strukturiertes Training auf der Rolle, ohne Abo, ohne Konto, ohne Ballast.**<br>
Eine schnelle, quelloffene Trainings-App für Smarttrainer, auf dem Mac und im Browser.

[**Live-Demo ausprobieren**](https://lobmaierleo.github.io/tornante/?demo&tempo=20) &nbsp; [App öffnen](https://lobmaierleo.github.io/tornante/) &nbsp; [Für den Mac laden](https://github.com/lobmaierleo/tornante/releases/latest) &nbsp; [English](README.md)

<img src="docs/bilder/fahrt.webp" alt="Ein VO₂max-Workout im Zeitraffer" width="100%">

</div>

Die Demo läuft mit simulierten Geräten in 20-facher Geschwindigkeit. Du brauchst weder Trainer noch Anmeldung. *Tornante* ist italienisch für Kehre, wie die am Pass hinter der App.

## Warum Tornante

- **Zwift Cog und Click ohne Zwift.** Click verbinden und durch 21 virtuelle Gänge schalten, beim freien Fahren und in Workouts mit Steigung. Eine bebilderte Anleitung zeigt live, welche Taste du drückst.
- **Du planst in Watt.** Zieh den Block auf 230 W und sechs Minuten. Prozent der FTP gibt es auf Wunsch.
- **Nichts geht verloren.** Die Fahrt wird laufend gesichert. Nach einem Absturz fährst du weiter, wo du warst. Fällt der Trainer aus, pausiert das Workout, und der Widerstand kommt erst zurück, wenn du es sagst.
- **ERG, das dich atmen lässt.** Bricht deine Trittfrequenz ein, sinkt das Ziel auf 60 % und kehrt über zehn Sekunden zurück.
- **Es gehört dir.** Kein Konto, kein Server, kein Tracking. Deine Fahrten bleiben auf deinem Gerät, bis du sie als FIT-Datei exportierst. Nach dem ersten Laden geht alles ohne Internet.
- **Es ist klein.** Der Mac-Download hat unter 10 MB, die Browser-Version startet nach rund 0,5 MB.

Den [Vergleich mit Zwift, ROUVY, TrainerRoad und Auuki](README.md#how-it-compares) samt Quellen findest du in der englischen Fassung. Kurz gesagt: Für Rennen, virtuelle Welten, Trainingspläne oder automatischen Upload sind andere besser. Für strukturiertes Training ohne Abo und Konto ist Tornante gemacht.

<img src="docs/bilder/editor.webp" alt="Workout-Editor: Blöcke mit der Maus ziehen" width="100%">

## Loslegen

**Im Browser:** [lobmaierleo.github.io/tornante](https://lobmaierleo.github.io/tornante/) in Chrome oder Edge öffnen, `G` drücken, Trainer verbinden. Safari und Firefox können kein Web Bluetooth, dort läuft nur die Demo.

**Auf dem Mac (ab macOS 13):** die [neueste Version](https://github.com/lobmaierleo/tornante/releases/latest) laden, entpacken und in den Ordner „Programme“ legen. Die App ist nicht von Apple beglaubigt, deshalb blockiert macOS den ersten Start. Erlauben kannst du ihn unter Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“.

**Auf dem Rad:** andere Trainings-Apps vorher schließen und beim ersten Mal vorsichtig beginnen.

## Stand

Tornante ist jung. Ganze Fahrten mit simulierten Geräten werden automatisch geprüft, samt Ausfällen und Abstürzen. Ein früher Prototyp hat einen echten FTMS-Trainer in Chrome verbunden und gesteuert. **Noch nicht an echten Geräten bestätigt** sind das Gefühl der virtuellen Gänge, Zwift Click, Tacx, ältere Wahoo-Trainer und CORE. Hast du eines davon? [Dein Bericht](https://github.com/lobmaierleo/tornante/issues/new/choose) hilft sehr.

Der linke Teil des neueren Click sperrt sich nach kurzer Zeit, wenn Zwift ihn nicht freigibt. Tornante umgeht das nicht, sondern sagt es dir; `B` am rechten Teil schaltet dann leichter.

## Mehr

[Mitmachen und selbst bauen](CONTRIBUTING.md), [Entscheidungen](docs/entscheidungen.md), [Quellen der Protokolle](docs/quellen.md), [Abhängigkeiten](docs/abhaengigkeiten.md). Lizenz: [AGPL-3.0](LICENSE).

Tornante ist ein unabhängiges Projekt und steht in keiner Verbindung zu den genannten Marken. Die Namen gehören ihren Inhabern und beschreiben nur Kompatibilität und Unterschiede.
