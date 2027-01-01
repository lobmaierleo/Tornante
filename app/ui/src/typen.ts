// Gegenstück zu den JSON-Strukturen in kern/src/app.rs
export type Groesse = 'leistung' | 'trittfrequenz' | 'puls' | 'tempo' | 'kerntemperatur' | 'hauttemperatur';
export type Modus = 'erg' | 'steigung' | 'widerstand' | 'ohne';
export type Blockart = 'einfahren' | 'intervall' | 'pause' | 'fahren' | 'ausfahren' | 'frei';
/** Kürzel wie in kern/src/sprache.rs */
export type Sprache = 'de' | 'en' | 'fr' | 'it' | 'es';
export interface Block { dauer: number; art: Blockart; leistung: [number, number] | null; steigung?: [number, number] | null; trittfrequenz?: number | null; texte?: [number, string][] }
export interface Workout {
  id: string; name: string; beschreibung: string; importiert: boolean; eigen: boolean;
  dauer_s: number; mittel_w: number; hoechst_w: number; intervall_w: number | null; steigung: [number, number] | null; bloecke: Block[];
}
/** Im Editor; `k` hält die Zeilen beim Verschieben auseinander und bleibt in der Oberfläche. */
export interface Gruppe { k: number; mal: number; bloecke: (Block & { k: number })[] }
export interface Entwurf { id: string | null; name: string; beschreibung: string; watt: boolean; gruppen: Gruppe[] }
/** Vom Nutzer benannte Gruppe von Workouts (Kennungen). */
export interface Sammlung { name: string; workouts: string[] }
export interface Kennzahlen {
  dauer_s: number; vergangen_s: number; leistung: number | null; leistung_max: number | null; puls: number | null; puls_max: number | null;
  trittfrequenz: number | null; trittfrequenz_max: number | null; distanz_m: number; tempo_max: number | null; arbeit_kj: number;
  kern: number | null; kern_max: number | null; rr: number;
}
export interface Profil {
  eingerichtet: boolean; ftp: number; gewicht_kg: number; zonen: number[]; imperial: boolean; toene: boolean;
  thema: 'system' | 'hell' | 'dunkel'; sprache: 'system' | Sprache; radumfang_mm: number; extras: Groesse[]; click_erklaert: boolean;
  /** Die angezeigte Leistung ist der Mittelwert über so viele Sekunden. */ mittel_s: number;
}
export interface Geraet {
  id: string; name: string; zustand: 'getrennt' | 'verbindet' | 'verbunden'; gewollt: boolean; auswahl_noetig: boolean;
  trainer: boolean; click: boolean; dienste: number[]; puls: number | null; leistung: number | null;
}
export type Knopf = 'plus' | 'minus' | 'a' | 'b' | 'y' | 'z' | 'links' | 'hoch' | 'rechts' | 'runter';
export type Funktion = 'schwerer' | 'leichter' | 'pause' | 'ueberspringen' | 'zurueck' | 'beenden' | 'modus' | 'werte' | 'musik' | 'titel' | 'lauter' | 'leiser';
/** Verbundener Zwift Click; `neu`: Die Anleitung wurde noch nicht gezeigt. */
export interface Click {
  /** Ein Menü oder eine Rückfrage ist offen: Die Tasten wählen dort, statt aufs Rad zu wirken. */
  auswahl: boolean;
  /** Welche Taste beim Fahren was tut. */
  belegung: Partial<Record<Funktion, Knopf>>;
  /** Der linke Teil fehlt oder ist gesperrt, rechts gilt eine Ersatzbelegung. */
  nur_rechts: boolean;
  neu: boolean; zweiteilig: boolean; gedrueckt: Knopf[]; zaehler: Partial<Record<Knopf, number>>;
  teile: { id: string; seite: 'links' | 'rechts' | null; bereit: boolean; gesperrt: boolean; batterie: number | null }[];
}
export interface Stellwert { was: 'intensitaet' | 'leistung' | 'steigung' | 'widerstand' | 'gang'; wert: number }
export interface Fahrt {
  name: string; workout: Workout | null; ftp: number; pausiert: null | 'nutzer' | 'trainer_getrennt' | 'steuerfehler' | 'unterbrochen' | 'wiederhergestellt' | 'stillstand';
  zeit_s: number; titel: string; rest_s: number | null; /** Das Workout ist zu Ende, es geht frei weiter. */ geschafft: boolean; /** Es wurde übersprungen, „Zurück“ geht. */ zurueck: boolean; block: number | null; position_s: number | null; spur: [number, number][] | null;
  /** Bisherige Leistung ohne Plan; `stellen` Werte füllen das Bild. */ verlauf: { watt: number[]; stellen: number } | null;
  danach: { art: Blockart; dauer_s: number; watt: number | null; steigung: number | null; tf: number | null } | null; text: string | null; ziel_tf: number | null; abweichung_tf: null | 'im_ziel' | 'zu_hoch' | 'zu_niedrig'; ziel_w: number | null;
  ziel_steigung: number | null; schaltung: { gang: number; gaenge: number; neutral: number } | null;
  abweichung: null | 'im_ziel' | 'zu_hoch' | 'zu_niedrig'; modus: Modus; modi: Modus[]; stellwert: Stellwert | null;
  steuert: boolean; trainer_da: boolean; runde: { nr: number; dauer_s: number; leistung: number | null }; gesamt: Kennzahlen;
  zone: number | null; watt_pro_kg: number | null; hinweise: string[];
}
/** Was auf diesem Rechner gerade spielt; `lage` ist null, bis die erste Antwort da ist. */
export interface Musik {
  verbunden: boolean; /** Nur solange etwas läuft und kurz danach. */ sichtbar: boolean; lage: null | 'fehlt' | 'leer' | 'pause' | 'laeuft';
  titel: { name: string; interpret: string; bild: string | null; dauer_s: number } | null; position_s: number;
  /** Null, wenn sie sich nicht stellen lässt. */ lautstaerke: number | null;
  /** Gibt es einen nächsten oder vorigen Titel? */ vor: boolean; zurueck: boolean;
}
export interface Ansicht {
  /** Null, wo es keine Musiksteuerung gibt (Browser). */
  musik: Musik | null;
  /** Die geltende Sprache, nach Wahl oder System */ sprache: Sprache;
  bluetooth: boolean; demo: boolean; profil: Profil; geraete: Geraet[]; gefunden: { id: string; name: string; dienste: number[]; click: boolean }[]; click: Click | null; gruppen: Sammlung[]; sucht: boolean;
  quellen: Record<Groesse, { wahl: string | null; aktiv: string | null; auswahl: string[] }>;
  werte: Record<Groesse, number | null>; vorschlag: Workout | null; offen: { id: string; name: string; start: number; dauer_s: number } | null;
  fahrt: Fahrt | null; zuletzt: string | null; meldung: string | null;
}
export interface Einheit {
  id: string; start: number; zone_min: number; name: string; ftp: number; werte: Kennzahlen; umriss: number[]; demo: boolean;
  workout: { bloecke: Block[] } | null;
}
export interface Auswertung {
  einheit: Einheit; werte: Kennzahlen; zonen: number[]; runden: { ab_s: number; werte: Kennzahlen }[];
  kurve: { punkte: [number, number | null, number | null][]; ziele: [number, number, number, number][] };
}
export type Ton = 'vorwarnung' | 'wechsel' | 'ende';
export interface Ergebnis { ansicht: Ansicht | null; antwort: any; fehler: string | null }

/** Was sich zwischen Browser und App unterscheidet. */
export interface Plattform {
  art: 'browser' | 'app';
  /** Am Fernseher von LG und Samsung gibt es keine Dateien zum Öffnen und Speichern. */
  dateien: boolean;
  /** Lädt den Speicher und startet den Kern. */
  starte(empfang: { ansicht(a: Ansicht): void; ton(t: Ton): void; fehler(t: string): void }): Promise<void>;
  rufe(eingabe: object): Promise<Ergebnis>;
  stuecke(id: string): Promise<string[]>;
  /** Geräteauswahl des Browsers; sonst sucht die App selbst. */
  waehleGeraet?(): Promise<void>;
  /** Liefert false, wenn der Nutzer abbricht. */
  speichereDatei(name: string, daten: Uint8Array): Promise<boolean>;
}
