# FIT: Lizenz und Nutzung

Gelesen wurde die [FIT-Protokoll-Lizenz von Garmin](https://raw.githubusercontent.com/garmin/fit-javascript-sdk/main/LICENSE.txt), wie sie dem SDK beiliegt. Das ist eine technische Zusammenfassung, keine Rechtsberatung.

## Was die App nutzt
- Nur das **Protokoll** (Dateiaufbau, Nachrichten- und Feldnummern).
- Einen **eigenen Encoder** in `app/kern/src/fit.rs`. Kein Code und keine Datei aus dem SDK ist enthalten.
- Herstellernummer 255 („development“).

## Was die Lizenz dazu sagt
| Punkt | Bedeutung für uns |
|---|---|
| Nutzung des Protokolls in eigener Software | erlaubt, unentgeltlich, nicht exklusiv |
| 2c: SDK nicht weitergeben | erfüllt, es liegt nicht bei |
| 2d: keine Lizenz, die Garmins Technik offenlegt | es liegt kein SDK-Code bei; die AGPL gilt nur für unseren eigenen Encoder. Ob schon die Nutzung des Protokolls darunterfällt, ist rechtlich nicht geklärt |
| 2g: nicht für sicherheitskritische Zwecke | trifft nicht zu |
| 2h, 3: Definitionen einhalten, Dateien müssen austauschbar sein | mit unabhängigem Leser geprüft |
| 4: Unterlagen vertraulich, außer öffentlich Bekanntem | wir verweisen nur auf öffentliche Seiten |
| 5: Rückmeldungen und SDK-Änderungen darf Garmin nutzen | wir haben keine |
| 7: Freistellung von Garmin bei Ansprüchen Dritter | vor einem Verkauf bedenken |
| 9: Kündigung mit 30 Tagen Frist möglich | Restrisiko |
| 11d, 11f: Recht von Kansas, Kontrollwechsel gilt als Abtretung | vor einem Verkauf bedenken |

## Offen
- Die Einschätzung ist nicht juristisch geprüft.
- Eine eigene Herstellernummer bei Garmin beantragen und in `fit.rs` eintragen.
