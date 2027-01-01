# Entscheidungen und ihre Gründe

Warum Tornante sich so verhält, wie es sich verhält.

## Technik
- **Eine Schnittstelle:** Der Kern bekommt Eingaben als JSON und antwortet mit Ansicht und Wirkungen (verbinden, schreiben, speichern, Ton). Browser und App führen nur aus. Darum verhalten sich beide gleich.
- **Kein `wasm-bindgen`:** drei eigene Funktionen genügen.
- **Speicher:** dieselben Schlüssel-Wert-Tabellen in IndexedDB und SQLite. Messwerte werden in Stücken zu 60 Punkten gesichert.
- **Mac:** Der Kern läuft in einem eigenen Faden und braucht das Fenster nicht. Während der Fahrt bleibt der Bildschirm an. Beim Beenden nimmt die App erst den Widerstand zurück (höchstens 4 Sekunden).
- **Windows:** dieselbe App aus demselben Code, `app/mac` enthält beide. Eigen sind nur das Wachhalten, Spotify, der Installer und die Sperre gegen einen zweiten Start: Zwei Apps würden um Trainer und Speicher streiten. Der Installer braucht keine Adminrechte. Er ist nicht signiert, deshalb warnt Windows beim ersten Start.
- **Linux, Android, iOS:** dieselbe Hülle wie Mac und Windows. Ein AppImage gibt es nicht, weil es fremde Bibliotheken unter LGPL mitliefern würde.
- **iPhone und iPad nur im Querformat** (Wunsch des Nutzers): Beim Fahren steht das Gerät quer am Lenker. Auf dem iPad braucht das den Schlüssel `UIRequiresFullScreen`, den Apple ausmustert. Ab dem SDK von iOS 27 lässt sich das Fenster auf dem iPad trotzdem verkleinern ([TN3192](https://developer.apple.com/documentation/technotes/tn3192-migrating-your-app-from-the-deprecated-uirequiresfullscreen-key)). Android bleibt drehbar.
- **Die Ränder für Kamera und Gestenbalken** kommen auf iPhone und iPad vom Fenster statt aus `env(safe-area-inset-…)`. Das WebView meldete im Simulator nach dem Start im Querformat weiter die Ränder vom Hochformat.
- **Unsignierte Apps** für iPhone, iPad, Apple TV und Samsung liegen dem Release bei, weil eine fertige Signatur ein Konto beim Hersteller braucht (bei Apple kostenpflichtig). Wer sie installiert, signiert sie mit dem eigenen Konto.
- **TestFlight** lädt `.github/workflows/testflight.yml` hoch, sobald sich `app/mac/testflight.txt` ändert. Xcode signiert über den Schlüssel für App Store Connect, darum liegt kein Zertifikat im Repo.
- **Android** hält die Fahrt mit einem Vordergrunddienst am Leben, wenn der Bildschirm ausgeht oder eine andere App vorn ist. Am Fernseher wandert das Steuerkreuz zwischen den Knöpfen. Eine Lücke bleibt: Die WebView von Android holt ihre Emoji-Schrift bei den Play-Diensten, und Android beendet die App mit, sobald diese sich aktualisieren (im Emulator beobachtet). Abschalten lässt sich das nicht; die Fahrt ist beim nächsten Start noch da und lässt sich fortsetzen.
- **Apple TV:** tvOS kennt keinen WebView, deshalb eine eigene Oberfläche in SwiftUI auf demselben Kern. Ohne Dateien und fast ohne Tippen: Workouts und Fahrten gehen über eine Seite im Heimnetz, deren zufällige Adresse nur der Bildschirm zeigt. tvOS darf Daten bei Platzmangel löschen; die App sagt das.
- **LG und Samsung:** Beide haben kein Web Bluetooth, aber eigene Schnittstellen, LG ab webOS 24, Samsung nicht auf jedem Modell. Sie bekommen dieselbe Form wie Web Bluetooth, damit Verbinden und Schreiben nur einmal existieren. Module lädt Chromium nicht über `file://`, darum ein einziges Skript.
- **Verlassen am Fernseher hält an und löst die Last**, auch auf dem Apple TV: Im Hintergrund kappen die Systeme die Verbindung.
- **LG dunkelt nach 30 Minuten ohne Tastendruck die Oberfläche ab.** Länger erlaubt LG es Apps ohne Video nicht. Was die Fahrt dann macht, ist an keinem Gerät geprüft.
- **Name:** „Tornante“, italienisch für Kehre. Bis Version 1.1 hieß die App „Indoor Cycling“; Kennung `local.indoor-cycling`, SQLite-Datei und IndexedDB heißen weiter so. Wer die Kennung ändert, bekommt einen leeren Datenordner.

## Trainer und Sicherheit
- **Widerstand zurücknehmen** heißt: leichteste Vorgabe der Betriebsart, dann Zurücksetzen des Trainers.
- Höchstens ein Befehl gleichzeitig, 3 s Frist, eine Wiederholung, mindestens 250 ms Abstand.
- Meldet der Trainer keinen Leistungsbereich, gibt es kein ERG.
- Nach einem Abbruch des Trainers pausiert die Fahrt. Weiter geht es erst nach „Weiter“.
- Eine Zeitlücke über 10 s (etwa Ruhezustand) führt zur Pause.
- **ERG-Schutz:** Fällt die Trittfrequenz unter 70 % der gewohnten (oder der niedrigeren geplanten), höchstens aber unter 50, sinkt das Ziel auf 60 % und kehrt nach der Erholung über 5 s zurück. Eine feste Grenze machte Kraftausdauer mit 48 Umdrehungen unmöglich. Ohne Trittfrequenz entscheidet das Tempo.
- **Anfahren:** Nach Start und „Weiter“ beginnt die Last bei 60 % und steht nach 2 s ganz, sobald getreten wird. So steht niemand mit voller Last im Stand.
- **Uhr und Last warten auf den Tritt.** 3 s nach dem letzten Messwert über null hält die Fahrt an und setzt beim Treten von selbst fort. Bergab rollen zählt außerhalb von ERG als Fahren. Ein zweites „Weiter“ fährt trotz fehlendem Tritt, etwa bei einem stummen Sensor. Liefert kein Gerät Trittfrequenz oder Leistung, läuft die Uhr immer. Alle anderen Pausen enden nur mit „Weiter“; kommt während des Stillstands ein Abbruch dazu, gilt der.
- **Abgleich mit den Pedalen:** Misst ein anderes Gerät die Leistung, bekommt der Trainer im ERG so viel mehr oder weniger Ziel, dass dort der Zielwert steht. Gemittelt über 30 s, höchstens ±15 %, erst ab 2 % Unterschied. Am 28.12.2026 mit Van Rysel und Rally-Pedalen gefahren und für gut befunden, ohne Messreihe.
- Bestätigt der Trainer nach „Beenden“ die Entlastung nicht, bleibt eine Warnung stehen, bis man sie gelesen hat.
- Losfahren ohne Trainer ist erlaubt, mit Hinweis.

## Werte und Anzeige
- Leistung angezeigt als Mittel über 3 s (einstellbar), gespeichert als Mittel über 1 s.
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
- 21 Gänge, neutral ist Gang 11. Der Trainer bekommt die Steigung, die sich mit dieser Übersetzung am Pedal ergäbe. Angezeigte Steigung bleibt gleich.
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

## Fahrbildschirm
- **In der Mitte steht unter der Leistung, was gerade zählt:** im Workout die Restzeit des Abschnitts, beim freien Fahren der Gang, ohne Schaltung die Fahrzeit. Oben rechts steht der nächste Abschnitt; er war vorher unter „Mehr Werte“ versteckt.
- **Das Trittfrequenz-Ziel steht direkt unter der Trittfrequenz** (Wunsch des Nutzers), mit Haken oder Pfeil. Bis 5 rpm daneben gilt als getroffen. Vorher stand es klein und grau neben dem Wattziel und war beim Fahren nicht zu sehen. „danach“ nennt das nächste Ziel.
- **Tempo und Strecke kommen aus der Leistung**, dem Gewicht im Profil und der Steigung, nicht von der Rolle. Bei fester Zielleistung hängt deren Tempo nur vom Gang ab: 200 W ergaben 47 km/h. Angenommen sind 8 kg fürs Rad, Rollwiderstand 0,004, cwA 0,32 m² und Luft auf Meereshöhe, also Hände am Bremsgriff; 200 W mit 81 kg sind damit rund 34 km/h. Ohne Leistung zählt der Tempo-Sensor. Schon gespeicherte Fahrten bleiben, wie sie sind.
- **Alle Knöpfe bleiben beim Fahren sichtbar** (Wunsch des Nutzers). Früher blieb nach 6 Sekunden nur „Pause“ stehen. „Pause“ steht weiter in der Mitte und bewegt sich nie.
- **Freie Fahrt zeichnet ihre Leistung** wie den Plan eines Workouts. Das Bild fasst mindestens zehn Minuten und füllt sich von links. Die Farbe folgt einem kurzen Mittel, sonst entstünde an einer Zonengrenze ein Strichcode.

## Leistung anzeigen
- **Die große Zahl ist ein Mittelwert über 1 bis 30 Sekunden**, voreingestellt 3. Pedale messen jeden Tritt und springen stärker als ein Trainer. Ändern lässt sich das nur im Profil; eine Auswahl beim Fahren wollte der Nutzer nicht. „Im Ziel“, Zone und W/kg folgen derselben Zahl.
- Nach einem neuen Ziel zählt nur, was seitdem gefahren wurde, sonst zeigte ein langes Mittel noch den alten Abschnitt.
- Aufgezeichnet wird unverändert jede Sekunde.

## Last nach Pausen
- **Nach einer Pause steht das volle Ziel zwei Sekunden nach dem ersten Tritt**, beginnend bei 60 %. Die früheren zehn Sekunden waren dem Nutzer viel zu langsam. Nach einem Einbruch der Trittfrequenz dauert es fünf.

## Nach dem Workout
- **Die Fahrt läuft frei weiter, bis der Nutzer sie beendet.** Das Ziel fällt dabei auf höchstens die halbe FTP: Wer nach einem harten Schluss nur ausrollen will, soll nicht gegen die Last kämpfen. Endet das Workout auf einer Steigung, geht es auf ebener Straße im selben Gang weiter.
- Das freie Stück ist eine eigene Runde. Wer absteigt, wird wie immer angehalten und entlastet.

## Zwift Cog und Click
- **Der linke Teil und Zwifts Sperre:** Der zweiteilige Click sperrt links nach kurzer Zeit, wenn Zwift ihn nicht regelmäßig freigibt. Andere Projekte melden sich dafür mit dem Zwift-Konto als „Zwift-Spiel“ an oder starten den Click jede Minute neu. Beides bauen wir nicht: Das eine braucht das Zwift-Passwort und eine inoffizielle Schnittstelle, das andere unterbricht die Tasten für Sekunden. Stattdessen erkennt die App die Sperre, sagt es und gibt dem rechten Teil eine Ersatzbelegung.
- **Jede Taste hat beim Fahren genau eine Funktion, jede Funktion genau eine Taste.** Kein Umschalten, und Mehrfachdruck nur bei Z. Links: − leichter, ↑ Betriebsart, ↓ mehr Werte, → überspringen (frei: neue Runde), ← Überspringen zurücknehmen. Rechts: + schwerer, A Pause und Weiter, B beenden mit Rückfrage, Y Musik an und aus, Z nächster Titel, zweimal schnell Z voriger Titel (Wunsch des Nutzers). Die vorige Belegung (Z mehrfach drücken, Y schaltet fünf Sekunden auf Musik, B wie −) war dem Nutzer zu kompliziert.
- Die Liste steht nur in `click::BELEGUNG`. Tastenzeichen und Anleitung lesen sie aus der Ansicht und können nicht davon abweichen.
- **Ersatz, solange der linke Teil gesperrt oder nicht verbunden ist:** + schwerer, B leichter, A Pause, Z überspringen, Y Musik. Ein Teil, der nur schläft, ändert die Belegung nicht.
- **Lauter und Leiser haben eigene Tasten** (Wunsch des Nutzers): Ist ein Player verbunden, dessen Lautstärke sich stellen lässt, gehören ihnen ↑ und ↓. Betriebsart und mehr Werte ändert man beim Fahren selten; sie gehen dann auf dem Bildschirm und mit M und W. Ohne Player behalten ↑ und ↓ diese beiden Funktionen. Im Player stehen Lautsprecher statt + und −, sonst sieht es aus, als lägen Lautstärke und Gang auf derselben Taste.
- Ohne Taste bleibt in der Betriebsart Steigung oder Widerstand der Grundwert: Zehn Tasten reichen nicht für alles, und die Gänge verändern dort dasselbe.
- **Zweimal Z:** Ein einzelner Druck wartet 400 ms auf einen zweiten, bevor der nächste Titel kommt. Sofort zu springen und danach zurückzunehmen wäre hörbar und bei vielen Spielern unzuverlässig, weil „zurück“ dort oft erst an den Titelanfang springt. In der Ersatzbelegung überspringt Z weiter sofort den Abschnitt.
- **Doppelte Meldung:** Der linke Teil reicht Tasten des rechten bis zu 200 ms später weiter. Derselbe Druck von einem anderen Teil zählt 500 ms lang nicht.
- **Schlafen:** Während der Fahrt hält die App den Click wach und verbindet ihn nach dem Aufwachen sofort neu. Ohne Fahrt darf er nach 10 Minuten schlafen (Knopfzelle).
- **Trainer mit Zwifts Dienst** gelten nie als Click; dort bleibt dieser Dienst ungeöffnet.

## Überspringen und zurück
- **„Zurück“ führt genau an die Stelle vor dem letzten Überspringen**, auch nach mehreren Sprüngen, Minuten später und nach einem Absturz. Der Knopf erscheint erst, wenn es etwas zurückzunehmen gibt.
- Was dazwischen gefahren wurde, bleibt in Fahrzeit und FIT-Datei. Nur im Plan verschwindet die Linie, sonst liefe sie doppelt.
- Nach dem letzten Abschnitt endet nur das Workout, nicht die Fahrt. Deshalb braucht auch dort niemand eine Rückfrage, und „Zurück“ führt selbst aus dem freien Weiterfahren noch ins Workout.

## Tasten auf dem Bildschirm
- **Ist ein Click verbunden, steht an jedem Knopf der Fahrt seine Taste.** Ohne Click erscheint nichts davon.
- **Menüs und Rückfragen** gehen auch, während die Fahrt läuft. Solange eines offen ist, wirkt keine Taste aufs Rad (`click_auswahl`); die Oberfläche meldet dem Kern Öffnen und Schließen.
- **Überall außer beim Fahren** wandert eine Marke: + und − wählen, A drückt, B geht zurück. Auf den Hauptseiten wechseln ← und → die Seite. In Rückfragen steht die Marke nie auf dem Löschen.
- **Im Workout-Editor ist die Bedienung mit dem Click aus** (Wunsch des Nutzers): Dort sitzt man am Rechner. Auch Text, Zahlen und die Datei- und Gerätewahl des Browsers brauchen Maus oder Tastatur.
- Der ältere Click hat nur + und −. Damit lässt sich schalten, aber nichts auswählen.

## Musik
- **Der Player zeigt und steuert, was auf dem Rechner gerade spielt**, egal ob Spotify, Apple Music oder ein Video im Browser. Welche App das ist, entscheidet das System, wie bei den Medientasten der Tastatur. Zuerst ging nur Spotify; das war dem Nutzer zu eng.
- **Windows** hat dafür die Mediensteuerung, samt Bild.
- **Mac:** Apple bietet keine dokumentierte Schnittstelle. Die App fragt MediaRemote, das zu macOS gehört und seit macOS 15.4 nur noch Apples eigenen Programmen antwortet. Deshalb läuft `musik.js` in `osascript` neben der App. Ein Update von macOS kann das jederzeit beenden; dann meldet der Player „nicht verfügbar“, das Training läuft weiter.
- Das Bild liefert dieser Weg nicht. Von Spotify holt die App es über ein Apple-Event (macOS fragt einmal), sonst zeigt sie das Symbol der App. Das Fenster lädt Bilder nur aus der App selbst (`huelle`) und von Spotifys Bildservern; andere Adressen verwirft der Kern.
- **Lauter und Leiser stellen die Lautstärke des Geräts.** Eine eigene je App gibt es auf dem Mac nicht für alle.
- Die App sieht erst nach, wenn der Nutzer die Musik verbindet, speichert nichts davon und öffnet nie von selbst einen Spieler.
- **Der Player ist nur zu sehen, wenn etwas läuft** (Wunsch des Nutzers). Nach dem Anhalten bleibt er 30 Sekunden stehen, damit man gleich fortsetzen kann. Danach holt ihn die Musiktaste am Click oder die Musik-App zurück.
- Er steht nur auf dem Fahrbildschirm: groß in der Ecke, in kleinen Fenstern als Zeile unter der Überschrift.
- Demo und Prüfungen nutzen einen nachgebauten Spieler mit erfundenen Titeln.

## Sprachen
- **Deutsch, Englisch, Französisch, Italienisch und Spanisch.** Voreingestellt ist die Sprache des Systems, gewählt wird im Profil. Kennt die App die Systemsprache nicht, zeigt sie Englisch.
- **Der deutsche Text ist der Schlüssel.** So bleibt der Code lesbar, und eine fehlende Übersetzung fällt schon beim Prüfen auf statt beim Nutzer. Eine Bibliothek braucht es dafür nicht.
- Hinweise, Fehler und Abschnittsnamen entstehen im Kern und werden dort übersetzt. Er nennt der Oberfläche auch die geltende Sprache, deshalb sind beide nie verschieden.
- Umschalten wirkt sofort, auch während einer Fahrt. Namen von Fahrten und Workouts gehören dem Nutzer und bleiben, wie sie gespeichert sind.
- Zahlen und Datum folgen der Sprache und der Region des Systems.
- Die Übersetzungen hat noch niemand mit der jeweiligen Muttersprache geprüft.

## Eigene Gruppen, leere Bibliothek
- Die App bringt keine Workouts mehr mit. Die alten leben nur als Testdaten in `kern/tests/daten/workouts.json`.
- Das geschätzte Trainingsziel (Erholung, Grundlage, Schwelle, VO₂max) ist entfallen. Zonenfarben bleiben.
- Gruppen stehen als eine Liste mit Namen und Workout-Kennungen in den Einstellungen (`gruppen`). Workouts bleiben davon unberührt, eine gelöschte Gruppe löscht nie ein Workout.

## Passt auf jeden Bildschirm
- **Hineinzoomen ist aus** (Wunsch des Nutzers). Beim Fahren verrutscht sonst der Bildschirm. Eine größere Systemschrift gilt auf Android weiter, aber höchstens 15 % größer, mehr passt auf kleinen Handys nicht neben die Knöpfe.
- **Beim Fahren bleiben die Knöpfe immer frei.** Wird es zu voll, werden zuerst die Zahlen schmaler. Dann weichen der Reihe nach Plan, „Mehr Werte“, weitere Hinweise, Überschrift und Player. Leistung, Zeit, Puls und Trittfrequenz bleiben stehen.
- `pruefung/grenzen.mjs` sucht das mit erfundenen Extremwerten auf 21 Bildschirmgrößen in Deutsch und Französisch, der Sprache mit den längsten Wörtern.

## Erster Start
- Wer die App zum ersten Mal öffnet, sieht drei Schritte: Trainer verbinden, FTP eintragen, losfahren. Mit dem ersten Workout, der ersten Fahrt oder der eigenen FTP verschwinden sie.
- „Testversion“ steht dort und im Profil, solange `.github/release.md` mit `**Test version` beginnt.

## Vorführung (`?demo`)
- Der Zusatz `?demo` an der Adresse startet mit simulierten Geräten und Beispiel-Workouts in einem eigenen Speicher. Die normale App bleibt leer und unberührt. `&tempo=20` lässt die simulierte Zeit schneller laufen.
