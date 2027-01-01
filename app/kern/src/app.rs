//! Die ganze App ohne Bluetooth, Uhr, Speicher und Oberfläche.
//!
//! Browser und Mac-App rufen nur [`App::aufruf`] mit einer JSON-Eingabe und der Uhrzeit auf und führen
//! die zurückgegebenen [`Wirkung`]en aus. Geräte, Ablauf und Speicherformat sind damit überall gleich.

use crate::{ablauf::*, aufzeichnung::*, click::{self, Click, Funktion, Knopf, Seite}, entwurf::*, fit, messwerte::*, musik::{self, Musik}, protokoll::{self, uuid}, schaltung, simulation, simulation::Simulation, sprache::{self, t, tf}, strasse, trainer::*, weitere::{self, taste}, workout::*, zwo};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Ein Zeitsprung dieser Länge heißt: Rechner schlief oder App stand still.
const LUECKE_MS: f64 = 10_000.0;
const SCHRITT_MS: f64 = 250.0;
const VERBINDUNGSFRIST_MS: f64 = 45_000.0;
/// So kurz mittelt die Anzeige mindestens nach einem Wechsel des Ziels, sofern im Profil nicht noch weniger steht.
const MITTEL_KURZ_MS: f64 = 3000.0;
/// So lange ohne Tritt, dann hält die Uhr an.
const STILLSTAND_MS: f64 = 3000.0;

/// (Tabelle, Schlüssel, Wert); ohne Wert wird gelöscht.
pub type Eintrag = (String, String, Option<String>);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Wirkung {
    Verbinde { id: String },
    Trenne { id: String },
    Schreibe { id: String, merkmal: u16, daten: Vec<u8> },
    /// Gehört zusammen und muss in einer Transaktion landen.
    Speichere { eintraege: Vec<Eintrag> },
    Ton { ton: Ton },
    Suche { an: bool },
    WachBleiben { an: bool },
    /// Befehl an den laufenden Spieler. Die Plattform antwortet auf jeden mit `musik_stand`.
    Musik { befehl: musik::Befehl },
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ton {
    Vorwarnung,
    Wechsel,
    Ende,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modus {
    Erg,
    Steigung,
    Widerstand,
    /// Nur anzeigen und aufzeichnen.
    Ohne,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pausengrund {
    Nutzer,
    TrainerGetrennt,
    Steuerfehler,
    Unterbrochen,
    Wiederhergestellt,
    /// Niemand tritt. Endet als einziger Grund von selbst, sobald wieder getreten wird.
    Stillstand,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profil {
    pub eingerichtet: bool,
    pub ftp: f64,
    pub gewicht_kg: f64,
    /// Obergrenzen der Zonen 1 bis 6 in Prozent der FTP.
    pub zonen: [u16; 6],
    pub imperial: bool,
    pub toene: bool,
    /// system, hell, dunkel
    pub thema: String,
    /// „system“ oder ein Kürzel aus `sprache::KUERZEL`
    pub sprache: String,
    pub radumfang_mm: u16,
    /// Zusätzlich eingeblendete Werte, sobald ein Sensor sie liefert.
    pub extras: Vec<Groesse>,
    /// Die Anleitung zum Zwift Click wurde schon gezeigt.
    pub click_erklaert: bool,
    /// Die angezeigte Leistung ist der Mittelwert über so viele Sekunden. Aufgezeichnet wird immer jede Sekunde.
    pub mittel_s: u16,
}
impl Default for Profil {
    fn default() -> Self {
        Profil { eingerichtet: false, ftp: 200.0, gewicht_kg: 75.0, zonen: [55, 75, 90, 105, 120, 150], imperial: false, toene: true, thema: "system".into(), sprache: "system".into(), radumfang_mm: 2105, extras: vec![Groesse::Kerntemperatur], click_erklaert: false, mittel_s: 3 }
    }
}
impl Profil {
    fn pruefe(&self) -> Result<(), String> {
        let ok = |b: bool, t: &str| if b { Ok(()) } else { Err(t.to_string()) };
        ok((50.0..=600.0).contains(&self.ftp), t("Die FTP muss zwischen 50 und 600 W liegen."))?;
        ok((25.0..=250.0).contains(&self.gewicht_kg), t("Das Gewicht muss zwischen 25 und 250 kg liegen."))?;
        ok(self.zonen[0] >= 20 && self.zonen[5] <= 400 && self.zonen.windows(2).all(|z| z[0] < z[1]), t("Die Zonengrenzen müssen von Zone zu Zone steigen."))?;
        ok((500..=3500).contains(&self.radumfang_mm), t("Der Radumfang muss zwischen 500 und 3500 mm liegen."))?;
        ok((1..=MITTEL_MAX_S).contains(&self.mittel_s), t("Die Leistung lässt sich über 1 bis 30 Sekunden mitteln."))?;
        ok(["system", "hell", "dunkel"].contains(&self.thema.as_str()), t("Unbekannte Darstellung."))?;
        ok(self.sprache == "system" || sprache::KUERZEL.contains(&self.sprache.as_str()), t("Unbekannte Sprache."))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Zustand {
    Getrennt,
    Verbindet,
    Verbunden,
}

/// Was über ein Gerät dauerhaft gespeichert wird.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Bekannt {
    id: String,
    name: String,
    dienste: Vec<u16>,
    /// Beim zweiteiligen Zwift Click, sobald bekannt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seite: Option<Seite>,
}
impl Bekannt {
    fn anzeigename(&self) -> String {
        // Demo-Geräte und namenlose heißen auf Deutsch, bis sie jemand ansieht.
        let name = sprache::uebersetze(&self.name).unwrap_or(&self.name);
        match self.seite {
            Some(Seite::Links) => tf("{} links", &[&name]),
            Some(Seite::Rechts) => tf("{} rechts", &[&name]),
            None => name.to_string(),
        }
    }
}

#[derive(Debug)]
struct Geraet {
    b: Bekannt,
    zustand: Zustand,
    /// Der Nutzer will dieses Gerät verbunden haben.
    gewollt: bool,
    /// Der Browser verlangt eine neue Auswahl durch den Nutzer.
    auswahl_noetig: bool,
    /// Nach dem Trennen aus der Liste nehmen.
    vergessen: bool,
    versuche: u32,
    naechster_versuch: f64,
    seit: f64,
    werte: Geraetewerte,
    /// Gedrückte Lenkertasten.
    gedrueckt: Vec<u8>,
    /// Nur bei einem verbundenen Zwift Click.
    click: Option<Click>,
    /// Zwifts Sperre galt beim letzten Trennen. Sonst wechselte die Belegung, nur weil der Click kurz schläft.
    gesperrt: bool,
}
impl Geraet {
    fn neu(b: Bekannt) -> Self {
        Geraet { b, zustand: Zustand::Getrennt, gewollt: true, auswahl_noetig: false, vergessen: false, versuche: 0, naechster_versuch: 0.0, seit: 0.0, werte: Default::default(), gedrueckt: vec![], click: None, gesperrt: false }
    }
    fn ist_trainer(&self) -> bool {
        Protokoll::von(&self.b.dienste).is_some()
    }
    fn ist_click(&self) -> bool {
        click::ist_click(&self.b.dienste)
    }
    fn ist_demo(&self) -> bool {
        self.b.id.starts_with("demo:")
    }
    /// Kurz nach einem Abbruch schnell, danach seltener.
    fn plane(&mut self, jetzt: f64) {
        self.zustand = Zustand::Getrennt;
        self.gedrueckt.clear();
        if let Some(c) = self.click.take() {
            self.gesperrt = c.gesperrt;
        }
        self.seit = jetzt;
        self.werte = Default::default();
        self.naechster_versuch = jetzt + [500.0, 1000.0, 2000.0, 4000.0, 8000.0][self.versuche.min(4) as usize];
        if self.versuche > 20 {
            self.naechster_versuch = jetzt + 30_000.0;
        }
        self.versuche += 1;
    }
}

/// Senkt im ERG kurz das Ziel, wenn der Tritt einbricht, und führt es sanft zurück. Auch nach dem Anfahren
/// kommt die volle Last nicht auf einen Schlag, steht aber nach zwei Sekunden.
#[derive(Debug, Default)]
struct Ergschutz {
    /// Gewohnte Trittfrequenz: folgt der gefahrenen schnell nach oben und langsam nach unten.
    tritt: Option<f64>,
    tempo: Option<f64>,
    gesenkt: bool,
    faktor: Option<f64>,
    /// Nach einer Pause sind die Beine bereit, nach einem Einbruch noch nicht.
    nach_einbruch: bool,
}
impl Ergschutz {
    const SENKUNG: f64 = 0.6;
    /// So schnell steht nach dem ersten Tritt wieder das volle Ziel.
    const ANFAHREN_MS: f64 = 2000.0;
    const RUECKKEHR_MS: f64 = 5000.0;
    /// Darunter ist es kein Treten gegen Last mehr, sondern der Einbruch selbst.
    const LANGSAMSTER_TRITT: f64 = 30.0;
    fn anfahren() -> Self {
        Ergschutz { faktor: Some(Self::SENKUNG), ..Default::default() }
    }
    /// `steht`: Der Fahrer tritt nachweislich nicht. `ziel_tf` ist die Trittfrequenz laut Plan.
    fn takt(&mut self, steht: bool, tf: Option<f64>, ziel_tf: Option<f64>, tempo: Option<f64>, ms: f64) {
        // Ohne Trittfrequenz (Trainer ohne Sensor) zeigt das Tempo den Einbruch.
        let (eingebrochen, erholt) = match (tf, tempo) {
            (Some(tf), _) => {
                if tf >= Self::LANGSAMSTER_TRITT {
                    let gewohnt = self.tritt.get_or_insert(tf);
                    *gewohnt += (tf - *gewohnt) * (ms / if tf > *gewohnt { 5000.0 } else { 15_000.0 }).min(1.0);
                }
                // Ein Einbruch ist ein Abfall gegenüber dem Gewohnten oder Geplanten. Wer absichtlich langsam
                // und gleichmäßig tritt, behält seine Last.
                let grenze = self.tritt.map_or(0.0, |g| (0.7 * g.min(ziel_tf.unwrap_or(g))).min(50.0));
                (tf < grenze, tf >= grenze + 5.0)
            }
            (None, Some(t)) => {
                let bezug = *self.tempo.get_or_insert(t);
                if !self.gesenkt {
                    self.tempo = Some(bezug + (t - bezug) * (ms / 15_000.0).min(1.0));
                }
                (bezug > 10.0 && t < bezug * 0.5, t >= bezug * 0.8)
            }
            (None, None) => (false, true),
        };
        if eingebrochen {
            self.gesenkt = true;
            self.nach_einbruch = true;
            self.faktor = Some(Self::SENKUNG);
        } else if self.gesenkt && erholt {
            self.gesenkt = false;
        }
        if !self.gesenkt && !steht {
            let dauer = if self.nach_einbruch { Self::RUECKKEHR_MS } else { Self::ANFAHREN_MS };
            self.faktor = self.faktor.map(|f| f + (1.0 - Self::SENKUNG) * ms / dauer).filter(|f| *f < 1.0);
        }
    }
    fn faktor(&self) -> f64 {
        self.faktor.unwrap_or(1.0)
    }
}

/// Misst ein anderes Gerät die Leistung als der Trainer, gilt dessen Wert: Der Trainer bekommt so viel mehr oder
/// weniger Ziel, wie beide auseinanderliegen. Das Verhältnis hängt nicht vom Ziel ab und kann sich nicht aufschaukeln.
#[derive(Debug, Default)]
struct Abgleich {
    quelle: Option<String>,
    mittel: f64,
    gemessen_ms: f64,
    faktor: Option<f64>,
}
impl Abgleich {
    const FENSTER_MS: f64 = 30_000.0;
    const MINDESTENS_MS: f64 = 15_000.0;
    /// Größere Abweichungen sind eher ein Messfehler, etwa ein Pedal ohne Nullabgleich.
    const GRENZE: f64 = 0.15;
    /// Kleinere Änderungen lohnen keinen neuen Befehl.
    const STUFE: f64 = 0.02;
    fn miss(&mut self, trainer: f64, gemessen: f64, ms: f64) {
        if trainer < 50.0 || gemessen < 50.0 {
            return;
        }
        self.gemessen_ms += ms;
        let v = (trainer / gemessen).clamp(1.0 - Self::GRENZE, 1.0 + Self::GRENZE);
        self.mittel += (v - self.mittel) * ms / self.gemessen_ms.min(Self::FENSTER_MS);
        if self.gemessen_ms >= Self::MINDESTENS_MS && (self.mittel - self.faktor()).abs() >= Self::STUFE {
            self.faktor = Some(self.mittel);
        }
    }
    /// Eine andere Quelle hat ein anderes Verhältnis; ohne zweite Quelle gibt es nichts abzugleichen.
    fn von(&mut self, quelle: Option<&str>) {
        if self.quelle.as_deref() != quelle {
            *self = Abgleich { quelle: quelle.map(Into::into), ..Default::default() };
        }
    }
    fn faktor(&self) -> f64 {
        self.faktor.unwrap_or(1.0)
    }
}

/// Fortschritt, der nach einem Absturz gebraucht wird; jede Sekunde gesichert.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Stand {
    fahrzeit_ms: f64,
    block: usize,
    im_block_ms: f64,
    intensitaet: u16,
    modus: Modus,
    leistung_w: f64,
    steigung: f64,
    widerstand: f64,
    #[serde(default = "schaltung::neutral")]
    gang: u8,
    #[serde(default)]
    wege: Vec<Weg>,
    #[serde(default)]
    spruenge: Vec<Sprung>,
}

/// Wo im Workout der Nutzer übersprungen hat, damit er dorthin zurück kann.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Sprung {
    block: usize,
    im_block_ms: f64,
    #[serde(default)]
    modus: Option<Modus>,
    /// So viele Wege gab es bis dahin; spätere verschwinden beim Zurückgehen aus dem Plan, nicht aus der Aufzeichnung.
    wege: usize,
}

#[derive(Debug)]
struct Fahrt {
    e: Einheit,
    punkte: Vec<Punkt>,
    ablauf: Option<Ablauf>,
    pausiert: Option<Pausengrund>,
    pause_seit: f64,
    fahrzeit_ms: f64,
    pausen_ms: f64,
    modus: Modus,
    leistung_w: f64,
    steigung: f64,
    widerstand: f64,
    gang: u8,
    /// Tempo auf der Straße in km/h, aus der Leistung gerechnet; `None`, solange keine Leistung ankommt.
    strassentempo: Option<f64>,
    /// RR-Intervalle seit dem letzten Punkt.
    rr: Vec<u16>,
    schutz: Ergschutz,
    abgleich: Abgleich,
    /// Zeit ohne Tritt.
    steht_ms: f64,
    /// Der Nutzer will trotz Stillstand fahren, etwa mit stummem Sensor. Gilt bis zum nächsten Tritt.
    ohne_tritt: bool,
    kopf_geaendert: bool,
    /// Fahrzeit, seit der das jetzige Ziel gilt; davor liegende Leistung zählt nicht in die Anzeige.
    mittel_ab_ms: f64,
    wege: Vec<Weg>,
    spruenge: Vec<Sprung>,
    /// Geräte, die in dieser Fahrt schon verbunden waren: Nur ihr Ausfall ist eine Meldung wert.
    benutzt: Vec<String>,
}
impl Fahrt {
    /// Das Workout, solange noch etwas davon übrig ist. Danach geht es frei weiter.
    fn plan(&self) -> Option<&Ablauf> {
        self.ablauf.as_ref().filter(|a| a.aktuell().is_some())
    }
    fn plan_mut(&mut self) -> Option<&mut Ablauf> {
        self.ablauf.as_mut().filter(|a| a.aktuell().is_some())
    }
    fn stand(&self) -> Stand {
        let a = self.ablauf.as_ref();
        Stand {
            fahrzeit_ms: self.fahrzeit_ms,
            block: a.map_or(0, |a| a.block),
            im_block_ms: a.map_or(0.0, |a| a.im_block_ms),
            intensitaet: a.map_or(100, |a| a.intensitaet),
            modus: self.modus,
            leistung_w: self.leistung_w,
            steigung: self.steigung,
            widerstand: self.widerstand,
            gang: self.gang,
            wege: self.wege.clone(),
            spruenge: self.spruenge.clone(),
        }
    }
    /// Neuer Abschnitt der Aufzeichnung ab jetzt, an der aktuellen Stelle im Plan.
    fn neuer_abschnitt(&mut self) {
        let punkte = self.punkte.len() as u32;
        self.e.runden.push(punkte);
        self.kopf_geaendert = true;
        self.mittel_ab_ms = self.fahrzeit_ms;
        if let Some(w) = self.wege.last_mut() {
            w.bis = w.bis.or(Some(punkte));
        }
        if let Some(a) = self.plan() {
            let plan_s = a.position_s().round() as u32;
            self.wege.push(Weg { von: punkte, bis: None, plan_s });
        }
    }
    /// Das Workout ist zu Ende, die Fahrt nicht: Ab jetzt frei, höchstens mit halber FTP. `modi` kann der Trainer.
    fn fahre_frei(&mut self, modi: &[Modus]) {
        self.neuer_abschnitt();
        let Some(a) = &self.ablauf else { return };
        let locker = self.e.ftp * 0.5;
        let zuletzt = a.workout.bloecke.last().and_then(|b| b.leistung).map(|l| l[1] * self.e.ftp * a.intensitaet as f64 / 100.0);
        self.leistung_w = (zuletzt.unwrap_or(locker).min(locker) / 5.0).round().max(5.0) * 5.0;
        if self.modus == Modus::Erg && (zuletzt.is_none() || !modi.contains(&Modus::Erg)) {
            // Wer auf der Straße aufhört, bleibt auf der Straße.
            self.steigung = 0.0;
            let strasse = modi.iter().copied().find(|m| matches!(m, Modus::Steigung | Modus::Widerstand));
            self.modus = strasse.or(modi.first().copied()).unwrap_or(Modus::Ohne);
        }
    }
    /// Zielleistung ohne Schutz und ohne Trainergrenzen.
    fn ziel(&self) -> Option<f64> {
        match self.plan() {
            Some(a) => a.ziel(self.e.ftp),
            None => (self.modus == Modus::Erg).then_some(self.leistung_w),
        }
    }
    /// Steigung in Prozent, die gerade gilt, ohne Gangschaltung. Ein freier Abschnitt ist eine ebene Straße.
    fn steigung_ziel(&self) -> Option<f64> {
        match (self.modus, self.plan()) {
            (Modus::Steigung, _) => Some(self.steigung),
            (Modus::Erg, Some(a)) => a.steigung().or_else(|| a.aktuell().filter(|b| b.leistung.is_none()).map(|_| 0.0)),
            _ => None,
        }
    }
    /// Gänge wirken nur, wo der Trainer keine feste Leistung hält.
    fn schaltbar(&self) -> bool {
        self.modus == Modus::Widerstand || self.steigung_ziel().is_some()
    }
    /// `tempo` ist das Tempo der Trainerrolle in km/h.
    fn vorgabe(&self, t: &Trainer, tempo: Option<f64>) -> Option<Vorgabe> {
        let gang = schaltung::faktor(self.gang);
        match (self.modus, self.steigung_ziel()) {
            (Modus::Ohne, _) => None,
            (Modus::Widerstand, _) => Some(Vorgabe::Widerstand(self.widerstand * gang)),
            (Modus::Erg, Some(s)) if !t.kann_steigung() => Some(if t.kann_widerstand() {
                // Grobe Näherung: ebene Straße leicht, je Prozent etwas schwerer
                Vorgabe::Widerstand((20.0 + 5.0 * s).max(0.0) * gang)
            } else {
                Vorgabe::Leistung(self.e.ftp * 0.5)
            }),
            (_, Some(s)) => Some(Vorgabe::Steigung(schaltung::steigung(s, self.gang, tempo, self.e.gewicht_kg))),
            (_, None) => self.ziel().map(|w| Vorgabe::Leistung(w * self.schutz.faktor() * self.abgleich.faktor())),
        }
    }
    fn stueck(&self, i: usize) -> Eintrag {
        let ab = i * STUECK;
        let p = &self.punkte[ab..(ab + STUECK).min(self.punkte.len())];
        ("punkte".into(), stueck_schluessel(&self.e.id, i), Some(json(p)))
    }
}
/// Schreibweise zum Suchen: „vo2max“ findet „VO₂max“ und „5x4“ findet „5 × 4“.
fn suchform(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8),
            '×' => 'x',
            _ => c,
        })
        .collect()
}
fn stueck_schluessel(id: &str, i: usize) -> String {
    format!("{id}/{i:05}")
}
fn json<T: Serialize + ?Sized>(x: &T) -> String {
    serde_json::to_string(x).unwrap_or_default()
}
fn kopf_eintrag(e: &Einheit) -> Eintrag {
    ("einheiten".into(), e.id.clone(), Some(json(e)))
}

#[derive(Debug, Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
enum Eingabe {
    // Von der Plattform
    /// `musik`: Die Plattform kann Musik steuern.
    /// `sprache`: Sprache des Systems, etwa „de-AT“.
    Start { #[serde(default)] sprache: Option<String>, bluetooth: bool, #[serde(default)] musik: bool, zone_min: i32, eintraege: Vec<(String, String, String)> },
    Takt,
    Verbunden { id: String, name: String, dienste: Vec<u16> },
    Getrennt { id: String },
    Fehlgeschlagen { id: String, #[serde(default)] auswahl_noetig: bool },
    /// Ein Steuerbefehl kam nicht beim Gerät an.
    Schreibfehler { id: String },
    Daten { id: String, merkmal: u16, daten: Vec<u8> },
    Gefunden { id: String, name: String, dienste: Vec<u16>, /** Herstellerdaten der Werbung, falls von Zwift */ #[serde(default)] zwift: Vec<u8> },
    MusikStand { stand: musik::Stand },
    // Vom Nutzer
    MusikVerbinden { an: bool },
    Musik { wunsch: musik::Wunsch },
    ClickAuswahl { an: bool },
    Losfahren { workout: String },
    FreiFahren,
    Pause,
    Weiter,
    Ueberspringen,
    /// Zurück an die Stelle vor dem letzten Überspringen.
    Zurueckspringen,
    Runde,
    Beenden,
    /// Intensität, Watt, Steigung oder Widerstand, je nach Modus: eine Stufe rauf oder runter.
    Stelle { stufen: i32 },
    /// Virtuelle Gänge rauf oder runter.
    Schalte { stufen: i32 },
    Modus { modus: Modus },
    Fortsetzen,
    MeldungGelesen,
    Sichern,
    Verwerfen { id: String },
    Waehle { workout: String },
    Profil { profil: Profil },
    Quelle { groesse: Groesse, geraet: Option<String> },
    GeraetVerbinden { id: String },
    GeraetTrennen { id: String },
    GeraetVergessen { id: String },
    Suche { an: bool },
    Bluetooth { an: bool },
    Importiere { dateiname: String, text: String },
    WorkoutLoeschen { id: String },
    /// Legt eine Gruppe an oder ersetzt die mit dem Namen `alt`.
    GruppeSpeichern { alt: Option<String>, name: String, workouts: Vec<String> },
    GruppeLoeschen { name: String },
    ClickErklaert,
    WorkoutPruefen { entwurf: Entwurf },
    WorkoutSpeichern { entwurf: Entwurf },
    Demo { an: bool, #[serde(default)] trainer: Protokoll },
    DemoTasten { tasten: Vec<u8> },
    DemoClick { knopf: Option<Knopf>, #[serde(default)] gesperrt: Option<bool> },
    DemoAusfall { geraet: String, sekunden: f64 },
    DemoSchwach { sekunden: f64 },
    DemoStillstand { sekunden: f64 },
    // Abfragen
    Bibliothek { #[serde(default)] suche: String, gruppe: Option<String>, #[serde(default)] von_min: u32, bis_min: Option<u32> },
    /// Entwurf für den Editor: neu, zum Ändern oder als Kopie.
    WorkoutEntwurf { id: Option<String>, #[serde(default)] kopie: bool },
    WorkoutExport { id: String },
    /// Welche Bluetooth-Dienste und Merkmale die Plattform öffnen soll.
    Geraetearten,
    Verlauf,
    Auswertung { id: String, stuecke: Vec<String> },
    Fit { id: String, stuecke: Vec<String> },
}

/// Vom Nutzer benannte Gruppe von Workouts; ein Workout kann in mehreren stecken.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sammlung {
    name: String,
    workouts: Vec<String>,
}

#[derive(Default)]
pub struct App {
    bereit: bool,
    /// Sprache des Systems als Nummer in `sprache::KUERZEL`
    systemsprache: usize,
    bluetooth: bool,
    zone_min: i32,
    jetzt: f64,
    unix_ms: f64,
    profil: Profil,
    quellen: Quellenwahl,
    /// Während der Demo beiseitegelegte echte Wahl.
    quellen_echt: Quellenwahl,
    vorschlag: Option<String>,
    /// Vom Nutzer gebaut oder importiert, das älteste zuerst. Mitgeliefert wird nichts.
    eigene: Vec<Workout>,
    sammlungen: Vec<Sammlung>,
    einheiten: Vec<Einheit>,
    offen: Option<(Einheit, Vec<Punkt>, Option<Stand>)>,
    geraete: Vec<Geraet>,
    gefunden: Vec<Bekannt>,
    sucht: bool,
    trainer: Option<(String, Trainer)>,
    fahrt: Option<Fahrt>,
    zuletzt: Option<String>,
    meldung: Option<String>,
    demo: Option<Simulation>,
    /// Anleitung zum Click in der Demo schon gezeigt
    demo_erklaert: bool,
    /// Letzter angenommener Druck je Taste, gegen das Echo des linken Teils: (Taste, Gerät, Zeit).
    click_zuletzt: Vec<(Knopf, String, f64)>,
    /// Wie oft jede Taste gedrückt wurde; die Anleitung sieht so auch sehr kurze Drücke.
    click_zaehler: Vec<(Knopf, u32)>,
    /// Pause mit dem Click bedienen: Die Tasten wählen Knöpfe auf dem Bildschirm und wirken nicht aufs Rad.
    click_auswahl: bool,
    musik_moeglich: bool,
    /// Vom Nutzer verbunden, getrennt für echt und Demo.
    musik_an: bool,
    musik_demo: Option<musik::Nachbau>,
    musik: Musik,
    /// Uhrzeit eines Drucks auf die Titeltaste, dem noch ein zweiter folgen kann.
    titel_druck: Option<f64>,
    /// Ein Tastendruck soll sofort sichtbar sein, nicht erst beim nächsten Takt.
    sofort: bool,
    wirkungen: Vec<Wirkung>,
}

type Antwort = Result<Value, String>;

impl App {
    /// `jetzt` ist eine stetig laufende Uhr in Millisekunden, `unix_ms` die Uhrzeit.
    pub fn aufruf(&mut self, eingabe: &str, jetzt: f64, unix_ms: f64) -> String {
        let mut leise = false;
        sprache::stelle(self.sprache());
        let ergebnis = match serde_json::from_str::<Eingabe>(eingabe) {
            Ok(e) => {
                leise = matches!(e, Eingabe::Daten { .. } | Eingabe::MusikStand { .. } | Eingabe::Auswertung { .. } | Eingabe::Fit { .. } | Eingabe::Bibliothek { .. } | Eingabe::Verlauf | Eingabe::WorkoutEntwurf { .. } | Eingabe::WorkoutPruefen { .. } | Eingabe::WorkoutExport { .. } | Eingabe::Geraetearten);
                self.unix_ms = unix_ms;
                if !matches!(e, Eingabe::Start { .. }) && self.bereit {
                    self.zeit_bis(jetzt);
                } else {
                    self.jetzt = jetzt;
                }
                self.verarbeite(e)
            }
            Err(e) => Err(tf("Interner Fehler: {}", &[&e])),
        };
        let wirkungen = std::mem::take(&mut self.wirkungen);
        // Start und Profil können sie gerade geändert haben.
        sprache::stelle(self.sprache());
        let ansicht = if leise && !std::mem::take(&mut self.sofort) { Value::Null } else { self.ansicht() };
        let (antwort, fehler) = match ergebnis {
            Ok(a) => (a, None),
            Err(f) => (Value::Null, Some(f)),
        };
        json(&json!({ "wirkungen": wirkungen, "ansicht": ansicht, "antwort": antwort, "fehler": fehler }))
    }

    fn verarbeite(&mut self, e: Eingabe) -> Antwort {
        match e {
            Eingabe::Start { sprache, bluetooth, musik, zone_min, eintraege } => {
                self.systemsprache = sprache.as_deref().map(sprache::nummer).unwrap_or_default();
                self.start(bluetooth, zone_min, eintraege);
                self.musik_moeglich = musik;
            }
            Eingabe::MusikStand { stand } => {
                // Eine späte Antwort des echten Spielers hat in der Demo nichts verloren.
                if self.demo.is_none() {
                    self.sofort |= self.musik.antwort(stand, self.unix_ms);
                }
            }
            Eingabe::MusikVerbinden { an } => {
                self.musik = Musik::default();
                if self.demo.is_some() {
                    self.musik_demo = an.then(Default::default);
                } else if self.musik_moeglich {
                    self.musik_an = an;
                    self.merke("musik", an.to_string());
                }
                self.frage_musik();
            }
            Eingabe::Musik { wunsch } => self.wuensche_musik(wunsch),
            Eingabe::ClickAuswahl { an } => self.waehle_mit_click(an),
            Eingabe::Takt => {}
            Eingabe::Verbunden { id, name, dienste } => self.verbunden(Bekannt { id, name, dienste, seite: None }),
            Eingabe::Getrennt { id } => self.getrennt(&id),
            Eingabe::Fehlgeschlagen { id, auswahl_noetig } => {
                let jetzt = self.jetzt;
                if let Some(g) = self.geraet(&id).filter(|g| g.zustand != Zustand::Verbunden) {
                    g.plane(jetzt);
                    g.auswahl_noetig = auswahl_noetig;
                }
            }
            Eingabe::Daten { id, merkmal, daten } => self.daten(&id, merkmal, &daten),
            Eingabe::Gefunden { id, name, dienste, zwift } => {
                if self.sucht && !dienste.is_empty() && self.geraet(&id).is_none() {
                    self.gefunden.retain(|g| g.id != id);
                    self.gefunden.push(Bekannt { id, name, seite: Seite::aus_werbung(&zwift).filter(|_| click::ist_click(&dienste)), dienste });
                    self.gefunden.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
                }
            }
            Eingabe::Losfahren { workout } => {
                let w = self.workout(&workout).ok_or(t("Dieses Workout gibt es nicht mehr."))?;
                self.beginne(Some(w))?;
            }
            Eingabe::FreiFahren => self.beginne(None)?,
            Eingabe::Pause => {
                self.laufende()?;
                self.pausiere(Pausengrund::Nutzer);
            }
            Eingabe::Weiter => self.weiter()?,
            Eingabe::Ueberspringen => self.ueberspringe()?,
            Eingabe::Zurueckspringen => self.springe_zurueck()?,
            Eingabe::Runde => self.runde()?,
            Eingabe::Beenden => {
                self.laufende()?;
                self.beende();
            }
            Eingabe::Stelle { stufen } => self.stelle(stufen)?,
            Eingabe::Schalte { stufen } => self.schalte(stufen)?,
            Eingabe::Schreibfehler { id } => {
                let fehler = self.trainer.as_mut().filter(|t| t.0 == id).and_then(|t| t.1.abgelehnt());
                self.steuerfehler(fehler);
            }
            Eingabe::Modus { modus } => {
                if !self.modi().contains(&modus) {
                    return Err(t("Das unterstützt der verbundene Trainer nicht.").into());
                }
                self.laufende()?.modus = modus;
            }
            Eingabe::Fortsetzen => self.setze_fort()?,
            Eingabe::MeldungGelesen => self.meldung = None,
            Eingabe::Sichern => {
                let (e, p, _) = self.offen.take().ok_or(t("Es gibt keine offene Einheit."))?;
                self.schliesse_ab(e, &p);
            }
            Eingabe::Verwerfen { id } => self.verwirf(&id)?,
            Eingabe::Waehle { workout } => self.waehle(&workout)?,
            Eingabe::Profil { profil } => {
                profil.pruefe()?;
                self.profil = Profil { eingerichtet: true, click_erklaert: self.profil.click_erklaert || profil.click_erklaert, ..profil };
                self.merke("profil", json(&self.profil));
            }
            Eingabe::Quelle { groesse, geraet } => {
                *self.quellen.feld(groesse) = geraet;
                if self.demo.is_none() {
                    self.merke("quellen", json(&self.quellen));
                }
            }
            Eingabe::GeraetVerbinden { id } => {
                if let Some(b) = self.gefunden.iter().find(|g| g.id == id).cloned() {
                    self.gefunden.retain(|g| g.id != id);
                    self.geraete.push(Geraet::neu(b));
                }
                let jetzt = self.jetzt;
                let g = self.geraet(&id).ok_or(t("Dieses Gerät ist nicht mehr da."))?;
                g.gewollt = true;
                g.vergessen = false;
                g.versuche = 0;
                g.auswahl_noetig = false;
                g.naechster_versuch = jetzt;
                self.verbinde_faellige();
            }
            Eingabe::GeraetTrennen { id } => self.trenne(&id),
            Eingabe::GeraetVergessen { id } => {
                self.trenne(&id);
                if let Some(g) = self.geraet(&id) {
                    g.vergessen = true;
                }
                for g in GROESSEN {
                    if self.quellen.wahl(g) == Some(id.as_str()) {
                        *self.quellen.feld(g) = None;
                        self.merke("quellen", json(&self.quellen));
                    }
                }
                self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("geraete".into(), id, None)] });
            }
            Eingabe::Suche { an } => {
                self.sucht = an && self.demo.is_none();
                self.gefunden.clear();
                self.wirkungen.push(Wirkung::Suche { an: self.sucht });
            }
            Eingabe::Bluetooth { an } => {
                self.bluetooth = an;
                if an {
                    let jetzt = self.jetzt;
                    for g in self.geraete.iter_mut().filter(|g| g.zustand == Zustand::Getrennt) {
                        g.versuche = 0;
                        g.naechster_versuch = jetzt;
                    }
                }
            }
            Eingabe::Importiere { dateiname, text } => return self.importiere(&dateiname, &text),
            Eingabe::WorkoutLoeschen { id } => {
                self.eigene.retain(|w| w.id != id);
                if self.sammlungen.iter().any(|g| g.workouts.contains(&id)) {
                    self.sammlungen.iter_mut().for_each(|g| g.workouts.retain(|w| *w != id));
                    self.merke("gruppen", json(&self.sammlungen));
                }
                self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("workouts".into(), id, None)] });
            }
            Eingabe::GruppeSpeichern { alt, name, workouts } => return self.speichere_gruppe(alt, &name, &workouts),
            Eingabe::GruppeLoeschen { name } => {
                self.sammlungen.retain(|g| g.name != name);
                self.merke("gruppen", json(&self.sammlungen));
            }
            Eingabe::ClickErklaert => {
                if self.demo.is_some() {
                    self.demo_erklaert = true;
                } else {
                    self.profil.click_erklaert = true;
                    self.merke("profil", json(&self.profil));
                }
            }
            Eingabe::WorkoutEntwurf { id, kopie } => {
                let Some(id) = id else { return Ok(json!(Entwurf::neu(self.profil.ftp))) };
                let w = self.workouts().find(|w| w.id == id).ok_or(t("Dieses Workout gibt es nicht mehr."))?;
                return Ok(json!(Entwurf::aus(w, !kopie, self.profil.ftp)));
            }
            Eingabe::WorkoutPruefen { entwurf } => return Ok(json!(entwurf.workout(String::new(), self.profil.ftp)?.info(self.profil.ftp))),
            Eingabe::WorkoutSpeichern { entwurf } => return self.speichere_workout(&entwurf),
            Eingabe::WorkoutExport { id } => {
                let w = self.workout(&id).ok_or(t("Dieses Workout gibt es nicht mehr."))?;
                return Ok(json!({ "name": w.name, "text": zwo::exportiere(&w) }));
            }
            Eingabe::Geraetearten => return Ok(json!({ "dienste": protokoll::DIENSTE, "lang": protokoll::LANG, "kennzeichen": [uuid::WAHOO_STEUERUNG], "ohne_antwort": protokoll::OHNE_ANTWORT })),
            Eingabe::Demo { an, trainer } => {
                // Anderer Demo-Trainer: einmal aus und wieder an
                if an && self.demo.as_ref().is_some_and(|d| d.art() != trainer) {
                    self.schalte_demo(None)?;
                }
                self.schalte_demo(an.then_some(trainer))?;
            }
            Eingabe::DemoTasten { tasten } => self.demo.as_mut().ok_or(t("Nur im Demo-Modus möglich."))?.druecke(&tasten),
            Eingabe::DemoClick { knopf, gesperrt } => {
                let d = self.demo.as_mut().ok_or(t("Nur im Demo-Modus möglich."))?;
                if let Some(k) = knopf {
                    d.druecke_click(k);
                }
                if let Some(g) = gesperrt {
                    d.sperre_click(g);
                }
            }
            Eingabe::DemoAusfall { geraet, sekunden } => {
                let jetzt = self.jetzt;
                self.demo.as_mut().ok_or(t("Nur im Demo-Modus möglich."))?.ausfall(&geraet, sekunden * 1000.0, jetzt);
                self.getrennt(&geraet);
            }
            Eingabe::DemoSchwach { sekunden } => {
                let jetzt = self.jetzt;
                self.demo.as_mut().ok_or(t("Nur im Demo-Modus möglich."))?.schwach_treten(sekunden * 1000.0, jetzt);
            }
            Eingabe::DemoStillstand { sekunden } => {
                let jetzt = self.jetzt;
                self.demo.as_mut().ok_or(t("Nur im Demo-Modus möglich."))?.nicht_treten(sekunden * 1000.0, jetzt);
            }
            Eingabe::Bibliothek { suche, gruppe, von_min, bis_min } => {
                let suche = suchform(&suche);
                let drin = |id: &String| gruppe.as_ref().is_none_or(|n| self.sammlungen.iter().any(|g| g.name == *n && g.workouts.contains(id)));
                let treffer: Vec<_> = self
                    .workouts()
                    .filter(|w| drin(&w.id) && (suchform(&w.name).contains(&suche) || suchform(&w.beschreibung).contains(&suche)))
                    .filter(|w| {
                        let min = w.dauer().div_ceil(60);
                        min >= von_min && bis_min.is_none_or(|b| min <= b)
                    })
                    .map(|w| w.clone().fuer(self.profil.ftp).info(self.profil.ftp))
                    .collect();
                return Ok(json!(treffer));
            }
            Eingabe::Verlauf => return Ok(json!(self.einheiten.iter().rev().collect::<Vec<_>>())),
            Eingabe::Auswertung { id, stuecke } => {
                let (e, p) = self.mit_punkten(&id, &stuecke)?;
                let runden: Vec<_> = runden(e, p.len()).into_iter().map(|r| json!({ "ab_s": r.start, "werte": kennzahlen(&p[r]) })).collect();
                return Ok(json!({
                    "einheit": e,
                    "werte": kennzahlen(&p),
                    "kurve": kurve(e, &p, 600),
                    "zonen": zonenzeiten(&p, e.ftp, &self.profil.zonen),
                    "runden": runden,
                }));
            }
            Eingabe::Fit { id, stuecke } => {
                let (e, p) = self.mit_punkten(&id, &stuecke)?;
                let bytes = fit::schreibe(e, &p)?;
                return Ok(json!({ "bytes": bytes }));
            }
        }
        Ok(Value::Null)
    }

    // ---- Start und Speicher ----

    fn start(&mut self, bluetooth: bool, zone_min: i32, eintraege: Vec<(String, String, String)>) {
        *self = App { bereit: true, systemsprache: self.systemsprache, bluetooth, zone_min, jetzt: self.jetzt, unix_ms: self.unix_ms, ..Default::default() };
        fn lies<T: serde::de::DeserializeOwned>(w: &str) -> Option<T> {
            serde_json::from_str(w).ok()
        }
        let mut stuecke = vec![];
        let mut staende = vec![];
        for (tabelle, schluessel, wert) in eintraege {
            match (tabelle.as_str(), schluessel.as_str()) {
                ("einstellungen", "profil") => self.profil = lies::<Profil>(&wert).filter(|p| p.pruefe().is_ok()).unwrap_or_default(),
                ("einstellungen", "quellen") => self.quellen = lies(&wert).unwrap_or_default(),
                ("einstellungen", "musik") => self.musik_an = lies(&wert).unwrap_or_default(),
                ("einstellungen", "gruppen") => self.sammlungen = lies(&wert).unwrap_or_default(),
                ("einstellungen", "vorschlag") => self.vorschlag = Some(wert),
                ("workouts", _) => self.eigene.extend(lies::<Workout>(&wert).filter(|w| w.pruefe().is_ok())),
                ("geraete", _) => self.geraete.extend(lies(&wert).map(Geraet::neu)),
                ("einheiten", _) => self.einheiten.extend(lies::<Einheit>(&wert)),
                ("punkte", _) => stuecke.push((schluessel, wert)),
                ("stand", _) => staende.push((schluessel, wert)),
                _ => {}
            }
        }
        self.einheiten.sort_by(|a, b| a.id.cmp(&b.id));
        stuecke.sort();
        let (fertig, offen): (Vec<_>, Vec<_>) = std::mem::take(&mut self.einheiten).into_iter().partition(|e| e.fertig);
        self.einheiten = fertig;
        // Die jüngste offene Einheit wird angeboten, ältere werden gesichert.
        for e in offen.into_iter().rev() {
            let praefix = format!("{}/", e.id);
            let p: Vec<Punkt> = stuecke.iter().filter(|(s, _)| s.starts_with(&praefix)).filter_map(|(_, w)| lies::<Vec<Punkt>>(w)).flatten().collect();
            let stand = staende.iter().find(|(s, _)| *s == e.id).and_then(|(_, w)| lies::<Stand>(w));
            if self.offen.is_none() && !p.is_empty() {
                self.offen = Some((e, p, stand));
            } else {
                self.schliesse_ab(e, &p);
            }
        }
        self.zuletzt = None;
        self.verbinde_faellige();
    }
    fn merke(&mut self, schluessel: &str, wert: String) {
        self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("einstellungen".into(), schluessel.into(), Some(wert))] });
    }
    fn mit_punkten(&self, id: &str, stuecke: &[String]) -> Result<(&Einheit, Vec<Punkt>), String> {
        let e = self.einheiten.iter().find(|e| e.id == id).ok_or(t("Diese Einheit gibt es nicht mehr."))?;
        let mut p = vec![];
        for s in stuecke {
            p.extend(serde_json::from_str::<Vec<Punkt>>(s).map_err(|_| t("Die Messpunkte dieser Einheit sind beschädigt."))?);
        }
        Ok((e, p))
    }

    // ---- Workouts ----

    fn workouts(&self) -> impl Iterator<Item = &Workout> {
        self.eigene.iter().rev()
    }
    /// Umgerechnet auf die eingestellte FTP.
    fn workout(&self, id: &str) -> Option<Workout> {
        self.workouts().find(|w| w.id == id).map(|w| w.clone().fuer(self.profil.ftp))
    }
    fn waehle(&mut self, id: &str) -> Result<(), String> {
        self.workout(id).ok_or(t("Dieses Workout gibt es nicht mehr."))?;
        self.vorschlag = Some(id.into());
        self.merke("vorschlag", id.into());
        Ok(())
    }
    fn speichere_gruppe(&mut self, alt: Option<String>, name: &str, workouts: &[String]) -> Antwort {
        let name: String = name.trim().chars().take(40).collect();
        if name.is_empty() {
            return Err(t("Gib der Gruppe einen Namen.").into());
        }
        if self.sammlungen.iter().any(|g| Some(&g.name) != alt.as_ref() && g.name.to_lowercase() == name.to_lowercase()) {
            return Err(tf("Die Gruppe „{}“ gibt es schon.", &[&name]));
        }
        let neu = Sammlung { name: name.clone(), workouts: self.workouts().map(|w| w.id.clone()).filter(|id| workouts.contains(id)).collect() };
        match self.sammlungen.iter_mut().find(|g| Some(&g.name) == alt.as_ref()) {
            Some(g) => *g = neu,
            None => self.sammlungen.push(neu),
        }
        self.merke("gruppen", json(&self.sammlungen));
        Ok(json!({ "name": name }))
    }
    fn neue_id(&self, art: &str) -> String {
        let mut id = format!("{art}-{:.0}", self.unix_ms);
        while self.eigene.iter().any(|w| w.id == id) {
            id.push('a');
        }
        id
    }
    fn speichere_workout(&mut self, e: &Entwurf) -> Antwort {
        let platz = e.id.as_ref().and_then(|id| self.eigene.iter().position(|w| w.id == *id));
        let id = match platz {
            Some(i) => self.eigene[i].id.clone(),
            None => self.neue_id("eigen"),
        };
        let mut w = e.workout(id.clone(), self.profil.ftp)?;
        w.importiert = platz.is_some_and(|i| self.eigene[i].importiert);
        self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("workouts".into(), id.clone(), Some(json(&w)))] });
        let antwort = json!({ "id": id, "name": w.name });
        match platz {
            Some(i) => self.eigene[i] = w,
            None => self.eigene.push(w),
        }
        Ok(antwort)
    }
    fn importiere(&mut self, dateiname: &str, text: &str) -> Antwort {
        let id = self.neue_id("import");
        let i = zwo::importiere(text, id, dateiname)?;
        if let Some(w) = self.eigene.iter().find(|w| w.name == i.workout.name && w.fest_ftp.is_none() && w.bloecke == i.workout.bloecke) {
            return Ok(json!({ "id": w.id, "name": w.name, "schon_da": true, "uebersprungen": [] }));
        }
        let antwort = json!({ "id": i.workout.id, "name": i.workout.name, "schon_da": false, "uebersprungen": i.uebersprungen });
        self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("workouts".into(), i.workout.id.clone(), Some(json(&i.workout)))] });
        self.eigene.push(i.workout);
        Ok(antwort)
    }

    // ---- Geräte ----

    fn geraet(&mut self, id: &str) -> Option<&mut Geraet> {
        self.geraete.iter_mut().find(|g| g.b.id == id)
    }
    fn verbinde_faellige(&mut self) {
        let (jetzt, demo, faehrt) = (self.jetzt, self.demo.is_some(), self.fahrt.is_some());
        // Sonst hinge ein Gerät im Zustand „verbindet“, bis die Frist abläuft, auch wenn Bluetooth gleich angeht.
        if !demo && !self.bluetooth {
            return;
        }
        let mut faellig = vec![];
        for g in &mut self.geraete {
            if g.zustand == Zustand::Verbindet && jetzt - g.seit > VERBINDUNGSFRIST_MS {
                g.plane(jetzt);
            }
            // Ein schlafender Click wacht erst beim Drücken auf; während der Fahrt soll er dann sofort wieder da sein.
            let ab = if faehrt && g.ist_click() { g.naechster_versuch.min(g.seit + 1000.0) } else { g.naechster_versuch };
            if g.zustand == Zustand::Getrennt && g.gewollt && !g.auswahl_noetig && jetzt >= ab && g.ist_demo() == demo {
                g.zustand = Zustand::Verbindet;
                g.seit = jetzt;
                faellig.push(g.b.clone());
            }
        }
        for b in faellig {
            match &mut self.demo {
                Some(s) => {
                    if s.verbinde(&b.id, jetzt) {
                        self.verbunden(b);
                    } else if let Some(g) = self.geraet(&b.id) {
                        g.plane(jetzt);
                    }
                }
                None => self.wirkungen.push(Wirkung::Verbinde { id: b.id }),
            }
        }
    }
    fn verbunden(&mut self, mut b: Bekannt) {
        if b.id.starts_with("demo:") != self.demo.is_some() {
            self.wirkungen.push(Wirkung::Trenne { id: b.id });
            return;
        }
        if b.name.trim().is_empty() {
            b.name = t("Unbenanntes Gerät").into();
        }
        self.gefunden.retain(|g| g.id != b.id);
        if self.geraet(&b.id).is_none() {
            self.geraete.push(Geraet::neu(b.clone()));
        }
        let jetzt = self.jetzt;
        let Some(g) = self.geraet(&b.id) else { return };
        if !g.gewollt {
            self.wirkungen.push(Wirkung::Trenne { id: b.id });
            return;
        }
        b.seite = g.b.seite;
        g.b = b.clone();
        g.click = g.ist_click().then(|| Click::neu(g.gesperrt, jetzt));
        g.zustand = Zustand::Verbunden;
        g.auswahl_noetig = false;
        g.versuche = 0;
        g.seit = jetzt;
        g.werte = Default::default();
        if let (Some(p), None) = (Protokoll::von(&b.dienste), &self.trainer) {
            let mut t = Trainer::neu(p, self.profil.gewicht_kg);
            // Kommt ein Trainer mitten in einer laufenden Fahrt dazu, übernimmt er sofort.
            if self.fahrt.as_ref().is_some_and(|f| f.pausiert.is_none()) {
                t.uebernimm();
            }
            self.trainer = Some((b.id.clone(), t));
        }
        if let Some(f) = &mut self.fahrt {
            if !f.benutzt.contains(&b.id) {
                f.benutzt.push(b.id.clone());
            }
        }
        if self.demo.is_none() {
            self.wirkungen.push(Wirkung::Speichere { eintraege: vec![("geraete".into(), b.id.clone(), Some(json(&b)))] });
        }
    }
    fn getrennt(&mut self, id: &str) {
        let jetzt = self.jetzt;
        let Some(g) = self.geraet(id) else { return };
        if g.zustand == Zustand::Getrennt {
            return;
        }
        g.plane(jetzt);
        self.trainer_weg(id);
    }
    fn trainer_weg(&mut self, id: &str) {
        if self.trainer.as_ref().is_some_and(|t| t.0 == id) {
            self.trainer = None;
            // Mit der Verbindung endet laut Spezifikation auch die Steuerung; senden lässt sich nichts mehr.
            self.pausiere(Pausengrund::TrainerGetrennt);
        }
    }
    fn trenne(&mut self, id: &str) {
        // Erst den Widerstand zurücknehmen, dann trennen (siehe `sende_steuerung`).
        let Some(g) = self.geraet(id) else { return };
        g.gewollt = false;
        let verbunden = g.zustand == Zustand::Verbunden;
        if verbunden && self.trainer.as_ref().is_some_and(|t| t.0 == id && t.1.aktiv()) {
            self.pausiere(Pausengrund::TrainerGetrennt);
        }
    }
    fn vollende_trennungen(&mut self) {
        let gibt_frei = self.trainer.as_ref().filter(|t| !t.1.ist_frei()).map(|t| t.0.clone());
        let jetzt = self.jetzt;
        let weg: Vec<String> = self.geraete.iter().filter(|g| !g.gewollt && g.zustand != Zustand::Getrennt && Some(&g.b.id) != gibt_frei.as_ref()).map(|g| g.b.id.clone()).collect();
        for id in weg {
            match &mut self.demo {
                Some(s) => s.trenne(&id),
                None => self.wirkungen.push(Wirkung::Trenne { id: id.clone() }),
            }
            if let Some(g) = self.geraet(&id) {
                g.plane(jetzt);
                g.versuche = 0;
            }
            self.trainer_weg(&id);
        }
        self.geraete.retain(|g| !g.vergessen || g.zustand != Zustand::Getrennt);
    }
    fn daten(&mut self, id: &str, merkmal: u16, b: &[u8]) {
        let (jetzt, umfang) = (self.jetzt, self.profil.radumfang_mm as f64 / 1000.0);
        if let Some(g) = self.geraet(id).filter(|g| g.zustand == Zustand::Verbunden) {
            g.werte.daten(merkmal, b, jetzt, umfang);
            if merkmal == uuid::TASTEN {
                self.tasten(id, b);
                return;
            }
            if let Some(c) = &mut g.click {
                let gedrueckt = c.gedrueckt.clone();
                let neu = c.daten(merkmal, b, jetzt);
                let anders = gedrueckt != c.gedrueckt;
                if c.seite.is_some() && c.seite != g.b.seite {
                    g.b.seite = c.seite;
                    let eintrag = ("geraete".into(), g.b.id.clone(), Some(json(&g.b)));
                    if !g.ist_demo() {
                        self.wirkungen.push(Wirkung::Speichere { eintraege: vec![eintrag] });
                    }
                }
                self.sofort |= anders;
                self.click_druecke(id, neu);
                return;
            }
        }
        if merkmal == uuid::PULSMESSUNG && self.wert(Groesse::Puls).is_some_and(|w| w.1.b.id == id) {
            if let Some(f) = self.fahrt.as_mut().filter(|f| f.pausiert.is_none()) {
                f.rr.extend(protokoll::rr_intervalle(b));
            }
        }
        let Some((_, t)) = self.trainer.as_mut().filter(|t| t.0 == id) else { return };
        let fehler = match merkmal {
            uuid::FTMS_FEATURE => {
                t.faehig = crate::protokoll::ftms_feature(b).unwrap_or_default();
                None
            }
            uuid::LEISTUNGSBEREICH => {
                t.leistungsbereich = crate::protokoll::leistungsbereich(b);
                None
            }
            uuid::WIDERSTANDSBEREICH => {
                t.widerstandsbereich = crate::protokoll::widerstandsbereich(b);
                None
            }
            uuid::STEUERPUNKT | uuid::TACX_LESEN | uuid::WAHOO_STEUERUNG => t.antwort(b),
            uuid::FTMS_STATUS => t.status(b),
            _ => None,
        };
        self.steuerfehler(fehler);
    }
    fn steuerfehler(&mut self, f: Option<Steuerfehler>) {
        match f {
            Some(Steuerfehler::NichtSteuerbar) => {
                self.pausiere(Pausengrund::Steuerfehler);
            }
            Some(Steuerfehler::FreigabeUnbestaetigt) => self.meldung = Some(t("Der Trainer hat nicht bestätigt, dass der Widerstand zurückgenommen ist.").into()),
            None => {}
        }
    }
    fn wert(&self, g: Groesse) -> Option<(f64, &Geraet)> {
        let alle: Vec<_> = self.geraete.iter().map(|x| Kandidat { id: &x.b.id, dienste: &x.b.dienste, werte: &x.werte }).collect();
        let k = quelle(g, self.quellen.wahl(g), &alle, self.jetzt)?;
        Some((k.werte.wert(g, self.jetzt)?, self.geraete.iter().find(|x| x.b.id == k.id)?))
    }
    /// Fenster für die angezeigte Leistung. Direkt nach einem neuen Ziel zählt nur, was seitdem gefahren wurde:
    /// Sonst hinge die Zahl bei langem Mittel noch im alten Abschnitt.
    fn mittel_ms(&self) -> f64 {
        let voll = self.profil.mittel_s as f64 * 1000.0;
        self.fahrt.as_ref().map_or(voll, |f| (f.fahrzeit_ms - f.mittel_ab_ms).clamp(voll.min(MITTEL_KURZ_MS), voll))
    }
    fn schalte_demo(&mut self, art: Option<Protokoll>) -> Result<(), String> {
        if self.fahrt.is_some() {
            return Err(t("Während einer Fahrt lässt sich der Demo-Modus nicht umschalten.").into());
        }
        if art.is_some() == self.demo.is_some() {
            return Ok(());
        }
        self.trainer = None;
        self.musik = Musik::default();
        self.musik_demo = None;
        self.titel_druck = None;
        if let Some(art) = art {
            let jetzt = self.jetzt;
            for g in &mut self.geraete {
                if g.zustand != Zustand::Getrennt {
                    self.wirkungen.push(Wirkung::Trenne { id: g.b.id.clone() });
                    g.plane(jetzt);
                }
            }
            if self.sucht {
                self.sucht = false;
                self.wirkungen.push(Wirkung::Suche { an: false });
            }
            self.gefunden.clear();
            self.quellen_echt = std::mem::take(&mut self.quellen);
            self.demo = Some(Simulation::neu(art));
            self.geraete.extend(simulation::geraete(art).iter().map(|(id, name, d)| Geraet { gewollt: !click::ist_click(d), ..Geraet::neu(Bekannt { id: id.to_string(), name: name.to_string(), dienste: d.to_vec(), seite: None }) }));
        } else {
            self.demo = None;
            self.quellen = std::mem::take(&mut self.quellen_echt);
            self.geraete.retain(|g| !g.ist_demo());
        }
        self.verbinde_faellige();
        Ok(())
    }

    // ---- Fahrt ----

    fn stelle(&mut self, stufen: i32) -> Result<(), String> {
        let f = self.laufende()?;
        let n = stufen.clamp(-100, 100);
        let d = n as f64;
        let am_berg = f.steigung_ziel().is_some();
        match (f.modus, f.plan_mut()) {
            (Modus::Steigung, _) => f.steigung = (f.steigung + d * 0.5).clamp(*STEIGUNG.start(), *STEIGUNG.end()),
            (Modus::Widerstand, _) => f.widerstand = (f.widerstand + d * 5.0).clamp(0.0, 100.0),
            // Die Steigung gibt hier das Workout vor; leichter und schwerer geht mit den Gängen.
            (Modus::Erg, Some(_)) if am_berg => f.gang = schaltung::begrenze(f.gang as i32 + n),
            (_, Some(a)) => a.aendere_intensitaet(n * 5),
            (Modus::Erg, None) => f.leistung_w = (f.leistung_w + d * 5.0).clamp(25.0, 2000.0),
            (Modus::Ohne, None) => {}
        }
        Ok(())
    }
    /// Hält der Trainer eine feste Leistung, verstellen die Schalttasten das Ziel.
    fn schalte(&mut self, stufen: i32) -> Result<(), String> {
        let f = self.laufende()?;
        if f.schaltbar() {
            f.gang = schaltung::begrenze(f.gang as i32 + stufen.clamp(-100, 100));
            Ok(())
        } else {
            self.stelle(stufen)
        }
    }
    fn ueberspringe(&mut self) -> Result<(), String> {
        let f = self.laufende()?;
        let modus = Some(f.modus);
        let a = f.plan_mut().ok_or(t("Beim freien Fahren gibt es nichts zu überspringen."))?;
        let (block, im_block_ms) = (a.block, a.im_block_ms);
        let s = a.ueberspringe();
        f.spruenge.push(Sprung { block, im_block_ms, modus, wege: f.wege.len() });
        if s == Schritt::Ende {
            self.vollende();
        } else {
            f.neuer_abschnitt();
        }
        self.sichere();
        Ok(())
    }
    fn vollende(&mut self) {
        let modi = self.modi();
        if let Some(f) = &mut self.fahrt {
            f.fahre_frei(&modi);
        }
    }
    /// Zurück an die Stelle vor dem letzten Überspringen. Die Zeit dazwischen bleibt aufgezeichnet.
    fn springe_zurueck(&mut self) -> Result<(), String> {
        let f = self.laufende()?;
        let war_frei = f.plan().is_none();
        let (Some(a), Some(s)) = (f.ablauf.as_mut(), f.spruenge.pop()) else { return Err(t("Du hast nichts übersprungen.").into()) };
        (a.block, a.im_block_ms) = (s.block, s.im_block_ms);
        // Frei galt womöglich eine andere Betriebsart als im Workout.
        f.modus = s.modus.filter(|_| war_frei).unwrap_or(f.modus);
        f.wege.truncate(s.wege);
        f.neuer_abschnitt();
        self.sichere();
        Ok(())
    }
    fn runde(&mut self) -> Result<(), String> {
        let f = self.laufende()?;
        if f.plan().is_none() {
            f.neuer_abschnitt();
            self.sichere();
        }
        Ok(())
    }
    /// Lenkertasten wirken nur während einer Fahrt und nur beim Drücken, nie beim Loslassen.
    fn tasten(&mut self, id: &str, b: &[u8]) {
        let Some(aenderungen) = weitere::tasten(b) else { return };
        let Some(g) = self.geraet(id) else { return };
        let mut neu = vec![];
        let mut gang = None;
        for (t, zustand) in aenderungen {
            let war = g.gedrueckt.contains(&t);
            g.gedrueckt.retain(|x| *x != t);
            if t == taste::GANG {
                gang = (zustand >= 2).then(|| zustand - 1).or(gang);
            } else if zustand > 0 {
                g.gedrueckt.push(t);
                if !war {
                    neu.push(t);
                }
            }
        }
        let beide = [taste::HOCH, taste::RUNTER].iter().all(|t| g.gedrueckt.contains(t));
        self.wirke_tasten(&neu, gang, beide);
    }
    /// Was welche Taste tut, steht in `click::BELEGUNG`.
    fn click_druecke(&mut self, id: &str, neu: Vec<Knopf>) {
        let jetzt = self.jetzt;
        for k in neu {
            if self.click_zuletzt.iter().any(|(t, g, zeit)| *t == k && g != id && jetzt - zeit < click::ECHO_MS) {
                continue;
            }
            self.click_zuletzt.retain(|(t, ..)| *t != k);
            self.click_zuletzt.push((k, id.into(), jetzt));
            match self.click_zaehler.iter_mut().find(|z| z.0 == k) {
                Some(z) => z.1 += 1,
                None => self.click_zaehler.push((k, 1)),
            }
            if self.click_auswahl {
                self.sofort = true;
                continue;
            }
            self.sofort = true;
            let Some(f) = self.fahrt.as_ref() else { continue };
            // Eine Taste von links beweist, dass links gerade nicht gesperrt ist.
            let Some(funktion) = click::funktion(self.nur_rechts() && !k.ist_links(), self.lautstaerke_stellbar(), k) else { continue };
            let _ = match funktion {
                Funktion::Schwerer => self.schalte(1),
                Funktion::Leichter => self.schalte(-1),
                Funktion::Pause if f.pausiert.is_some() => self.weiter(),
                Funktion::Pause => {
                    self.pausiere(Pausengrund::Nutzer);
                    Ok(())
                }
                Funktion::Ueberspringen if f.plan().is_some() => self.ueberspringe(),
                Funktion::Ueberspringen => self.runde(),
                Funktion::Zurueck => self.springe_zurueck(),
                Funktion::Musik => {
                    self.wuensche_musik(musik::Wunsch::Umschalten);
                    Ok(())
                }
                Funktion::Titel => {
                    self.wechsle_titel();
                    Ok(())
                }
                Funktion::Lauter | Funktion::Leiser => {
                    self.wuensche_musik(if funktion == Funktion::Lauter { musik::Wunsch::Lauter } else { musik::Wunsch::Leiser });
                    Ok(())
                }
                // Das sind Fenster und Menüs. Die Oberfläche öffnet sie, sobald der Zähler steigt.
                Funktion::Beenden | Funktion::Modus | Funktion::Werte => Ok(()),
            };
        }
    }
    /// Vom zweiteiligen Click ist nur der rechte Teil brauchbar: Der linke fehlt oder Zwift sperrt ihn.
    /// Ein schlafender Teil zählt weiter mit.
    fn nur_rechts(&self) -> bool {
        let mut teile = self.geraete.iter().filter(|g| g.gewollt && click::ist_zweiteilig(&g.b.dienste)).peekable();
        teile.peek().is_some() && !teile.any(|g| g.b.seite != Some(Seite::Rechts) && !g.click.as_ref().map_or(g.gesperrt, |c| c.gesperrt))
    }
    /// Solange ein Menü oder eine Rückfrage offen ist, wählen die Tasten dort.
    fn waehle_mit_click(&mut self, an: bool) {
        self.click_auswahl = an && self.fahrt.is_some();
        self.sofort = true;
    }
    fn musik_verbunden(&self) -> bool {
        if self.demo.is_some() { self.musik_demo.is_some() } else { self.musik_moeglich && self.musik_an }
    }
    fn lautstaerke_stellbar(&self) -> bool {
        self.musik_verbunden() && self.musik.lautstaerke_stellbar()
    }
    fn frage_musik(&mut self) {
        if self.musik_verbunden() {
            if let Some(b) = self.musik.takt(self.unix_ms) {
                self.sende_musik(b);
            }
        }
    }
    /// Der erste Druck wartet kurz, sonst spränge die Musik vor dem Zurück hörbar vor.
    fn wechsle_titel(&mut self) {
        self.vollende_titelwechsel();
        if self.titel_druck.take().is_some() {
            self.wuensche_musik(musik::Wunsch::Voriger);
        } else {
            self.titel_druck = Some(self.unix_ms);
        }
    }
    /// Es kam kein zweiter Druck: nächster Titel.
    fn vollende_titelwechsel(&mut self) {
        // Eine zurückgestellte Uhr darf den Druck nicht hängen lassen.
        if self.titel_druck.take_if(|t| !(0.0..click::DOPPEL_MS).contains(&(self.unix_ms - *t))).is_some() {
            self.wuensche_musik(musik::Wunsch::Naechster);
        }
    }
    fn wuensche_musik(&mut self, w: musik::Wunsch) {
        if let Some(b) = self.musik.wuensche(w, self.unix_ms).filter(|_| self.musik_verbunden()) {
            self.sende_musik(b);
        }
    }
    fn sende_musik(&mut self, befehl: musik::Befehl) {
        match &mut self.musik_demo {
            Some(n) => drop(self.musik.antwort(n.wirke(befehl, self.unix_ms), self.unix_ms)),
            None => self.wirkungen.push(Wirkung::Musik { befehl }),
        }
    }
    /// Null, wenn die Plattform keine Musik steuern kann.
    fn musikansicht(&self) -> Value {
        if self.demo.is_none() && !self.musik_moeglich {
            return Value::Null;
        }
        let mut v = self.musik.ansicht(self.unix_ms);
        v["verbunden"] = json!(self.musik_verbunden());
        v
    }
    /// Führt neu gedrückte Tasten während einer Fahrt aus.
    fn wirke_tasten(&mut self, neu: &[u8], gang: Option<u8>, beide: bool) {
        self.sofort = true;
        let Some(f) = &mut self.fahrt else { return };
        let hat = |t| neu.contains(&t);
        // Eine Taste kann mehrere Bedeutungen zugleich melden; es zählt nur die erste passende.
        let _ = if let Some(n) = gang.filter(|_| f.schaltbar()) {
            f.gang = schaltung::begrenze(n as i32);
            Ok(())
        } else if beide && (hat(taste::HOCH) || hat(taste::RUNTER)) && f.schaltbar() {
            f.gang = schaltung::NEUTRAL;
            Ok(())
        } else if hat(taste::HOCH) {
            self.schalte(1)
        } else if hat(taste::RUNTER) {
            self.schalte(-1)
        } else if hat(taste::SCHWERER) {
            self.stelle(1)
        } else if hat(taste::LEICHTER) {
            self.stelle(-1)
        } else if hat(taste::UEBERSPRINGEN) {
            self.ueberspringe()
        } else if hat(taste::PAUSE) && f.pausiert.is_none() {
            self.pausiere(Pausengrund::Nutzer);
            Ok(())
        } else if (hat(taste::WEITER) || hat(taste::PAUSE)) && f.pausiert.is_some() {
            self.weiter()
        } else if hat(taste::RUNDE) {
            self.runde()
        } else {
            Ok(())
        };
    }

    fn laufende(&mut self) -> Result<&mut Fahrt, String> {
        self.fahrt.as_mut().ok_or(t("Es läuft gerade keine Fahrt.").into())
    }
    fn modi(&self) -> Vec<Modus> {
        let t = self.trainer.as_ref().map(|t| &t.1);
        let mut v = vec![];
        if t.is_some_and(Trainer::kann_erg) {
            v.push(Modus::Erg);
        }
        if t.is_some_and(Trainer::kann_steigung) {
            v.push(Modus::Steigung);
        }
        if t.is_some_and(Trainer::kann_widerstand) {
            v.push(Modus::Widerstand);
        }
        v.push(Modus::Ohne);
        v
    }
    fn beginne(&mut self, w: Option<Workout>) -> Result<(), String> {
        if self.fahrt.is_some() {
            return Err(t("Es läuft schon eine Fahrt.").into());
        }
        if self.offen.is_some() {
            return Err(t("Zuerst die offene Einheit fortsetzen oder speichern.").into());
        }
        if let Some(w) = &w {
            let id = w.id.clone();
            self.waehle(&id)?;
        }
        let modus = if w.is_some() {
            Modus::Erg
        } else if self.trainer.is_none() {
            Modus::Steigung
        } else {
            let m = self.modi();
            m.iter().copied().find(|m| matches!(m, Modus::Steigung | Modus::Widerstand)).unwrap_or(m[0])
        };
        let ftp = self.profil.ftp;
        let steht = self.tritt() == Some(false);
        self.fahrt = Some(Fahrt {
            e: Einheit {
                id: format!("{:013.0}", self.unix_ms),
                start: (self.unix_ms / 1000.0).floor() as i64,
                zone_min: self.zone_min,
                name: w.as_ref().map_or(t("Freie Fahrt").into(), |w| w.name.clone()),
                workout: w.clone(),
                ftp,
                gewicht_kg: self.profil.gewicht_kg,
                fertig: false,
                runden: vec![0],
                werte: None,
                umriss: vec![],
                demo: self.demo.is_some(),
            },
            punkte: vec![],
            ablauf: w.map(Ablauf::neu),
            // Die Uhr wartet auf den ersten Tritt, die Last auch.
            pausiert: steht.then_some(Pausengrund::Stillstand),
            pause_seit: self.jetzt,
            fahrzeit_ms: 0.0,
            pausen_ms: 0.0,
            modus,
            leistung_w: (ftp * 0.6 / 5.0).round() * 5.0,
            steigung: 0.0,
            widerstand: 20.0,
            gang: schaltung::NEUTRAL,
            rr: vec![],
            schutz: Ergschutz::anfahren(),
            abgleich: Abgleich::default(),
            strassentempo: None,
            steht_ms: 0.0,
            ohne_tritt: false,
            kopf_geaendert: true,
            mittel_ab_ms: 0.0,
            wege: vec![Weg { von: 0, bis: None, plan_s: 0 }],
            spruenge: vec![],
            benutzt: self.geraete.iter().filter(|g| g.zustand == Zustand::Verbunden).map(|g| g.b.id.clone()).collect(),
        });
        self.zuletzt = None;
        self.meldung = None;
        if let Some((_, t)) = self.trainer.as_mut().filter(|_| !steht) {
            t.uebernimm();
        }
        self.wirkungen.push(Wirkung::WachBleiben { an: true });
        self.sichere();
        Ok(())
    }
    fn setze_fort(&mut self) -> Result<(), String> {
        let (e, punkte, stand) = self.offen.take().ok_or(t("Es gibt keine offene Einheit."))?;
        if e.demo != self.demo.is_some() {
            self.schalte_demo(e.demo.then_some(Protokoll::Ftms))?;
        }
        let stand = stand.unwrap_or(Stand { fahrzeit_ms: punkte.len() as f64 * 1000.0, block: 0, im_block_ms: 0.0, intensitaet: 100, modus: Modus::Erg, leistung_w: 120.0, steigung: 0.0, widerstand: 20.0, gang: schaltung::NEUTRAL, wege: vec![], spruenge: vec![] });
        let fahrzeit_ms = punkte.len() as f64 * 1000.0;
        let ablauf = e.workout.clone().map(|w| Ablauf { block: stand.block.min(w.bloecke.len()), im_block_ms: stand.im_block_ms, intensitaet: stand.intensitaet, workout: w });
        // Fahrten aus Version 1.3 und älter kennen keine Wege; dort begann jeder Abschnitt des Plans genau eine Runde.
        let wege = if stand.wege.is_empty() {
            let mut ab = 0;
            let bloecke = e.workout.iter().flat_map(|w| &w.bloecke);
            e.runden.iter().zip(bloecke).enumerate().map(|(i, (von, b))| {
                let plan_s = ab;
                ab += b.dauer;
                Weg { von: *von, bis: e.runden.get(i + 1).copied(), plan_s }
            }).collect()
        } else {
            stand.wege
        };
        // Zeit seit Beginn laut Uhr, mindestens aber bis hinter den letzten Punkt (Uhr kann verstellt sein).
        let vergangen = (self.unix_ms - e.start as f64 * 1000.0).max((punkte.last().map_or(0, |p| p.0) + 1) as f64 * 1000.0);
        self.fahrt = Some(Fahrt {
            punkte,
            ablauf,
            pausiert: Some(Pausengrund::Wiederhergestellt),
            pause_seit: self.jetzt,
            fahrzeit_ms,
            pausen_ms: (vergangen - fahrzeit_ms).max(0.0).ceil(),
            modus: stand.modus,
            leistung_w: stand.leistung_w,
            steigung: stand.steigung,
            widerstand: stand.widerstand,
            gang: schaltung::begrenze(stand.gang as i32),
            rr: vec![],
            schutz: Ergschutz::default(),
            abgleich: Abgleich::default(),
            strassentempo: None,
            steht_ms: 0.0,
            ohne_tritt: false,
            kopf_geaendert: false,
            mittel_ab_ms: fahrzeit_ms,
            wege,
            spruenge: stand.spruenge,
            benutzt: vec![],
            e,
        });
        self.zuletzt = None;
        self.wirkungen.push(Wirkung::WachBleiben { an: true });
        Ok(())
    }
    fn pausiere(&mut self, grund: Pausengrund) {
        // Aus dem Stillstand geht es von selbst weiter. Kommt ein ernsterer Grund dazu, ist das vorbei.
        if let Some(f) = self.fahrt.as_mut().filter(|f| f.pausiert == Some(Pausengrund::Stillstand)) {
            f.pausiert = Some(grund);
            return;
        }
        if let Some(f) = self.fahrt.as_mut().filter(|f| f.pausiert.is_none()) {
            f.pausiert = Some(grund);
            f.pause_seit = self.jetzt;
            f.schutz = Ergschutz::default();
            f.strassentempo = f.strassentempo.map(|_| 0.0);
            f.rr.clear();
            if let Some((_, t)) = &mut self.trainer {
                t.gib_frei();
            }
            self.sichere();
        }
    }
    fn weiter(&mut self) -> Result<(), String> {
        let steht = self.tritt() == Some(false);
        let f = self.laufende()?;
        match f.pausiert {
            None => {}
            Some(Pausengrund::Stillstand) => {
                f.ohne_tritt = true;
                self.fahre_weiter();
            }
            Some(_) if steht => f.pausiert = Some(Pausengrund::Stillstand),
            Some(_) => self.fahre_weiter(),
        }
        self.meldung = None;
        Ok(())
    }
    fn fahre_weiter(&mut self) {
        let Some(f) = &mut self.fahrt else { return };
        f.pausiert = None;
        f.pausen_ms += self.jetzt - f.pause_seit;
        f.steht_ms = 0.0;
        f.schutz = Ergschutz::anfahren();
        f.mittel_ab_ms = f.fahrzeit_ms;
        if let Some((_, t)) = &mut self.trainer {
            t.uebernimm();
        }
    }
    /// Ob gerade getreten wird; `None`, wenn kein Gerät das verrät.
    fn tritt(&self) -> Option<bool> {
        let (tf, watt) = (self.wert(Groesse::Trittfrequenz).map(|w| w.0), self.wert(Groesse::Leistung).map(|w| w.0));
        // Manche Trainer melden dauerhaft 0 Umdrehungen, darum genügt auch Leistung.
        tf.or(watt).map(|_| tf.is_some_and(|t| t >= 10.0) || watt.is_some_and(|w| w >= 10.0))
    }
    /// Sichert das letzte Stück, den Stand und bei Bedarf den Kopf in einem Zug.
    fn sichere(&mut self) {
        let Some(f) = &mut self.fahrt else { return };
        let mut v = vec![];
        if std::mem::take(&mut f.kopf_geaendert) {
            v.push(kopf_eintrag(&f.e));
        }
        if !f.punkte.is_empty() {
            v.push(f.stueck((f.punkte.len() - 1) / STUECK));
        }
        v.push(("stand".into(), f.e.id.clone(), Some(json(&f.stand()))));
        self.wirkungen.push(Wirkung::Speichere { eintraege: v });
    }
    fn beende(&mut self) {
        self.click_auswahl = false;
        if let Some((_, t)) = &mut self.trainer {
            t.gib_frei();
        }
        let Some(f) = self.fahrt.take() else { return };
        if !f.punkte.is_empty() {
            let letztes = f.stueck((f.punkte.len() - 1) / STUECK);
            self.wirkungen.push(Wirkung::Speichere { eintraege: vec![letztes] });
        }
        self.wirkungen.push(Wirkung::WachBleiben { an: false });
        self.schliesse_ab(f.e, &f.punkte);
    }
    fn schliesse_ab(&mut self, mut e: Einheit, p: &[Punkt]) {
        let mut v = vec![("stand".to_string(), e.id.clone(), None)];
        if p.is_empty() {
            v.push(("einheiten".into(), e.id, None));
        } else {
            e.fertig = true;
            e.werte = Some(kennzahlen(p));
            e.umriss = umriss(p, 24);
            v.push(kopf_eintrag(&e));
            self.zuletzt = Some(e.id.clone());
            self.einheiten.push(e);
            self.einheiten.sort_by(|a, b| a.id.cmp(&b.id));
        }
        self.wirkungen.push(Wirkung::Speichere { eintraege: v });
    }
    fn verwirf(&mut self, id: &str) -> Result<(), String> {
        if let Some((e, p, _)) = self.offen.take_if(|o| o.0.id == id) {
            let mut v = vec![("stand".to_string(), e.id.clone(), None), ("einheiten".into(), e.id.clone(), None)];
            v.extend((0..p.len().div_ceil(STUECK)).map(|i| ("punkte".to_string(), stueck_schluessel(&e.id, i), None)));
            self.wirkungen.push(Wirkung::Speichere { eintraege: v });
            return Ok(());
        }
        let i = self.einheiten.iter().position(|e| e.id == id).ok_or(t("Diese Einheit gibt es nicht mehr."))?;
        let e = self.einheiten.remove(i);
        let stuecke = (e.werte.map_or(0, |w| w.dauer_s) as usize).div_ceil(STUECK);
        let mut v = vec![("einheiten".to_string(), id.to_string(), None)];
        v.extend((0..stuecke).map(|i| ("punkte".to_string(), stueck_schluessel(id, i), None)));
        self.wirkungen.push(Wirkung::Speichere { eintraege: v });
        if self.zuletzt.as_deref() == Some(id) {
            self.zuletzt = None;
        }
        Ok(())
    }

    // ---- Zeit ----

    fn zeit_bis(&mut self, ziel: f64) {
        if ziel - self.jetzt > LUECKE_MS {
            self.pausiere(Pausengrund::Unterbrochen);
            self.jetzt = ziel;
        }
        while self.jetzt < ziel {
            let ms = (ziel - self.jetzt).min(SCHRITT_MS);
            self.jetzt += ms;
            self.schritt(ms);
        }
        self.verbinde_faellige();
        self.vollende_trennungen();
        self.vollende_titelwechsel();
        self.frage_musik();
    }
    fn schritt(&mut self, ms: f64) {
        if self.demo.is_some() {
            self.verbinde_faellige();
        }
        let jetzt = self.jetzt;
        for (id, merkmal, b) in self.demo.as_mut().map(|s| s.takt(jetzt)).unwrap_or_default() {
            self.daten(id, merkmal, &b);
        }
        self.fahre(ms);
        self.sende_steuerung();
        self.gruesse_clicks();
    }
    /// Tempo der Trainerrolle, ohne Gangschaltung.
    fn rollentempo(&self) -> Option<f64> {
        let id = &self.trainer.as_ref()?.0;
        self.geraete.iter().find(|g| g.b.id == *id)?.werte.wert(Groesse::Tempo, self.jetzt)
    }
    /// Gemessenes Tempo. In einem virtuellen Gang dreht das gedachte Rad anders als die Rolle.
    fn tempo(&self) -> Option<f64> {
        let (t, g) = self.wert(Groesse::Tempo)?;
        let gang = self.fahrt.as_ref().filter(|f| g.ist_trainer() && f.steigung_ziel().is_some()).map_or(1.0, |f| schaltung::faktor(f.gang));
        Some(t * gang)
    }
    fn sende_steuerung(&mut self) {
        let tempo = self.rollentempo();
        let Some((id, t)) = &mut self.trainer else { return };
        if let Some(f) = self.fahrt.as_ref().filter(|f| f.pausiert.is_none()) {
            if t.aktiv() {
                t.setze(f.vorgabe(t, tempo));
            }
        }
        let (befehl, fehler) = t.takt(self.jetzt);
        if let Some(daten) = befehl {
            match &mut self.demo {
                Some(s) => s.schreibe(id, &daten),
                None => self.wirkungen.push(Wirkung::Schreibe { id: id.clone(), merkmal: t.protokoll().merkmal(), daten }),
            }
        }
        self.steuerfehler(fehler);
    }
    fn gruesse_clicks(&mut self) {
        let (jetzt, faehrt) = (self.jetzt, self.fahrt.is_some());
        for g in &mut self.geraete {
            let zweiteilig = click::ist_zweiteilig(&g.b.dienste);
            let Some(b) = g.click.as_mut().and_then(|c| c.takt(zweiteilig, faehrt, jetzt)) else { continue };
            match &mut self.demo {
                Some(s) => s.schreibe(&g.b.id, b),
                None => self.wirkungen.push(Wirkung::Schreibe { id: g.b.id.clone(), merkmal: uuid::CLICK_SCHREIBEN, daten: b.to_vec() }),
            }
        }
    }
    fn steht_still(&mut self, tritt: Option<bool>, ms: f64) -> bool {
        let rollt = self.wert(Groesse::Tempo).is_some_and(|t| t.0 >= 5.0);
        let Some(f) = &mut self.fahrt else { return false };
        f.ohne_tritt &= tritt != Some(true);
        // Bergab rollen gehört zur Fahrt, bei fester Zielleistung zählt nur Treten.
        let haelt = tritt == Some(false) && !f.ohne_tritt && !(rollt && (f.modus != Modus::Erg || f.ziel().is_none()));
        f.steht_ms = if haelt { f.steht_ms + ms } else { 0.0 };
        f.steht_ms >= STILLSTAND_MS
    }
    /// Eigene Leistungsangabe des Trainers und die maßgebliche, wenn sie von einem anderen Gerät kommt: (Trainer, Quelle, Kennung).
    fn zwei_leistungen(&self) -> Option<(f64, f64, String)> {
        let id = &self.trainer.as_ref()?.0;
        let (_, g) = self.wert(Groesse::Leistung).filter(|w| w.1.b.id != *id)?;
        let eigene = self.geraete.iter().find(|g| g.b.id == *id)?.werte.leistung(5000.0, self.jetzt)?;
        Some((eigene, g.werte.leistung(5000.0, self.jetzt)?, g.b.id.clone()))
    }
    fn fahre(&mut self, ms: f64) {
        let tritt = self.tritt();
        match self.fahrt.as_ref().map(|f| f.pausiert) {
            Some(None) => {}
            Some(Some(Pausengrund::Stillstand)) if tritt == Some(true) => self.fahre_weiter(),
            _ => return,
        }
        if self.steht_still(tritt, ms) {
            return self.pausiere(Pausengrund::Stillstand);
        }
        let watt = self.wert(Groesse::Leistung).and_then(|(_, g)| g.werte.leistung(1000.0, self.jetzt));
        let tf = self.wert(Groesse::Trittfrequenz).map(|w| w.0);
        let puls = self.wert(Groesse::Puls).map(|w| w.0);
        let gemessen = self.tempo();
        let kg = self.profil.gewicht_kg;
        let hundertstel = |g| self.wert(g).map(|w| (w.0 * 100.0).round() as u16);
        let (kern, haut) = (hundertstel(Groesse::Kerntemperatur), hundertstel(Groesse::Hauttemperatur));
        let zwei = self.zwei_leistungen();
        let Some(f) = &mut self.fahrt else { return };

        f.abgleich.von(zwei.as_ref().map(|z| z.2.as_str()));
        if f.modus == Modus::Erg && f.ziel().is_some() && self.trainer.is_some() {
            let ziel_tf = f.plan().and_then(|a| a.aktuell()?.trittfrequenz).map(f64::from);
            f.schutz.takt(tritt == Some(false), tf, ziel_tf, gemessen, ms);
            if let Some((trainer, messer, _)) = zwei.filter(|_| f.schutz.faktor.is_none()) {
                f.abgleich.miss(trainer, messer, ms);
            }
        } else {
            f.schutz = Ergschutz::default();
        }
        // Bricht die Leistung kurz ab, rollt das Rad aus. Ganz ohne Leistung zählt der Tempo-Sensor.
        f.strassentempo = match (watt, f.strassentempo) {
            (None, None) => None,
            (w, v) => Some(strasse::weiter(v.unwrap_or(0.0), w.unwrap_or(0.0), f.steigung_ziel().unwrap_or(0.0), kg, ms)).filter(|v| w.is_some() || *v > 1.0),
        };
        let tempo = f.strassentempo.or(gemessen);
        let ziel = f.ziel().map(|z| z.round() as u16);
        let sekunden = (f.fahrzeit_ms / 1000.0).floor();
        f.fahrzeit_ms += ms;
        let neu = (f.fahrzeit_ms / 1000.0).floor();
        if neu > sekunden {
            let v = ((neu * 1000.0 + f.pausen_ms) / 1000.0).floor() as u32;
            f.punkte.push(Punkt(
                v,
                watt.map(|w| w.round().clamp(0.0, 3000.0) as u16),
                tf.map(|t| t.round().clamp(0.0, 250.0) as u8),
                puls.map(|p| p.round().clamp(0.0, 250.0) as u8),
                tempo.map(|t| (t * 10.0).round().clamp(0.0, 2000.0) as u16),
                ziel,
                Zusatz { steigung: f.steigung_ziel().map(|s| (s * 10.0).round() as i16), kern, haut, rr: std::mem::take(&mut f.rr) },
            ));
        }
        let mut ende = false;
        let schritte = f.ablauf.as_mut().map(|a| a.weiter(ms)).unwrap_or_default();
        for s in schritte {
            let ton = match s {
                Schritt::Vorwarnung => Ton::Vorwarnung,
                Schritt::Wechsel => {
                    f.neuer_abschnitt();
                    Ton::Wechsel
                }
                // Der Abschluss des Abschnitts folgt unten in `vollende`.
                Schritt::Ende => {
                    ende = true;
                    Ton::Ende
                }
            };
            if self.profil.toene {
                self.wirkungen.push(Wirkung::Ton { ton });
            }
        }
        if ende {
            self.vollende();
        }
        if ende || neu > sekunden {
            self.sichere();
        }
    }

    // ---- Ansicht ----

    fn sprache(&self) -> usize {
        sprache::KUERZEL.iter().position(|k| *k == self.profil.sprache).unwrap_or(self.systemsprache)
    }
    fn ansicht(&self) -> Value {
        if !self.bereit {
            return Value::Null;
        }
        let quellen: serde_json::Map<String, Value> = GROESSEN
            .iter()
            .map(|g| {
                let alle: Vec<_> = self.geraete.iter().map(|x| Kandidat { id: &x.b.id, dienste: &x.b.dienste, werte: &x.werte }).collect();
                let auswahl: Vec<_> = kandidaten(*g, &alle).iter().map(|k| k.id.to_string()).collect();
                let schluessel = json!(g).as_str().unwrap_or_default().to_string();
                (schluessel, json!({ "wahl": self.quellen.wahl(*g), "aktiv": self.wert(*g).map(|w| &w.1.b.id), "auswahl": auswahl }))
            })
            .collect();
        let vorschlag = self.vorschlag.as_deref().and_then(|v| self.workout(v)).or_else(|| self.workouts().next().map(|w| w.clone().fuer(self.profil.ftp)));
        json!({
            "bluetooth": self.bluetooth,
            "demo": self.demo.is_some(),
            "sprache": sprache::KUERZEL[self.sprache()],
            "profil": self.profil,
            "geraete": self.geraete.iter().filter(|g| g.ist_demo() == self.demo.is_some()).map(|g| json!({
                "id": g.b.id, "name": g.b.anzeigename(), "zustand": g.zustand, "gewollt": g.gewollt, "auswahl_noetig": g.auswahl_noetig,
                "trainer": g.ist_trainer(), "click": g.ist_click(), "dienste": g.b.dienste,
                "puls": g.werte.wert(Groesse::Puls, self.jetzt), "leistung": g.werte.wert(Groesse::Leistung, self.jetzt),
            })).collect::<Vec<_>>(),
            "gruppen": self.sammlungen,
            "musik": self.musikansicht(),
            "click": self.clickansicht(),
            "gefunden": self.gefunden.iter().map(|g| json!({ "id": g.id, "name": g.anzeigename(), "dienste": g.dienste, "click": click::ist_click(&g.dienste) })).collect::<Vec<_>>(),
            "sucht": self.sucht,
            "quellen": quellen,
            "werte": self.messwerte(),
            "vorschlag": vorschlag.map(|w| w.info(self.profil.ftp)),
            "offen": self.offen.as_ref().map(|(e, p, _)| json!({ "id": e.id, "name": e.name, "start": e.start, "dauer_s": p.len() })),
            "fahrt": self.fahrt.as_ref().map(|f| self.fahrtansicht(f)),
            "zuletzt": self.zuletzt,
            "meldung": self.meldung,
            "steuerung_offen": self.trainer.as_ref().is_some_and(|t| !t.1.ist_frei()),
        })
    }
    /// Alles für die Anleitung und die Hinweise; ohne verbundenen Click null.
    fn clickansicht(&self) -> Value {
        let da: Vec<(&Geraet, &Click)> = self.geraete.iter().filter_map(|g| Some((g, g.click.as_ref()?))).collect();
        if da.is_empty() {
            return Value::Null;
        }
        let zweiteilig = da.iter().any(|(g, _)| click::ist_zweiteilig(&g.b.dienste));
        let nur_rechts = self.nur_rechts();
        json!({
            "nur_rechts": nur_rechts,
            "belegung": click::belegung(zweiteilig, nur_rechts, self.lautstaerke_stellbar()).iter().map(|(k, f)| (json!(f).as_str().unwrap_or_default().to_string(), json!(k))).collect::<serde_json::Map<_, _>>(),
            "neu": self.fahrt.is_none() && !(if self.demo.is_some() { self.demo_erklaert } else { self.profil.click_erklaert }),
            "zweiteilig": zweiteilig,
            "teile": da.iter().map(|(g, c)| json!({ "id": g.b.id, "seite": g.b.seite, "bereit": c.bereit, "gesperrt": c.gesperrt, "batterie": c.batterie })).collect::<Vec<_>>(),
            "auswahl": self.click_auswahl,
            "gedrueckt": da.iter().flat_map(|(_, c)| &c.gedrueckt).collect::<Vec<_>>(),
            "zaehler": self.click_zaehler.iter().map(|(k, n)| (json!(k).as_str().unwrap_or_default().to_string(), json!(n))).collect::<serde_json::Map<_, _>>(),
        })
    }
    fn messwerte(&self) -> Value {
        json!({
            "leistung": self.wert(Groesse::Leistung).and_then(|(_, g)| g.werte.leistung(self.mittel_ms(), self.jetzt)).map(|w| w.max(0.0).round()),
            "trittfrequenz": self.wert(Groesse::Trittfrequenz).map(|w| w.0.round()),
            "puls": self.wert(Groesse::Puls).map(|w| w.0.round()),
            "tempo": self.fahrt.as_ref().and_then(|f| f.strassentempo).or_else(|| self.tempo()).map(|v| (v * 10.0).round() / 10.0),
            "kerntemperatur": self.wert(Groesse::Kerntemperatur).map(|w| w.0),
            "hauttemperatur": self.wert(Groesse::Hauttemperatur).map(|w| w.0),
        })
    }
    fn fahrtansicht(&self, f: &Fahrt) -> Value {
        let t = self.trainer.as_ref().map(|t| &t.1);
        // Angezeigt und verglichen wird, was der Trainer wirklich halten soll.
        let ziel_roh = f.ziel();
        let bereich = t.and_then(|t| t.leistungsbereich).filter(|_| f.modus == Modus::Erg);
        let ziel = ziel_roh.map(|z| match bereich {
            Some(b) => b.begrenze(z * f.schutz.faktor()) as f64,
            None => z,
        });
        let ist = self.wert(Groesse::Leistung).and_then(|(_, g)| g.werte.leistung(self.mittel_ms(), self.jetzt));
        let abweichung = match (ist, ziel, f.pausiert) {
            // Solange die Last noch steigt, sagt ein Vergleich nichts.
            (Some(i), Some(z), None) if f.schutz.faktor.is_none() || f.schutz.gesenkt => Some(if i > z + (z * 0.05).max(10.0) {
                "zu_hoch"
            } else if i < z - (z * 0.05).max(10.0) {
                "zu_niedrig"
            } else {
                "im_ziel"
            }),
            _ => None,
        };
        let ziel_tf = f.plan().and_then(|a| a.aktuell()).and_then(|b| b.trittfrequenz);
        let tritt = self.wert(Groesse::Trittfrequenz).map(|w| w.0.round());
        let abweichung_tf = match (tritt, ziel_tf.map(f64::from), f.pausiert) {
            (Some(i), Some(z), None) => Some(if i > z + 5.0 { "zu_hoch" } else if i < z - 5.0 { "zu_niedrig" } else { "im_ziel" }),
            _ => None,
        };
        let stellwert = match (f.modus, f.plan()) {
            (Modus::Steigung, _) => json!({ "was": "steigung", "wert": f.steigung }),
            (Modus::Widerstand, _) => json!({ "was": "widerstand", "wert": f.widerstand }),
            (Modus::Erg, Some(_)) if f.steigung_ziel().is_some() => json!({ "was": "gang", "wert": f.gang }),
            (_, Some(a)) => json!({ "was": "intensitaet", "wert": a.intensitaet }),
            (Modus::Erg, None) => json!({ "was": "leistung", "wert": f.leistung_w }),
            (Modus::Ohne, None) => Value::Null,
        };
        let runde_ab = (*f.e.runden.last().unwrap_or(&0) as usize).min(f.punkte.len());
        let (gesamt, runde) = (kennzahlen(&f.punkte), kennzahlen(&f.punkte[runde_ab..]));
        json!({
            "name": f.e.name,
            "workout": f.plan().map(|a| &a.workout).map(|w| w.info(f.e.ftp)),
            "ftp": f.e.ftp,
            "pausiert": f.pausiert,
            "zeit_s": (f.fahrzeit_ms / 1000.0).floor(),
            "titel": f.plan().map_or_else(|| if f.ablauf.is_some() { sprache::t("Workout geschafft").into() } else if f.e.runden.len() > 1 { tf("Runde {}", &[&f.e.runden.len()]) } else { sprache::t("Freie Fahrt").into() }, |a| a.titel()),
            "rest_s": f.plan().map(|a| (a.rest_ms() / 1000.0).ceil()),
            "geschafft": f.ablauf.is_some() && f.plan().is_none(),
            "zurueck": !f.spruenge.is_empty(),
            "block": f.plan().map(|a| a.block),
            "position_s": f.plan().map(|a| a.position_s()),
            "spur": f.plan().map(|a| spur(&f.punkte, &f.wege, a.workout.bloecke.iter().map(|b| b.dauer).sum(), 400)),
            "verlauf": f.plan().is_none().then(|| verlauf(&f.punkte, 240)).map(|(watt, stellen)| json!({ "watt": watt, "stellen": stellen })),
            "danach": f.plan().and_then(|a| a.workout.bloecke.get(a.block + 1)).map(|b| json!({ "art": b.art, "dauer_s": b.dauer, "tf": b.trittfrequenz, "steigung": b.steigung.map(|s| s[0]), "watt": b.leistung.map(|l| (l[0] * f.e.ftp * f.plan().map_or(1.0, |a| a.intensitaet as f64 / 100.0)).round()) })),
            "text": if f.ablauf.is_some() && f.plan().is_none() { Some(sprache::t("Du fährst frei weiter, solange du magst.")) } else { f.plan().and_then(|a| a.text()) },
            "ziel_tf": ziel_tf,
            "abweichung_tf": abweichung_tf,
            "ziel_w": ziel.map(f64::round),
            "ziel_steigung": f.steigung_ziel().filter(|_| f.modus == Modus::Steigung || f.plan().is_some_and(|a| a.steigung().is_some())),
            "schaltung": (f.schaltbar() && t.is_some_and(|t| t.kann_steigung() || t.kann_widerstand())).then(|| json!({ "gang": f.gang, "gaenge": schaltung::GAENGE, "neutral": schaltung::NEUTRAL })),
            "abweichung": abweichung,
            "modus": f.modus,
            "modi": self.modi(),
            "stellwert": stellwert,
            "steuert": t.is_some_and(Trainer::steuert),
            "trainer_da": t.is_some(),
            "runde": { "nr": f.e.runden.len(), "dauer_s": runde.dauer_s, "leistung": runde.leistung },
            "gesamt": gesamt,
            "zone": ist.map(|w| zone(w, f.e.ftp, &self.profil.zonen) + 1),
            "watt_pro_kg": ist.map(|w| w / f.e.gewicht_kg),
            "hinweise": self.hinweise(f, ziel_roh, bereich),
        })
    }
    fn hinweise(&self, f: &Fahrt, ziel: Option<f64>, bereich: Option<crate::protokoll::Bereich>) -> Vec<String> {
        let mut v = vec![];
        let mut trainer_fehlt = false;
        for g in self.geraete.iter().filter(|g| g.zustand != Zustand::Verbunden && f.benutzt.contains(&g.b.id)) {
            let name = g.b.anzeigename();
            let text = if !g.gewollt {
                tf("{} getrennt.", &[&name])
            } else if g.auswahl_noetig {
                tf("{} getrennt. Bitte unter „Geräte“ neu auswählen.", &[&name])
            } else if g.ist_click() {
                tf("{} schläft. Ein Tastendruck weckt ihn.", &[&name])
            } else {
                tf("{} getrennt, wird neu verbunden …", &[&name])
            };
            trainer_fehlt |= g.ist_trainer();
            v.push(text);
        }
        if self.geraete.iter().any(|g| g.click.as_ref().is_some_and(|c| c.gesperrt)) {
            v.push(sprache::t("Der linke Click ist gesperrt. Rechts geht es weiter: B leichter, Z überspringen.").into());
        }
        match f.pausiert {
            Some(Pausengrund::Steuerfehler) => v.push(sprache::t("Der Trainer nimmt keine Vorgaben an. „Weiter“ versucht es erneut.").into()),
            Some(Pausengrund::Unterbrochen) => v.push(sprache::t("Die App war kurz unterbrochen, zum Beispiel durch den Ruhezustand.").into()),
            Some(Pausengrund::Stillstand) => v.push(sprache::t("Die Uhr läuft, sobald du trittst.").into()),
            Some(_) => {}
            None => {
                if self.trainer.is_none() && !trainer_fehlt && f.modus != Modus::Ohne {
                    v.push(sprache::t("Kein Trainer verbunden: Ziele werden nur angezeigt.").into());
                }
                if self.trainer.is_some() && f.modus != Modus::Ohne && !self.modi().contains(&f.modus) {
                    v.push(sprache::t("Der Trainer unterstützt diese Betriebsart nicht.").into());
                }
                if let Some((_, t)) = self.trainer.as_ref().filter(|t| t.1.aktiv() && !t.1.kann_steigung()) {
                    if f.modus == Modus::Erg && f.plan().is_some_and(|a| a.steigung().is_some()) {
                        v.push(if t.kann_widerstand() { sprache::t("Der Trainer kann keine Steigung; der Widerstand kommt ihr nur nahe.") } else { sprache::t("Der Trainer kann keine Steigung; sie wird nur angezeigt.") }.into());
                    }
                }
                if f.schutz.gesenkt {
                    v.push(sprache::t("Ziel kurz gesenkt. Tritt wieder an, dann steigt es sanft.").into());
                }
                if let (Some(z), Some(b)) = (ziel, bereich) {
                    if z.round() > b.max as f64 && self.trainer.as_ref().is_some_and(|t| !t.1.bestaetigt()) {
                        v.push(tf("Dieser Trainer meldet keine Grenzen. Die App stellt höchstens {} W ein.", &[&b.max]));
                    } else if z.round() > b.max as f64 {
                        v.push(tf("Der Trainer kann höchstens {} W.", &[&b.max]));
                    } else if z.round() < b.min as f64 {
                        v.push(tf("Der Trainer kann nicht unter {} W.", &[&b.min]));
                    }
                }
                if self.quellen.leistung.is_none() {
                    if let (Some((_, g)), true) = (self.wert(Groesse::Leistung), self.geraete.iter().any(|g| !g.ist_trainer() && g.b.dienste.contains(&uuid::DIENST_LEISTUNG) && f.benutzt.contains(&g.b.id))) {
                        if g.ist_trainer() {
                            v.push(t("Leistung kommt vorübergehend vom Trainer.").into());
                        }
                    }
                }
            }
        }
        v
    }
    /// Nur für Tests: Zugriff auf den simulierten Trainer.
    pub fn simulation(&mut self) -> Option<&mut Simulation> {
        self.demo.as_mut()
    }
}
