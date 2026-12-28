# Quellen

Aus diesen Unterlagen stammt das Protokollwissen im Kern. Code anderer Trainings-Apps wurde nicht verwendet.

## Bluetooth
- [Fitness Machine Service 1.0 (PDF)](https://www.bluetooth.org/docman/handlers/downloaddoc.ashx?doc_id=423422) und [1.0.1](https://www.bluetooth.com/specifications/specs/fitness-machine-service-1-0-1/): Trainer steuern und lesen.
- [GATT Specification Supplement, Fassung 2026-12-18 (PDF)](https://btprodspecificationrefs.blob.core.windows.net/gatt-specification-supplement/GATT_Specification_Supplement.pdf): Aufbau von Indoor Bike Data, Leistungs-, Trittfrequenz- und Pulsmessung.
- Eigene Messungen mit einem Prototyp an einem FTMS-Trainer (Chrome auf macOS).

Offene Stelle: Der Widerstand wird als ein Byte in Zehntelstufen geschickt, wie es die Spezifikation beschreibt. Manche Trainer weichen davon ab. Das zeigt erst der Test mit dem echten Gerät.

## Geräte ohne Bluetooth-Normprofil (Version 1.1)
- **CORE:** [Spezifikation des Herstellers, V2.2](https://github.com/CoreBodyTemp/CoreBodyTemp).
- **Tacx FE-C über Bluetooth:** [pycycling](https://github.com/zacharyedwardbull/pycycling) (MIT) und [sensors-swift-trainers](https://github.com/WahooFitness/sensors-swift-trainers) (MIT). Ein Dokument von Tacx selbst war nicht abrufbar.
- **Ältere Wahoo-Trainer:** ebenfalls [sensors-swift-trainers](https://github.com/WahooFitness/sensors-swift-trainers) (MIT). Laut dieser Bibliothek ist das Protokoll nicht öffentlich dokumentiert.
- **Lenkertasten:** [OpenBikeControl](https://github.com/OpenBikeControl/openbikecontrol-protocol) (MIT).
- **Moxy, weggelassen:** Die Herstellerdokumente ([Anzeigemöglichkeiten](https://www.moxymonitor.com/wp-content/themes/moxymonitor/documents/Moxy-Data-Display-Options.pdf), [Handbuch](https://www.moxymonitor.com/wp-content/uploads/Moxy-Owners-Manual-Online-Version-Rev-8.pdf)) beschreiben nur ANT+.

- **Zwift Click:** Zwift dokumentiert das Protokoll nicht. Kennungen, Begrüßung, Tastenpakete und das Verhalten des linken Teils stammen aus den Beschreibungen von [zwiftplay](https://github.com/ajchellew/zwiftplay), [openclick-bridge](https://github.com/joshhills/openclick-bridge/blob/main/docs/PROTOCOL_NOTES.md) (MIT), [zwift-cog-v2](https://github.com/Johannes11833/zwift-cog-v2) (MIT) und [click2keyboard](https://github.com/thezenox/click2keyboard) (MIT). Kein Code übernommen. Die zweiteilige Bauart ist am 28.12.2026 am echten Gerät geprüft, die einteilige nur mit simulierten Paketen.

Aus den MIT-Bibliotheken stammt nur das Wissen über Bytes und Kennungen, kein Code.

## Spotify
- Skript-Wörterbuch der installierten Spotify-App (`sdef /Applications/Spotify.app`, Version 1.3.12). Die Titeldauer kommt entgegen der Beschreibung in Millisekunden.
- Grenzen der Web-Schnittstelle: [Ankündigung vom Februar 2026](https://developer.spotify.com/blog/2026-02-06-update-on-developer-access-and-platform-security), [Umbenennung der Stufen vom Dezember 2026](https://developer.spotify.com/blog/2026-12-08-updates-to-spotify-for-developers).

## FIT
- [Activity File](https://developer.garmin.com/fit/articles/file-types/activity.html), [Encoding Activity Files](https://developer.garmin.com/fit/articles/cookbook/encoding_activity_files.html), [File Types](https://developer.garmin.com/fit/file-types/): Pflichtnachrichten und Reihenfolge.
- Kopf und Prüfsumme: Die Protokollseite von Garmin war beim Abruf leer. Der Aufbau stammt aus allgemeinem Wissen, die Feldnummern wurden gegen das Profil des Lesers `fitdecode` (MIT) geprüft. `fitdecode` liest die erzeugten Dateien mit strenger Prüfung ohne Fehler.
- Lizenz: [`fit-lizenz.md`](fit-lizenz.md)

## Workout-Import
ZWO ist nicht öffentlich normiert. Gelesen werden die gebräuchlichen XML-Bausteine (`Warmup`, `SteadyState`, `IntervalsT`, `Ramp`, `Cooldown`, `FreeRide`). Unbekanntes meldet die App. Eine [Beschreibung des Formats](https://github.com/h4l/zwift-workout-file-reference) nennt kein Feld für Steigung.
