# Entscheidungen und ihre Gründe

Warum Tornante sich so verhält, wie es sich verhält.

## Technik
- **Eine Schnittstelle:** Der Kern bekommt Eingaben als JSON und antwortet mit Ansicht und Wirkungen (verbinden, schreiben, speichern, Ton). Browser und Mac führen nur aus. Darum verhalten sich beide gleich.
- **Kein `wasm-bindgen`:** drei eigene Funktionen genügen.
- **Speicher:** dieselben Schlüssel-Wert-Tabellen in IndexedDB und SQLite. Messwerte werden in Stücken zu 60 Punkten gesichert.
- **Mac:** Der Kern läuft in einem eigenen Faden und braucht das Fenster nicht. Während der Fahrt bleibt der Bildschirm an. Beim Beenden nimmt die App erst den Widerstand zurück (höchstens 4 Sekunden).
- **Name:** „Tornante“, italienisch für Kehre. Bis Version 1.1 hieß die App „Indoor Cycling“; Kennung `local.indoor-cycling`, SQLite-Datei und IndexedDB heißen weiter so. Wer die Kennung ändert, bekommt einen leeren Datenordner.

## Trainer und Sicherheit
- **Widerstand zurücknehmen** heißt: leichteste Vorgabe der Betriebsart, dann Zurücksetzen des Trainers.
- Höchstens ein Befehl gleichzeitig, 3 s Frist, eine Wiederholung, mindestens 250 ms Abstand.
- Meldet der Trainer keinen Leistungsbereich, gibt es kein ERG.
- Nach einem Abbruch des Trainers pausiert die Fahrt. Weiter geht es erst nach „Weiter“.
- Eine Zeitlücke über 10 s (etwa Ruhezustand) führt zur Pause.
- **ERG-Schutz:** Unter 50 Umdrehungen sinkt das Ziel auf 60 % und kehrt über 10 s zurück. Ohne Trittfrequenz entscheidet das Tempo.
- Losfahren ohne Trainer ist erlaubt, mit Hinweis.

## Werte und Anzeige
- Leistung angezeigt als Mittel über 3 s, gespeichert als Mittel über 1 s.
- „Im Ziel“ heißt ±5 %, mindestens ±10 W.
- Intensität 50 bis 150 % in Schritten von 5.
- Quellen: Pedale vor Trittfrequenzsensor vor Trainer. Eine feste Wahl wird nicht heimlich ersetzt.
- Vorgabe FTP 200 W, Zonengrenzen 55, 75, 90, 105, 120, 150 %.
- 1 kJ Arbeit gilt als 1 kcal.
- Kein NP, TSS oder IF, weil das Marken von TrainingPeaks sind.
- Nach dem letzten Block endet die Einheit von selbst. Freie Fahrt startet mit Steigung.

## Oberfläche
- Zusätzlich zu den Entwürfen: Profilseite, Gerätedialog, „Mehr Werte“, „Mehr Details“, Betriebsart „Ohne“.
- Ein- und Ausfahren sind Rampen statt gleichmäßiger Blöcke.
- Der Demo-Modus simuliert Trainer, Pedale und Pulsgurt. Solche Einheiten sind im Verlauf markiert.

# Version 1.1

## Workouts und Editor
- Ein Abschnitt hat Leistung, Steigung (−10 bis 20 %) oder keine Vorgabe, nie zwei zugleich. Steigungsrampen laufen in Stufen von 0,1 %.
- Kann der Trainer keine Steigung, stellt die App einen ähnlichen Widerstand ein, sonst 50 % der FTP. Ein Hinweis sagt das. So bleibt nie eine alte Last stehen.
- **ZWO kennt keine Steigung.** Die App liest `Slope`, `Incline` und `Grade` und schreibt Steigung als freien Abschnitt mit `Slope`. Andere Apps fahren ihn als freien Abschnitt.
- Gespeichert wird weiter die flache Liste der Abschnitte. Wiederholungen erkennt die App beim Öffnen wieder.

## Grafischer Editor und Watt
- **Geplant wird in Watt.** Neue Workouts und Kopien behalten ihre Watt, auch wenn sich die FTP ändert. „% der FTP“ gibt es nur noch auf Wunsch, je Workout im Editor.
- Importierte Workouts passen sich weiter der FTP an, angezeigt werden sie in Watt. Eigene Workouts aus 1.1 behalten ihre bisherige Art, bis man sie umstellt.
- **Anzeige und Mitwachsen sind getrennt:** Der Editor öffnet jedes Workout in Watt, auch importierte. „Watt / % FTP“ neben den Feldern ändert nur die Eingabe. Ob ein Workout der FTP folgt, regelt das Häkchen „Watt anpassen, wenn sich meine FTP ändert“.
- Gespeichert bleiben Anteile. `fest_ftp` hält fest, auf welche FTP sie sich beziehen; der Kern rechnet beim Lesen um. Alte Daten bleiben so lesbar.
- Leistungszonen im Profil bleiben Prozentgrenzen, weil sie mit der FTP wandern sollen. Die Watt stehen daneben.
- Ziehen am Block: hoch und runter ändert die Last, seitwärts den Platz, die rechte Kante die Dauer. Raster 5 W, mit Umschalt 1 W. Eine Wiederholung wandert als Ganzes.

## Schalten
- 21 Gänge, neutral ist Gang 11. Der Trainer bekommt die Steigung, die sich mit dieser Übersetzung am Pedal ergäbe. Angezeigte Steigung bleibt gleich, Tempo und Strecke rechnen den Gang mit.
- Bei fester Zielleistung verstellen H und R die Intensität, weil Gänge dort nichts bewirken.
- Lenkertasten: nur das offene OpenBikeControl. Beide Tasten zugleich: neutraler Gang.

## Trainer ohne FTMS
- Hat ein Gerät FTMS, nimmt die App immer FTMS, danach Tacx, danach Wahoo.
- Diese Trainer melden keine Grenzen. Feste Grenzen: 50 bis 400 W, höchstens halber Widerstand.
- Sie bestätigen Befehle nicht verlässlich. Ein Befehl gilt, solange kein Fehler zurückkommt. Bei einem Fehler pausiert die Fahrt und der Widerstand geht auf null.
- Neue Zielleistung an ältere Wahoo-Trainer höchstens alle 2 s; die Freigabe geht sofort hinaus.
- Tacx-Prüfsumme: Die zwei Quellen widersprechen sich. Gewählt ist XOR über alle Bytes, wie bei ANT üblich.

## Sensoren und Dateien
- RR-Intervalle nur vom gewählten Pulsgeber und nur während der Fahrt, nicht in Pausen. Ausreißer werden nicht bereinigt.
- Kerntemperatur ist voreingestellt sichtbar, wenn ein CORE verbunden ist. Hauttemperatur lässt sich im Profil einschalten; sie wird gespeichert, steht aber nicht in der FIT-Datei, weil deren Profil dafür kein passendes Feld hat.
- In der FIT-Datei stehen Steigung und Temperatur nur, wenn es sie gab.

## Browser ohne Internet
- Eine neue Version lädt im Hintergrund und übernimmt nur beim Start der App, nie während sie läuft.

## Gestaltung „Südtiroler Pass“
- **Kräftige Farbe heißt immer Leistungszone**, nach den Grenzen im Profil. Flächen, Knöpfe und Schrift sind neutral. Abweichungen vom Ziel zeigen Pfeil und Text statt Farbe.
- Hinter der App liegt ein gezeichnetes Panorama (`app/ui/pass.py` erzeugt `public/pass-hell.svg` und `pass-dunkel.svg`). Der Pass ist frei erfunden. Jede Seite zeigt eine andere Stelle, beim Wechsel gleitet das Bild dorthin. Bei „Bewegung reduzieren“ springt es.
- Ein Schleier dämpft den Pass: am Start gar nicht, auf Listenseiten und beim Fahren gut zur Hälfte. Stellen und Schleier stehen in `teile/Pass.svelte`.
- In der Fahrt läuft die gefahrene Leistung als Linie über den Plan. Der Kern liefert sie als `spur` mit höchstens etwa 400 Werten; nach dem Überspringen reißt sie ab.
- Schrift Archivo statt Geist, eine Datei für alle Breiten und Stärken.

## Zwift Cog und Click
- **Der linke Teil und Zwifts Sperre:** Der zweiteilige Click sperrt links nach kurzer Zeit, wenn Zwift ihn nicht regelmäßig freigibt. Andere Projekte melden sich dafür mit dem Zwift-Konto als „Zwift-Spiel“ an oder starten den Click jede Minute neu. Beides bauen wir nicht: Das eine braucht das Zwift-Passwort und eine inoffizielle Schnittstelle, das andere unterbricht die Tasten für Sekunden. Stattdessen erkennt die App die Sperre, sagt es, und B rechts schaltet immer leichter.
- **Belegung:** + schwerer, − und B leichter, Y Mitte, ↑ ↓ Steigung oder Watt, A und ← Pause, Z und → Überspringen oder neue Runde.
- **Doppelte Meldung:** Der linke Teil reicht Tasten des rechten bis zu 200 ms später weiter. Derselbe Druck von einem anderen Teil zählt 500 ms lang nicht.
- **Schlafen:** Während der Fahrt hält die App den Click wach und verbindet ihn nach dem Aufwachen sofort neu. Ohne Fahrt darf er nach 10 Minuten schlafen (Knopfzelle).
- **Trainer mit Zwifts Dienst** gelten nie als Click; dort bleibt dieser Dienst ungeöffnet.

## Eigene Gruppen, leere Bibliothek
- Die App bringt keine Workouts mehr mit. Die alten leben nur als Testdaten in `kern/tests/daten/workouts.json`.
- Das geschätzte Trainingsziel (Erholung, Grundlage, Schwelle, VO₂max) ist entfallen. Zonenfarben bleiben.
- Gruppen stehen als eine Liste mit Namen und Workout-Kennungen in den Einstellungen (`gruppen`). Workouts bleiben davon unberührt, eine gelöschte Gruppe löscht nie ein Workout.

## Vorführung (`?demo`)
- Der Zusatz `?demo` an der Adresse startet mit simulierten Geräten und Beispiel-Workouts in einem eigenen Speicher. Die normale App bleibt leer und unberührt. `&tempo=20` lässt die simulierte Zeit schneller laufen.
