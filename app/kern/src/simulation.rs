//! Simulierte Geräte für Demo und Tests. Sie sprechen dieselben Bytes wie echte Geräte und bilden
//! die Eigenheiten des Van Rysel nach: keine Trittfrequenz, 50 bis 600 W, zehn fremde Bytes am Ende,
//! im ERG geglättete Leistung. Statt des FTMS-Trainers lässt sich einer mit Tacx- oder Wahoo-Protokoll wählen.

use crate::{click::{self, Knopf}, protokoll::uuid, trainer::Protokoll, weitere};

pub const TRAINER: &str = "demo:trainer";
pub const PEDALE: &str = "demo:pedale";
pub const PULS: &str = "demo:puls";
pub const CORE: &str = "demo:core";
pub const TASTEN: &str = "demo:tasten";
/// Der zweiteilige Zwift Click. Er verbindet sich erst auf Wunsch.
pub const CLICK_LINKS: &str = "demo:click-links";
pub const CLICK_RECHTS: &str = "demo:click-rechts";
const IDS: [&str; 7] = [TRAINER, PEDALE, PULS, CORE, TASTEN, CLICK_LINKS, CLICK_RECHTS];
pub fn geraete(p: Protokoll) -> [(&'static str, &'static str, &'static [u16]); 7] {
    let trainer: (&str, &[u16]) = match p {
        Protokoll::Ftms => ("Demo-Trainer", &[uuid::DIENST_FTMS]),
        Protokoll::Tacx => ("Demo-Trainer (Tacx)", &[uuid::DIENST_TACX]),
        Protokoll::Wahoo => ("Demo-Trainer (Wahoo)", &[uuid::DIENST_LEISTUNG, uuid::WAHOO_STEUERUNG]),
    };
    [
        (TRAINER, trainer.0, trainer.1),
        (PEDALE, "Demo-Pedale", &[uuid::DIENST_LEISTUNG]),
        (PULS, "Demo-Pulsgurt", &[uuid::DIENST_PULS]),
        (CORE, "Demo-CORE", &[uuid::DIENST_CORE]),
        (TASTEN, "Demo-Lenkertasten", &[uuid::DIENST_TASTEN]),
        (CLICK_LINKS, "Demo-Click", &[uuid::DIENST_CLICK_2]),
        (CLICK_RECHTS, "Demo-Click", &[uuid::DIENST_CLICK_2]),
    ]
}
const MIN_W: i16 = 50;
const MAX_W: i16 = 600;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Last {
    Standard,
    Leistung(f64),
    Steigung(f64),
    Widerstand(f64),
}

pub type Paket = (&'static str, u16, Vec<u8>);

#[derive(Debug)]
pub struct Simulation {
    art: Protokoll,
    zufall: u32,
    verbunden: [bool; 7],
    ausfall_bis: [f64; 7],
    steuerung: bool,
    last: Last,
    leistung: f64,
    puls: f64,
    kurbel: f64,
    /// Radumdrehungen (Wahoo)
    rad: f64,
    kern: f64,
    /// Aktueller Herzschlag: Abstand zum vorigen und Zeit bis dahin, in ms.
    schlag: (f64, f64),
    naechste: [f64; 3],
    letzter: Option<f64>,
    schwach_bis: f64,
    steht_bis: f64,
    /// Pedale zeigen so viel mal die Leistung des Trainers, für Tests.
    pub pedalfaktor: f64,
    antworten: Vec<Paket>,
    /// Pakete, die erst ab dieser Zeit kommen.
    spaeter: Vec<(f64, Paket)>,
    click_gesperrt: bool,
    /// Alle Steuerbefehle, für Tests.
    pub protokoll: Vec<Vec<u8>>,
    /// Trainer beantwortet nichts mehr, für Tests.
    pub stumm: bool,
}

impl Default for Simulation {
    fn default() -> Self {
        Simulation {
            art: Protokoll::Ftms,
            zufall: 7,
            verbunden: [false; 7],
            ausfall_bis: [f64::NEG_INFINITY; 7],
            steuerung: false,
            last: Last::Standard,
            leistung: 90.0,
            puls: 62.0,
            kurbel: 0.0,
            rad: 0.0,
            kern: 37.0,
            schlag: (900.0, 900.0),
            naechste: [0.0; 3],
            letzter: None,
            schwach_bis: f64::NEG_INFINITY,
            steht_bis: f64::NEG_INFINITY,
            pedalfaktor: 1.0,
            antworten: vec![],
            spaeter: vec![],
            click_gesperrt: false,
            protokoll: vec![],
            stumm: false,
        }
    }
}

fn platz(id: &str) -> Option<usize> {
    IDS.iter().position(|g| *g == id)
}

impl Simulation {
    pub fn neu(art: Protokoll) -> Self {
        Simulation { art, ..Default::default() }
    }
    pub fn art(&self) -> Protokoll {
        self.art
    }
    /// Drückt Lenkertasten und lässt sie wieder los.
    pub fn druecke(&mut self, tasten: &[u8]) {
        for zustand in [1, 0] {
            let b = [1].into_iter().chain(tasten.iter().flat_map(|t| [*t, zustand])).collect();
            self.antworten.push((TASTEN, uuid::TASTEN, b));
        }
    }
    /// Drückt kurz eine Taste am Click. Der linke Teil reicht Tasten des rechten verspätet weiter.
    pub fn druecke_click(&mut self, k: Knopf) {
        let (jetzt, b) = (self.letzter.unwrap_or(0.0), click::maske(k));
        let frei = click::maske_frei();
        let mut sende = |ab: f64, id| {
            self.spaeter.push((ab, (id, uuid::CLICK_MELDUNG, b.clone())));
            self.spaeter.push((ab + 250.0, (id, uuid::CLICK_MELDUNG, frei.clone())));
        };
        if !k.ist_links() {
            sende(jetzt, CLICK_RECHTS);
        }
        if !self.click_gesperrt {
            sende(if k.ist_links() { jetzt } else { jetzt + 150.0 }, CLICK_LINKS);
        }
    }
    pub fn sperre_click(&mut self, an: bool) {
        self.click_gesperrt = an;
        self.antworten.push((CLICK_LINKS, uuid::CLICK_MELDUNG, vec![0xFF, 5, 0, 0xEA, 5, 2, 0x10, an as u8]));
    }
    /// Gleichverteilt in -1..1, auf jeder Plattform dieselbe Folge.
    fn rauschen(&mut self) -> f64 {
        self.zufall = self.zufall.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.zufall >> 8) as f64 / 8_388_608.0 - 1.0
    }
    pub fn verbinde(&mut self, id: &str, jetzt: f64) -> bool {
        let Some(i) = platz(id).filter(|i| jetzt >= self.ausfall_bis[*i]) else { return false };
        self.verbunden[i] = true;
        if i == 0 && self.art == Protokoll::Ftms {
            self.antworten.extend([
                (TRAINER, uuid::FTMS_FEATURE, vec![0x02, 0x40, 0, 0, 0x0C, 0x20, 0, 0]),
                (TRAINER, uuid::LEISTUNGSBEREICH, [MIN_W.to_le_bytes(), MAX_W.to_le_bytes(), 1i16.to_le_bytes()].concat()),
                (TRAINER, uuid::WIDERSTANDSBEREICH, vec![0, 100, 1]),
            ]);
        }
        for (id, serie) in [(CLICK_LINKS, "0B-DEMO"), (CLICK_RECHTS, "0A-DEMO")].into_iter().filter(|c| platz(c.0) == Some(i)) {
            self.antworten.extend([(id, uuid::BATTERIESTAND, vec![90]), (id, uuid::SERIENNUMMER, serie.into())]);
        }
        true
    }
    pub fn trenne(&mut self, id: &str) {
        if let Some(i) = platz(id) {
            self.verbunden[i] = false;
            if i == 0 {
                self.steuerung = false;
                self.last = Last::Standard;
                self.antworten.retain(|a| a.0 != TRAINER);
            }
        }
    }
    /// Verbindungsabbruch, der erst nach `ms` wieder eine Verbindung zulässt.
    pub fn ausfall(&mut self, id: &str, ms: f64, jetzt: f64) {
        self.trenne(id);
        if let Some(i) = platz(id) {
            self.ausfall_bis[i] = jetzt + ms;
        }
    }
    /// Lässt die Trittfrequenz einbrechen.
    pub fn schwach_treten(&mut self, ms: f64, jetzt: f64) {
        self.schwach_bis = jetzt + ms;
    }
    /// Hört ganz auf zu treten.
    pub fn nicht_treten(&mut self, ms: f64, jetzt: f64) {
        self.steht_bis = jetzt + ms;
    }
    pub fn schreibe(&mut self, id: &str, b: &[u8]) {
        for c in [CLICK_LINKS, CLICK_RECHTS].into_iter().filter(|c| *c == id && b == click::GRUSS) {
            self.antworten.push((c, uuid::CLICK_ANTWORT, b.to_vec()));
        }
        if id != TRAINER || !self.verbunden[0] || b.is_empty() {
            return;
        }
        self.protokoll.push(b.to_vec());
        if self.stumm {
            return;
        }
        match self.art {
            Protokoll::Ftms => self.ftms(b),
            Protokoll::Tacx => {
                let Some(s) = weitere::fec_seite(b) else { return };
                let wert = u16::from_le_bytes([s[5], s[6]]) as f64;
                match s[0] {
                    0x30 => self.last = Last::Widerstand(s[7] as f64 / 2.0),
                    0x31 => self.last = Last::Leistung(u16::from_le_bytes([s[6], s[7]]) as f64 / 4.0),
                    0x33 => self.last = Last::Steigung(wert / 100.0 - 200.0),
                    _ => {}
                }
            }
            Protokoll::Wahoo => {
                let wert = b.get(1..3).map_or(0.0, |x| u16::from_le_bytes([x[0], x[1]]) as f64);
                if b[0] == 0x20 {
                    self.steuerung = b[1..] == [0xEE, 0xFC];
                } else if self.steuerung {
                    match b[0] {
                        0x40 => self.last = Last::Widerstand(100.0 - wert / 163.83),
                        0x42 => self.last = Last::Leistung(wert),
                        0x46 => self.last = Last::Steigung(wert / 327.675 - 100.0),
                        _ => {}
                    }
                }
                let ergebnis = if self.steuerung { 1 } else { 2 };
                self.antworten.push((TRAINER, uuid::WAHOO_STEUERUNG, vec![ergebnis, b[0], 1, 0]));
            }
        }
    }
    fn ftms(&mut self, b: &[u8]) {
        let zahl = |i: usize| b.get(i..i + 2).map(|x| i16::from_le_bytes([x[0], x[1]]));
        let ergebnis = if b[0] != 0 && !self.steuerung {
            5
        } else {
            match b[0] {
                0x00 => {
                    self.steuerung = true;
                    1
                }
                0x01 => {
                    self.steuerung = false;
                    self.last = Last::Standard;
                    1
                }
                0x04 => b.get(1).filter(|w| **w <= 100).map_or(3, |w| {
                    self.last = Last::Widerstand(*w as f64);
                    1
                }),
                0x05 => zahl(1).filter(|w| (MIN_W..=MAX_W).contains(w)).map_or(3, |w| {
                    self.last = Last::Leistung(w as f64);
                    1
                }),
                0x07 => 1,
                0x11 => zahl(3).map_or(3, |s| {
                    self.last = Last::Steigung(s as f64 / 100.0);
                    1
                }),
                _ => 2,
            }
        };
        self.antworten.push((TRAINER, uuid::STEUERPUNKT, vec![0x80, b[0], ergebnis]));
    }

    pub fn takt(&mut self, jetzt: f64) -> Vec<Paket> {
        let dt = self.letzter.map_or(0.0, |l| (jetzt - l).clamp(0.0, 1000.0) / 1000.0);
        self.letzter = Some(jetzt);
        let schwach = jetzt < self.schwach_bis;
        let steht = jetzt < self.steht_bis;
        let soll = match self.last {
            Last::Standard => 95.0,
            Last::Leistung(w) => w,
            Last::Steigung(s) => (150.0 + 28.0 * s).clamp(40.0, 420.0),
            Last::Widerstand(w) => 80.0 + 2.6 * w,
        };
        let soll = if schwach && !matches!(self.last, Last::Leistung(_)) { soll * 0.4 } else { soll };
        self.leistung += (soll - self.leistung) * (dt * 0.6).min(1.0);
        self.puls += (72.0 + self.leistung * 0.34 - self.puls) * (dt * 0.03).min(1.0);
        if steht {
            self.leistung = 0.0;
        }
        let tritt = if steht { 0.0 } else if schwach { 34.0 } else { 88.0 };
        self.kurbel += tritt / 60.0 * dt;
        self.kern += (36.9 + self.puls * 0.011 - self.kern) * (dt * 0.002).min(1.0);

        let (faellig, spaeter) = std::mem::take(&mut self.spaeter).into_iter().partition(|p| p.0 <= jetzt);
        self.spaeter = spaeter;
        self.antworten.extend(faellig.into_iter().map(|p: (f64, Paket)| p.1));
        let mut v: Vec<Paket> = std::mem::take(&mut self.antworten).into_iter().filter(|a| self.verbunden[platz(a.0).unwrap_or(0)]).collect();
        if jetzt >= self.naechste[0] {
            self.naechste[0] = jetzt + 500.0;
            if self.verbunden[0] {
                let gemeldet = match self.last {
                    Last::Leistung(w) if (w - self.leistung).abs() < 8.0 => w,
                    _ => self.leistung,
                };
                let tempo = if steht { 0.1 } else if schwach { 11.0 } else { 26.0 + self.leistung * 0.03 + self.rauschen() * 0.4 };
                let watt = gemeldet.round() as i16;
                match self.art {
                    Protokoll::Ftms => {
                        let mut b = vec![0x40, 0x00];
                        b.extend(((tempo * 100.0) as u16).to_le_bytes());
                        b.extend(watt.to_le_bytes());
                        b.extend([0xA5; 10]);
                        v.push((TRAINER, uuid::INDOOR_BIKE_DATA, b));
                    }
                    Protokoll::Tacx => {
                        let ([t0, t1], [w0, w1]) = (((tempo / 0.0036) as u16).to_le_bytes(), watt.to_le_bytes());
                        for s in [[0x10, 25, 0, 0, t0, t1, 0xFF, 0x30], [0x19, 0, 0xFF, 0, 0, w0, w1, 0x30]] {
                            v.push((TRAINER, uuid::TACX_LESEN, weitere::fec(s)));
                        }
                    }
                    Protokoll::Wahoo => {
                        // Radumdrehungen mit dem üblichen Umfang von 2,105 m
                        let je_s = tempo / 3.6 / 2.105;
                        self.rad += je_s * 0.5;
                        let zeit = jetzt / 1000.0 - (self.rad - self.rad.floor()) / je_s;
                        let mut b = vec![0x10, 0x00];
                        b.extend(watt.to_le_bytes());
                        b.extend((self.rad.floor() as u32).to_le_bytes());
                        b.extend(((zeit.max(0.0) * 2048.0) as u64 as u16).to_le_bytes());
                        v.push((TRAINER, uuid::LEISTUNGSMESSUNG, b));
                    }
                }
            }
        }
        if jetzt >= self.naechste[1] {
            self.naechste[1] = jetzt + 1000.0;
            let rauschen = self.rauschen() * (3.0 + self.leistung * 0.02);
            let w = if steht { 0.0 } else { self.leistung * self.pedalfaktor + 3.0 + rauschen };
            if self.verbunden[1] {
                // Zeitpunkt der letzten vollen Umdrehung, in 1/1024 s
                let voll = self.kurbel.floor();
                let zeit = jetzt / 1000.0 - (self.kurbel - voll) * 60.0 / f64::max(tritt, 34.0);
                let mut b = vec![0x20, 0x00];
                b.extend((w.round() as i16).to_le_bytes());
                b.extend((voll as u64 as u16).to_le_bytes());
                b.extend(((zeit.max(0.0) * 1024.0) as u64 as u16).to_le_bytes());
                v.push((PEDALE, uuid::LEISTUNGSMESSUNG, b));
            }
            let p = self.puls + self.rauschen();
            let mut b = vec![0b1_0110, p.round() as u8];
            self.schlag.1 -= 1000.0;
            while self.schlag.1 <= 0.0 {
                b.extend(((self.schlag.0 * 1.024) as u16).to_le_bytes());
                self.schlag.0 = 60_000.0 / self.puls * (1.0 + self.rauschen() * 0.03);
                self.schlag.1 += self.schlag.0;
            }
            if self.verbunden[2] {
                v.push((PULS, uuid::PULSMESSUNG, b));
            }
        }
        if jetzt >= self.naechste[2] {
            self.naechste[2] = jetzt + 5000.0;
            if self.verbunden[3] {
                let grad = |t: f64| ((t * 100.0) as i16).to_le_bytes();
                v.push((CORE, uuid::CORE_TEMPERATUR, [&[0b101][..], &grad(self.kern), &grad(self.kern - 3.4), &[0x23]].concat()));
            }
        }
        v
    }
}
