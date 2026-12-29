// Alle sichtbaren Texte in beiden Sprachen. Fehlt auf Englisch einer, meldet ihn die Typprüfung.
import type { Taste } from './click.ts';
export type Sprache = 'de' | 'en';
export type Antwort = 'fertig' | 'ungueltig' | 'fehlt' | 'ausfall' | 'offline';
type Tasten = Record<Taste, string>;

const de = {
  seite: {
    titel: 'Tornante: Aufsteigen. Losfahren.',
    beschreibung: 'Die einfache Trainings-App für deinen Smarttrainer. Kostenlos, ohne Konto, für Mac, Windows und Browser. Gemacht in Österreich.',
    bild: 'Tornante: ein Bergpass und eine laufende Fahrt bei 250 Watt',
  },
  kopf: { seite: 'Seite', demo: 'Demo', laden: 'Laden', andere: 'English', github: 'Quellcode auf GitHub' },
  tal: {
    zeile1: 'Aufsteigen.', zeile2: 'Losfahren.',
    text: 'Tornante ist eine einfache Trainings-App für deinen Computer. Sie stellt am Smarttrainer den Widerstand ein, du trittst. Kostenlos und ohne Konto.',
    mac: 'Für den Mac laden', windows: 'Für Windows laden', demo: 'Demo ausprobieren', herkunft: 'Gemacht in Österreich',
    ziel: (w: number, drin: boolean) => `Ziel ${w} W${drin ? ', im Ziel' : ''}`, von: 'von', pause: 'Pause', weiter: 'Weiter', workout: 'Schwelle 4 × 8',
    bild: 'Vorgeführte Fahrt: Schwelle 4 × 8 Minuten bei 250 Watt, die gefahrene Leistung läuft als Linie über den Plan',
    schritte: [
      ['App laden', 'Für Mac oder Windows. Oder ohne Installation in Chrome und Edge.'],
      ['Trainer verbinden', 'Per Bluetooth. Einmal in der Liste auswählen, fertig.'],
      ['Treten', 'Workout wählen und losfahren. Um den Widerstand kümmert sich die App.'],
    ],
  },
  anmeldung: {
    frage: 'Sag mir, wenn die Online-Version startet', platz: 'deine@mail.at', eintragen: 'Eintragen', moment: 'Einen Moment', falle: 'Dieses Feld leer lassen',
    wofuer: 'Du bekommst nur Mails zur Online-Version und kannst dich jederzeit abmelden.', mehr: 'Datenschutz',
    antwort: {
      fertig: 'Schau in dein Postfach und bestätige deine Adresse.', ungueltig: 'Diese E-Mail-Adresse sieht nicht richtig aus.', fehlt: 'Die Anmeldung ist noch nicht eingerichtet.',
      ausfall: 'Das hat gerade nicht geklappt. Versuch es bitte in ein paar Minuten noch einmal.', offline: 'Keine Verbindung. Versuch es bitte noch einmal.',
    } satisfies Record<Antwort, string> as Record<Antwort, string>,
  },
  editor: {
    titel: 'Bau dir dein Training.', text: 'Zieh einen Block nach oben für mehr Watt und zur Seite für mehr Zeit.', weiter: 'Im vollen Editor weitermachen',
    leistung: 'Leistung Block', dauer: 'Dauer Block', zusammen: 'Zusammen',
  },
  click: {
    titel: 'Steuern mit dem Zwift Click.', text: 'Jede Taste macht genau eine Sache. Drück sie einfach durch.',
    gang: 'Gang', von: 'von', anfang: 'Drück eine Taste am Click',
    name: { plus: 'Plus', minus: 'Minus', hoch: 'Pfeil hoch', runter: 'Pfeil runter', links: 'Pfeil links', rechts: 'Pfeil rechts', y: 'Y', z: 'Z', a: 'A', b: 'B' } as Tasten,
    tut: { plus: 'Schwerer schalten', minus: 'Leichter schalten', hoch: 'Betriebsart wechseln', runter: 'Mehr Werte zeigen', links: 'Doch nicht überspringen', rechts: 'Abschnitt überspringen', y: 'Musik an und aus', z: 'Nächster Titel', a: 'Pause und weiter', b: 'Fahrt beenden' } as Tasten,
  },
  musik: {
    titel: 'Blöder Song? Drück Z.', text: 'Klappt mit Spotify, Apple Music und YouTube, in der App für Mac und Windows.',
    laeuft: 'Wiedergabe läuft', steht: 'Musik angehalten',
  },
  plan: {
    titel: 'Das ist erst der Anfang.', text: 'Teste jetzt die lokale App. Gefällt sie euch, bauen wir daraus die große Version.',
    jetzt: ['Jetzt: die lokale App', 'Läuft auf deinem Computer oder im Browser', 'Deine Fahrten bleiben bei dir', 'Kostenlos, ohne Konto und Open Source'],
    dann: ['Geplant: die Vollversion', 'Online und auf allen Plattformen, auch am Handy', 'Verbunden mit Strava, Garmin und mehr', 'Deine Fahrten auf jedem Gerät'],
    bescheid: 'Gib mir Bescheid, wenn sie startet',
  },
  laden: {
    titel: 'Laden und losfahren.', sprachen: 'Die App gibt es auf Deutsch, Englisch, Französisch, Italienisch und Spanisch.', erster: 'Beim ersten Start',
    mac: 'Ab macOS 13, unter 10 MB.', macSchritte: ['Entpacken und in den Ordner „Programme“ legen.', 'Öffnen. macOS blockiert den ersten Start, weil die App nicht von Apple beglaubigt ist.', 'Unter Systemeinstellungen, Datenschutz & Sicherheit auf „Dennoch öffnen“ klicken.'],
    windows: 'Für 64-Bit-Windows, unter 10 MB.', windowsSchritte: ['Den Installer öffnen. Windows warnt davor, weil er nicht signiert ist.', '„Weitere Informationen“ und dann „Trotzdem ausführen“ wählen.'], windowsNeu: 'Die Windows-App ist neu und bisher nur mit simulierten Geräten geprüft.',
    browser: 'In Chrome oder Edge am Computer, ohne Installation. Safari und Firefox können nur die Demo.', oeffnen: 'App öffnen',
    offen: 'Open Source unter AGPL-3.0. Deine Fahrten kannst du als FIT-Datei exportieren.',
    geraete: 'Passt mein Trainer?',
    liste: [
      ['Smarttrainer', 'Alle mit Bluetooth FTMS, das können fast alle neueren'], ['Tacx und ältere Wahoo-Trainer', 'Auch ohne FTMS, höchstens 400 W'],
      ['Leistungsmesser, Pulsgurt, Trittfrequenz', 'Alle mit Bluetooth, ANT+ geht nicht'], ['Zwift Click', 'Alte und neue Bauart. Ohne Zwift sperrt sich bei der neuen der linke Teil nach einer Weile, dann übernimmt der rechte das Wichtigste.'],
      ['Mehr', 'Lenkertasten mit OpenBikeControl und der Temperatursensor CORE'],
    ],
    ehrlich: 'Tornante ist jung. An echten Geräten gefahren ist bisher nur die Mac-App, mit einem Trainer von Van Rysel, Garmin Rally, HRM 600 und dem neuen Zwift Click. Du hast etwas anderes?', bericht: 'Erzähl, wie es läuft.',
  },
  ende: {
    mit: 'Sei von Anfang an dabei.', ohne: 'Sieh dir an, wie es entsteht.', ohneText: 'Der ganze Quellcode liegt offen auf GitHub.',
    fuss: 'Fuß', impressum: 'Impressum', datenschutz: 'Datenschutz',
    marken: 'Tornante ist ein unabhängiges Projekt und steht in keiner Verbindung zu Zwift, Strava, Garmin, Spotify oder anderen genannten Marken. Die Namen gehören ihren Inhabern und beschreiben nur, womit die App zusammenarbeitet oder zusammenarbeiten soll.',
  },
  stand: {
    danke: ['Fast geschafft.', 'Schau in dein Postfach und bestätige deine Adresse.'], bestaetigt: ['Du bist dabei.', 'Du bekommst eine Mail, sobald die Online-Version startet.'],
    adresse: ['Das hat nicht geklappt.', 'Diese E-Mail-Adresse sieht nicht richtig aus. Geh zurück und versuch es noch einmal.'], fehler: ['Das hat nicht geklappt.', 'Geh zurück und versuch es bitte in ein paar Minuten noch einmal.'],
  } as Record<string, string[]>,
  verirrt: { titel: 'Falsch abgebogen.', text: 'Diese Seite gibt es nicht.', kaputt: 'Da ging etwas schief.', nochmal: 'Versuch es bitte noch einmal.' },
};

const en: typeof de = {
  seite: {
    titel: 'Tornante: Get on. Ride.',
    beschreibung: 'The simple training app for your smart trainer. Free, no account, for Mac, Windows and the browser. Made in Austria.',
    bild: 'Tornante: a mountain pass and a ride in progress at 250 watts',
  },
  kopf: { seite: 'Page', demo: 'Demo', laden: 'Download', andere: 'Deutsch', github: 'Source code on GitHub' },
  tal: {
    zeile1: 'Get on.', zeile2: 'Ride.',
    text: 'Tornante is a simple training app for your computer. It sets the resistance on your smart trainer, you pedal. Free, no account needed.',
    mac: 'Download for Mac', windows: 'Download for Windows', demo: 'Try the demo', herkunft: 'Made in Austria',
    ziel: (w, drin) => `Target ${w} W${drin ? ', on target' : ''}`, von: 'of', pause: 'Pause', weiter: 'Resume', workout: 'Threshold 4 × 8',
    bild: 'Sample ride: threshold 4 × 8 minutes at 250 watts, with the power ridden drawn as a line over the plan',
    schritte: [
      ['Download the app', 'For Mac or Windows. Or use it in Chrome or Edge with nothing to install.'],
      ['Connect your trainer', 'Over Bluetooth. Pick it from the list once, done.'],
      ['Pedal', 'Choose a workout and go. The app takes care of the resistance.'],
    ],
  },
  anmeldung: {
    frage: 'Tell me when the online version launches', platz: 'you@mail.com', eintragen: 'Sign up', moment: 'One moment', falle: 'Leave this field empty',
    wofuer: 'You only get emails about the online version and can unsubscribe at any time.', mehr: 'Privacy',
    antwort: {
      fertig: 'Check your inbox and confirm your address.', ungueltig: 'This email address does not look right.', fehlt: 'Sign-up is not set up yet.',
      ausfall: 'That did not work just now. Please try again in a few minutes.', offline: 'No connection. Please try again.',
    },
  },
  editor: {
    titel: 'Build your own workout.', text: 'Drag a block up for more watts, or sideways for more time.', weiter: 'Continue in the full editor',
    leistung: 'Power block', dauer: 'Duration block', zusammen: 'Total',
  },
  click: {
    titel: 'Control it with Zwift Click.', text: 'Every button does exactly one thing. Go ahead, press them all.',
    gang: 'Gear', von: 'of', anfang: 'Press a button on the Click',
    name: { plus: 'Plus', minus: 'Minus', hoch: 'Up arrow', runter: 'Down arrow', links: 'Left arrow', rechts: 'Right arrow', y: 'Y', z: 'Z', a: 'A', b: 'B' },
    tut: { plus: 'Shift harder', minus: 'Shift easier', hoch: 'Change ride mode', runter: 'Show more data', links: 'Undo the skip', rechts: 'Skip this interval', y: 'Music on and off', z: 'Next track', a: 'Pause and resume', b: 'End the ride' },
  },
  musik: {
    titel: 'Bad song? Press Z.', text: 'Works with Spotify, Apple Music and YouTube, in the app for Mac and Windows.',
    laeuft: 'Music is playing', steht: 'Music paused',
  },
  plan: {
    titel: 'This is just the start.', text: 'Try the local app now. If people like it, it grows into the full version.',
    jetzt: ['Now: the local app', 'Runs on your computer or in the browser', 'Your rides stay with you', 'Free, no account, open source'],
    dann: ['Planned: the full version', 'Online and on every platform, phones included', 'Connected to Strava, Garmin and more', 'Your rides on every device'],
    bescheid: 'Tell me when it launches',
  },
  laden: {
    titel: 'Download and ride.', sprachen: 'The app speaks English, German, French, Italian and Spanish.', erster: 'First start',
    mac: 'macOS 13 or later, under 10 MB.', macSchritte: ['Unzip it and move it to your Applications folder.', 'Open it. macOS blocks the first start because the app is not notarized by Apple.', 'In System Settings, Privacy & Security, click “Open Anyway”.'],
    windows: 'For 64-bit Windows, under 10 MB.', windowsSchritte: ['Open the installer. Windows shows a warning because it is not signed.', 'Choose “More info”, then “Run anyway”.'], windowsNeu: 'The Windows app is new and has only been tested with simulated devices.',
    browser: 'In Chrome or Edge on a computer, nothing to install. Safari and Firefox can only run the demo.', oeffnen: 'Open the app',
    offen: 'Open source under AGPL-3.0. You can export your rides as FIT files.',
    geraete: 'Does my trainer work?',
    liste: [
      ['Smart trainers', 'All with Bluetooth FTMS, which most newer ones have'], ['Tacx and older Wahoo trainers', 'Also without FTMS, up to 400 W'],
      ['Power meters, heart rate straps, cadence', 'All with Bluetooth, ANT+ is not supported'], ['Zwift Click', 'Old and new version. Without Zwift, the left half of the new one locks after a while, and the right half takes over the essentials.'],
      ['More', 'Handlebar buttons with OpenBikeControl and the CORE temperature sensor'],
    ],
    ehrlich: 'Tornante is young. So far only the Mac app has been ridden with real devices: a Van Rysel trainer, Garmin Rally, HRM 600 and the new Zwift Click. Got something else?', bericht: 'Tell us how it goes.',
  },
  ende: {
    mit: 'Be there from the start.', ohne: 'Watch it being built.', ohneText: 'All of the source code is open on GitHub.',
    fuss: 'Footer', impressum: 'Legal notice', datenschutz: 'Privacy',
    marken: 'Tornante is an independent project, not affiliated with or endorsed by Zwift, Strava, Garmin, Spotify or any other brand mentioned. Names belong to their owners and only describe what the app works with or is meant to work with.',
  },
  stand: {
    danke: ['Almost there.', 'Check your inbox and confirm your address.'], bestaetigt: ['You are in.', 'You will get an email as soon as the online version launches.'],
    adresse: ['That did not work.', 'This email address does not look right. Go back and try again.'], fehler: ['That did not work.', 'Please go back and try again in a few minutes.'],
  },
  verirrt: { titel: 'Wrong turn.', text: 'This page does not exist.', kaputt: 'Something went wrong.', nochmal: 'Please try again.' },
};
export const TEXTE: Record<Sprache, typeof de> = { de, en };
/** Pfad in der Sprache der Seite, etwa „/en/impressum“. */
export const pfad = (s: Sprache, p: '/' | `/${string}`) => (s === 'en' ? (p === '/' ? '/en' : `/en${p}`) : p);
