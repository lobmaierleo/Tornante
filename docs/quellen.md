# Quellen

Aus diesen Unterlagen stammt das Protokollwissen im Kern. Code anderer Trainings-Apps wurde nicht verwendet.

## Bluetooth
- [Fitness Machine Service 1.0 (PDF)](https://www.bluetooth.org/docman/handlers/downloaddoc.ashx?doc_id=423422) und [1.0.1](https://www.bluetooth.com/specifications/specs/fitness-machine-service-1-0-1/): Trainer steuern und lesen.
- [GATT Specification Supplement, Fassung 2026-12-18 (PDF)](https://btprodspecificationrefs.blob.core.windows.net/gatt-specification-supplement/GATT_Specification_Supplement.pdf): Aufbau von Indoor Bike Data, Leistungs-, Trittfrequenz- und Pulsmessung.
- Eigene Messungen mit einem Prototyp an einem FTMS-Trainer (Chrome auf macOS).

Offene Stelle: Der Widerstand wird als ein Byte in Zehntelstufen geschickt, wie es die Spezifikation beschreibt. Manche Trainer weichen davon ab. Das zeigt erst der Test mit dem echten Gerät.

## Fernseher
- **LG:** [BLE GATT, Anleitung](https://webostv.developer.lge.com/develop/guides/ble-gatt) und [Referenz](https://webostv.developer.lge.com/develop/references/ble-gatt), [Berechtigungen](https://webostv.developer.lge.com/develop/guides/acg-guide), [Zurück-Taste](https://webostv.developer.lge.com/develop/guides/back-button), [Bildschirmschoner](https://webostv.developer.lge.com/develop/guides/screensaver), [Chromium-Fassungen](https://webostv.developer.lge.com/develop/specifications/web-api-and-web-engine).
- **Samsung:** [Bluetooth in Tizen-Web-Apps](https://github.com/Samsung/tizen-docs/blob/master/docs/application/web/guides/connectivity/bluetooth.md), [Liste der Schnittstellen](https://developer.samsung.com/SmartTV/develop/api-references/tizen-web-device-api-references.html) (Bluetooth: „optional“), [Bildschirmschoner](https://developer.samsung.com/SmartTV/develop/guides/fundamentals/setting-screensaver.html).
- **Android, WebView und Play-Dienste:** [Messungen in einem anderen Projekt](https://github.com/bats-lang/quire/issues/220), nur die Fehlerbeschreibung gelesen.

Beides ist nur gegen einen Nachbau nach diesen Beschreibungen geprüft, nie an einem Fernseher.

## Geräte ohne Bluetooth-Normprofil (Version 1.1)
- **CORE:** [Spezifikation des Herstellers, V2.2](https://github.com/CoreBodyTemp/CoreBodyTemp).
- **Tacx FE-C über Bluetooth:** [pycycling](https://github.com/zacharyedwardbull/pycycling) (MIT) und [sensors-swift-trainers](https://github.com/WahooFitness/sensors-swift-trainers) (MIT). Ein Dokument von Tacx selbst war nicht abrufbar.
- **Ältere Wahoo-Trainer:** ebenfalls [sensors-swift-trainers](https://github.com/WahooFitness/sensors-swift-trainers) (MIT). Laut dieser Bibliothek ist das Protokoll nicht öffentlich dokumentiert.
- **Lenkertasten:** [OpenBikeControl](https://github.com/OpenBikeControl/openbikecontrol-protocol) (MIT).
- **Moxy, weggelassen:** Die Herstellerdokumente ([Anzeigemöglichkeiten](https://www.moxymonitor.com/wp-content/themes/moxymonitor/documents/Moxy-Data-Display-Options.pdf), [Handbuch](https://www.moxymonitor.com/wp-content/uploads/Moxy-Owners-Manual-Online-Version-Rev-8.pdf)) beschreiben nur ANT+.

- **Zwift Click:** Zwift dokumentiert das Protokoll nicht. Kennungen, Begrüßung, Tastenpakete und das Verhalten des linken Teils stammen aus den Beschreibungen von [zwiftplay](https://github.com/ajchellew/zwiftplay), [openclick-bridge](https://github.com/joshhills/openclick-bridge/blob/main/docs/PROTOCOL_NOTES.md) (MIT), [zwift-cog-v2](https://github.com/Johannes11833/zwift-cog-v2) (MIT) und [click2keyboard](https://github.com/thezenox/click2keyboard) (MIT). Kein Code übernommen. Die zweiteilige Bauart ist am 28.12.2026 am echten Gerät geprüft, die einteilige nur mit simulierten Paketen.

Aus den MIT-Bibliotheken stammt nur das Wissen über Bytes und Kennungen, kein Code.

## Musik
- Mac: Dass MediaRemote seit macOS 15.4 nur Apples eigenen Programmen antwortet und über `osascript` erreichbar bleibt, steht in mehreren Projektbeschreibungen, etwa [deckd](https://github.com/jonocodes/deckd/issues/56). Klassen und Werte am eigenen Mac mit macOS 27.2 nachgesehen, kein Code übernommen.
- Titelbild: Skript-Wörterbuch der installierten Spotify-App (`sdef /Applications/Spotify.app`, Version 1.3.12).
- Windows: [Mediensteuerung](https://learn.microsoft.com/uwp/api/windows.media.control) und [Lautstärke des Geräts](https://learn.microsoft.com/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume) in Microsofts Dokumentation.

## FIT
- [Activity File](https://developer.garmin.com/fit/articles/file-types/activity.html), [Encoding Activity Files](https://developer.garmin.com/fit/articles/cookbook/encoding_activity_files.html), [File Types](https://developer.garmin.com/fit/file-types/): Pflichtnachrichten und Reihenfolge.
- Kopf und Prüfsumme: Die Protokollseite von Garmin war beim Abruf leer. Der Aufbau stammt aus allgemeinem Wissen, die Feldnummern wurden gegen das Profil des Lesers `fitdecode` (MIT) geprüft. `fitdecode` liest die erzeugten Dateien mit strenger Prüfung ohne Fehler.
- Lizenz: [`fit-lizenz.md`](fit-lizenz.md)

## Workout-Import
ZWO ist nicht öffentlich normiert. Gelesen werden die gebräuchlichen XML-Bausteine (`Warmup`, `SteadyState`, `IntervalsT`, `Ramp`, `Cooldown`, `FreeRide`). Unbekanntes meldet die App. Eine [Beschreibung des Formats](https://github.com/h4l/zwift-workout-file-reference) nennt kein Feld für Steigung.
