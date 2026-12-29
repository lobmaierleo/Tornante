//! Steuerung eines Trainers: höchstens ein offener Befehl, jeder Wert innerhalb des erlaubten Bereichs, und
//! vor `uebernimm` verlässt kein einziger Steuerbefehl diese Einheit.
//!
//! FTMS bestätigt jeden Befehl und meldet seine Grenzen. Tacx (FE-C) und ältere Wahoo-Trainer tun das nicht:
//! Dort gelten feste, vorsichtige Grenzen, und ein Befehl gilt, solange kein Fehler zurückkommt.

use crate::{protokoll::*, weitere};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const ANTWORTFRIST_MS: f64 = 3000.0;
const MINDESTABSTAND_MS: f64 = 250.0;
/// Wahoo braucht nach einer neuen Zielleistung rund zwei Sekunden.
const ABSTAND_WAHOO_ERG_MS: f64 = 2000.0;
/// Ohne Bestätigung: So lange darf der letzte Befehl unterwegs sein, bevor die Verbindung enden darf.
const NACHLAUF_MS: f64 = 500.0;
/// Trainer ohne gemeldeten Bereich: genug für übliche Intervalle, zu wenig für gefährliche Lasten.
const FESTE_LEISTUNG: Bereich = Bereich { min: 50, max: 400, schritt: 1 };
/// In Prozent der Bremse; mehr als die Hälfte gibt die App ungefragt nie frei.
const FESTER_WIDERSTAND: Bereich = Bereich { min: 0, max: 50, schritt: 1 };

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protokoll {
    #[default]
    Ftms,
    Tacx,
    Wahoo,
}
impl Protokoll {
    /// Hat ein Gerät FTMS, gilt immer FTMS.
    pub fn von(dienste: &[u16]) -> Option<Self> {
        let hat = |d| dienste.contains(&d);
        if hat(uuid::DIENST_FTMS) {
            Some(Protokoll::Ftms)
        } else if hat(uuid::DIENST_TACX) {
            Some(Protokoll::Tacx)
        } else {
            hat(uuid::WAHOO_STEUERUNG).then_some(Protokoll::Wahoo)
        }
    }
    pub fn merkmal(self) -> u16 {
        match self {
            Protokoll::Ftms => uuid::STEUERPUNKT,
            Protokoll::Tacx => uuid::TACX_SCHREIBEN,
            Protokoll::Wahoo => uuid::WAHOO_STEUERUNG,
        }
    }
    fn bytes(self, b: Steuerbefehl) -> Vec<u8> {
        match self {
            Protokoll::Ftms => b.bytes(),
            Protokoll::Tacx => weitere::tacx_befehl(b),
            Protokoll::Wahoo => weitere::wahoo_befehl(b),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Vorgabe {
    /// Watt
    Leistung(f64),
    /// Prozent
    Steigung(f64),
    /// 0 bis 100 % des gemeldeten Bereichs
    Widerstand(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Steuerfehler {
    /// Trainer antwortet nicht oder lehnt ab; der Widerstand wird zurückgenommen.
    NichtSteuerbar,
    /// Rücknahme des Widerstands wurde nicht bestätigt.
    FreigabeUnbestaetigt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Lage {
    Frei,
    Aktiv,
    GibtFrei,
}

#[derive(Debug, Clone, Copy)]
struct Offen {
    befehl: Steuerbefehl,
    gesendet: f64,
    versuch: u8,
}

#[derive(Debug)]
pub struct Trainer {
    protokoll: Protokoll,
    gewicht_kg: f64,
    pub faehig: Faehigkeiten,
    pub leistungsbereich: Option<Bereich>,
    pub widerstandsbereich: Option<Bereich>,
    lage: Lage,
    hat_steuerung: bool,
    gestartet: bool,
    entzogen: u8,
    gewuenscht: Option<Vorgabe>,
    /// Zuletzt gesendete Vorgabe.
    gesetzt: Option<Steuerbefehl>,
    freigabe: VecDeque<Steuerbefehl>,
    offen: Option<Offen>,
    /// Tacx und Wahoo: Schritte, die vor der ersten Steigung schon gesendet sind (Gewicht, Luftwiderstand).
    vorbereitet: usize,
    zuletzt: Option<Steuerbefehl>,
    zuletzt_gesendet: f64,
}

impl Default for Trainer {
    fn default() -> Self {
        Trainer {
            protokoll: Protokoll::Ftms,
            gewicht_kg: 75.0,
            faehig: Faehigkeiten::default(),
            leistungsbereich: None,
            widerstandsbereich: None,
            lage: Lage::Frei,
            hat_steuerung: false,
            gestartet: false,
            entzogen: 0,
            gewuenscht: None,
            gesetzt: None,
            freigabe: VecDeque::new(),
            offen: None,
            vorbereitet: 0,
            zuletzt: None,
            zuletzt_gesendet: f64::NEG_INFINITY,
        }
    }
}

impl Trainer {
    pub fn neu(protokoll: Protokoll, gewicht_kg: f64) -> Self {
        let t = Trainer { protokoll, gewicht_kg, ..Default::default() };
        if protokoll == Protokoll::Ftms {
            return t;
        }
        Trainer { faehig: Faehigkeiten { widerstand: true, leistung: true, simulation: true }, leistungsbereich: Some(FESTE_LEISTUNG), widerstandsbereich: Some(FESTER_WIDERSTAND), ..t }
    }
    pub fn protokoll(&self) -> Protokoll {
        self.protokoll
    }
    /// Der Trainer meldet Grenzen und bestätigt Befehle.
    pub fn bestaetigt(&self) -> bool {
        self.protokoll == Protokoll::Ftms
    }
    pub fn kann_erg(&self) -> bool {
        self.faehig.leistung && self.leistungsbereich.is_some()
    }
    pub fn kann_steigung(&self) -> bool {
        self.faehig.simulation
    }
    pub fn kann_widerstand(&self) -> bool {
        self.faehig.widerstand && self.widerstandsbereich.is_some()
    }
    pub fn aktiv(&self) -> bool {
        self.lage == Lage::Aktiv
    }
    /// Weder Steuerung noch laufende Freigabe.
    pub fn ist_frei(&self) -> bool {
        self.lage == Lage::Frei
    }
    /// Bestätigte Steuerung, also mehr als nur der Wunsch danach.
    pub fn steuert(&self) -> bool {
        self.aktiv() && self.hat_steuerung && self.gesetzt.is_some()
    }
    /// Tatsächlich gesendete Zielleistung.
    pub fn zielleistung(&self) -> Option<i16> {
        match self.gesetzt {
            Some(Steuerbefehl::Zielleistung(w)) if self.aktiv() => Some(w),
            _ => None,
        }
    }

    pub fn uebernimm(&mut self) {
        if self.lage != Lage::Aktiv {
            self.lage = Lage::Aktiv;
            self.freigabe.clear();
            self.gestartet = false;
            self.entzogen = 0;
            self.gesetzt = None;
            self.vorbereitet = 0;
        }
    }
    pub fn setze(&mut self, v: Option<Vorgabe>) {
        self.gewuenscht = v;
    }
    /// Widerstand zurücknehmen und Steuerung abgeben.
    pub fn gib_frei(&mut self) {
        if self.lage == Lage::Aktiv {
            self.lage = Lage::GibtFrei;
            self.gewuenscht = None;
            // Eine unbeantwortete Zielvorgabe nicht wiederholen, sonst käme die alte Last vor der Entlastung.
            if let Some(o) = self.offen.as_mut().filter(|o| o.befehl != Steuerbefehl::SteuerungAnfordern) {
                o.versuch = 1;
            }
            self.freigabe = if self.bestaetigt() { self.entlastung().into_iter().chain([Steuerbefehl::Zuruecksetzen]).collect() } else { [Steuerbefehl::Widerstand(0)].into() };
        }
    }
    /// Erst leichter stellen, dann zurücksetzen: So bleibt auch ein Trainer leicht, der den Reset übergeht.
    fn entlastung(&self) -> Option<Steuerbefehl> {
        match self.gesetzt? {
            Steuerbefehl::Zielleistung(_) => self.leistungsbereich.map(|b| Steuerbefehl::Zielleistung(b.begrenze(f64::NEG_INFINITY))),
            Steuerbefehl::Steigung(s) => Some(Steuerbefehl::Steigung(s.min(0))),
            Steuerbefehl::Widerstand(_) => self.widerstandsbereich.map(|b| Steuerbefehl::Widerstand(b.min as u8)),
            _ => None,
        }
    }

    fn befehl(&self, v: Vorgabe) -> Option<Steuerbefehl> {
        match v {
            Vorgabe::Leistung(w) if self.kann_erg() => Some(Steuerbefehl::Zielleistung(self.leistungsbereich?.begrenze(w))),
            Vorgabe::Steigung(p) if self.kann_steigung() && p.is_finite() => Some(Steuerbefehl::Steigung((p.clamp(-20.0, 20.0) * 100.0).round() as i16)),
            Vorgabe::Widerstand(p) if self.kann_widerstand() => {
                let b = self.widerstandsbereich?;
                let roh = b.min as f64 + (b.max - b.min) as f64 * p.clamp(0.0, 100.0) / 100.0;
                Some(Steuerbefehl::Widerstand(b.begrenze(roh) as u8))
            }
            _ => None,
        }
    }

    /// Tacx und Wahoo: Der letzte Befehl kam nicht an oder wurde abgelehnt.
    pub fn abgelehnt(&mut self) -> Option<Steuerfehler> {
        if self.bestaetigt() {
            return None; // FTMS: Die ausbleibende Antwort löst Wiederholung und Fehler aus.
        }
        match self.lage {
            Lage::Aktiv => {
                self.gib_frei();
                Some(Steuerfehler::NichtSteuerbar)
            }
            Lage::GibtFrei if !self.freigabe.is_empty() => None, // Die Entlastung folgt erst noch.
            _ => {
                self.freigegeben();
                Some(Steuerfehler::FreigabeUnbestaetigt)
            }
        }
    }
    pub fn antwort(&mut self, b: &[u8]) -> Option<Steuerfehler> {
        let zuletzt = |t: &Self, i: usize| t.zuletzt.and_then(|z| t.protokoll.bytes(z).get(i).copied());
        match self.protokoll {
            Protokoll::Ftms => {}
            Protokoll::Tacx => return weitere::tacx_abgelehnt(b).filter(|s| zuletzt(self, 4) == Some(*s)).and_then(|_| self.abgelehnt()),
            Protokoll::Wahoo => return weitere::wahoo_antwort(b).filter(|(op, gut)| !gut && zuletzt(self, 0) == Some(*op)).and_then(|_| self.abgelehnt()),
        }
        let (op, ergebnis) = steuerantwort(b)?;
        let offen = self.offen.filter(|o| o.befehl.op() == op)?;
        self.offen = None;
        match (offen.befehl, ergebnis) {
            (Steuerbefehl::SteuerungAnfordern, Ergebnis::Erfolg) => self.hat_steuerung = true,
            // Inzwischen fährt der Nutzer weiter: Der Reset hat die Steuerung beendet, sie muss neu angefordert werden.
            (Steuerbefehl::Zuruecksetzen, Ergebnis::Erfolg) if self.aktiv() => {
                self.hat_steuerung = false;
                self.gestartet = false;
                self.gesetzt = None;
            }
            (Steuerbefehl::Zuruecksetzen, Ergebnis::Erfolg) => self.freigegeben(),
            (_, Ergebnis::Erfolg) => {}
            // Start ist nur eine Höflichkeit: Lehnt der Trainer ihn ab, zählt allein die Zielvorgabe.
            (Steuerbefehl::StartenOderFortsetzen, _) => {}
            (_, Ergebnis::KeineSteuerung) if offen.befehl != Steuerbefehl::SteuerungAnfordern => return self.entzug(),
            _ => return self.gescheitert(offen.befehl),
        }
        None
    }
    pub fn status(&mut self, b: &[u8]) -> Option<Steuerfehler> {
        (steuerung_verloren(b) && self.hat_steuerung).then(|| self.entzug()).flatten()
    }
    /// Einmal erneut anfordern; beim zweiten Mal steuert offenbar eine andere App.
    fn entzug(&mut self) -> Option<Steuerfehler> {
        self.hat_steuerung = false;
        self.gesetzt = None;
        self.offen = None;
        if self.lage == Lage::GibtFrei {
            self.freigegeben();
            return None;
        }
        self.entzogen += 1;
        (self.entzogen > 1).then(|| {
            self.freigegeben();
            Steuerfehler::NichtSteuerbar
        })
    }
    fn freigegeben(&mut self) {
        self.lage = Lage::Frei;
        self.hat_steuerung = false;
        self.gesetzt = None;
        self.gewuenscht = None;
        self.freigabe.clear();
    }
    fn gescheitert(&mut self, b: Steuerbefehl) -> Option<Steuerfehler> {
        if self.lage == Lage::GibtFrei {
            if b == Steuerbefehl::Zuruecksetzen {
                self.freigegeben();
                return Some(Steuerfehler::FreigabeUnbestaetigt);
            }
            return None; // Entlastung abgelehnt: Reset folgt noch
        }
        if self.hat_steuerung {
            self.gib_frei();
        } else {
            self.freigegeben();
        }
        Some(Steuerfehler::NichtSteuerbar)
    }

    /// Liefert höchstens einen Befehl zum Senden.
    pub fn takt(&mut self, jetzt: f64) -> (Option<Vec<u8>>, Option<Steuerfehler>) {
        let mut fehler = None;
        if let Some(o) = self.offen {
            if jetzt - o.gesendet < ANTWORTFRIST_MS {
                return (None, None);
            }
            self.offen = None;
            if o.versuch == 0 {
                return (Some(self.sende(o.befehl, jetzt, 1)), None);
            }
            if o.befehl != Steuerbefehl::StartenOderFortsetzen {
                fehler = self.gescheitert(o.befehl);
            }
        }
        let naechster = match self.lage {
            Lage::Frei => None,
            Lage::GibtFrei if !self.hat_steuerung => {
                self.freigegeben();
                None
            }
            Lage::GibtFrei if self.freigabe.is_empty() && !self.bestaetigt() => {
                if jetzt - self.zuletzt_gesendet >= NACHLAUF_MS {
                    self.freigegeben();
                }
                None
            }
            Lage::GibtFrei => self.freigabe.pop_front(),
            Lage::Aktiv if !self.hat_steuerung && self.protokoll != Protokoll::Tacx => Some(Steuerbefehl::SteuerungAnfordern),
            Lage::Aktiv if !self.gestartet && self.bestaetigt() => {
                self.gestartet = true;
                Some(Steuerbefehl::StartenOderFortsetzen)
            }
            Lage::Aktiv if jetzt - self.zuletzt_gesendet < MINDESTABSTAND_MS => None,
            Lage::Aktiv => self.gewuenscht.and_then(|v| self.befehl(v)).filter(|b| self.gesetzt != Some(*b)).and_then(|b| self.naechstes_ziel(b, jetzt)),
        };
        (naechster.map(|b| self.sende(b, jetzt, 0)), fehler)
    }
    fn naechstes_ziel(&mut self, b: Steuerbefehl, jetzt: f64) -> Option<Steuerbefehl> {
        if !self.bestaetigt() {
            let vorher = [Steuerbefehl::Fahrer((self.gewicht_kg * 100.0).round().clamp(0.0, 60_000.0) as u16), Steuerbefehl::Luft];
            match (b, self.gesetzt) {
                (Steuerbefehl::Steigung(_), _) if self.vorbereitet < vorher.len() => {
                    self.vorbereitet += 1;
                    return Some(vorher[self.vorbereitet - 1]);
                }
                (Steuerbefehl::Steigung(_), _) => {}
                (Steuerbefehl::Zielleistung(_), Some(Steuerbefehl::Zielleistung(_))) if self.protokoll == Protokoll::Wahoo && jetzt - self.zuletzt_gesendet < ABSTAND_WAHOO_ERG_MS => return None,
                _ => self.vorbereitet = 0,
            }
        }
        self.gesetzt = Some(b);
        Some(b)
    }
    fn sende(&mut self, befehl: Steuerbefehl, jetzt: f64, versuch: u8) -> Vec<u8> {
        self.zuletzt = Some(befehl);
        self.zuletzt_gesendet = jetzt;
        if self.bestaetigt() {
            self.offen = Some(Offen { befehl, gesendet: jetzt, versuch });
        } else {
            self.hat_steuerung = true;
        }
        self.protokoll.bytes(befehl)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trainer() -> Trainer {
        Trainer {
            faehig: Faehigkeiten { widerstand: true, leistung: true, simulation: true },
            leistungsbereich: Some(Bereich { min: 50, max: 600, schritt: 1 }),
            widerstandsbereich: Some(Bereich { min: 0, max: 100, schritt: 1 }),
            ..Default::default()
        }
    }
    /// Lässt den Trainer alles bestätigen und sammelt die Befehle.
    fn laufe(t: &mut Trainer, ab: f64, dauer: f64) -> Vec<Vec<u8>> {
        let mut v = vec![];
        let mut ms = ab;
        while ms < ab + dauer {
            if let (Some(b), _) = t.takt(ms) {
                if t.bestaetigt() {
                    t.antwort(&[0x80, b[0], 1]);
                }
                v.push(b);
            }
            ms += 100.0;
        }
        v
    }

    #[test]
    fn ohne_uebernahme_kein_befehl() {
        let mut t = trainer();
        t.setze(Some(Vorgabe::Leistung(200.0)));
        assert!(laufe(&mut t, 0.0, 10_000.0).is_empty());
        t.gib_frei();
        assert!(laufe(&mut t, 10_000.0, 10_000.0).is_empty(), "auch Freigabe sendet nichts, wenn nie gesteuert wurde");
    }
    #[test]
    fn ablauf_mit_grenzen_und_freigabe() {
        let mut t = trainer();
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(5000.0)));
        assert_eq!(laufe(&mut t, 0.0, 2000.0), [vec![0], vec![7], vec![5, 0x58, 2]], "600 W ist die Obergrenze");
        t.gib_frei();
        assert_eq!(laufe(&mut t, 2000.0, 2000.0), [vec![5, 50, 0], vec![1]]);
        assert!(!t.aktiv());
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(1.0)));
        assert_eq!(laufe(&mut t, 5000.0, 2000.0).last().unwrap(), &vec![5, 50, 0]);
    }
    #[test]
    fn ohne_gemeldeten_bereich_kein_erg() {
        let mut t = trainer();
        t.leistungsbereich = None;
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(150.0)));
        assert!(laufe(&mut t, 0.0, 3000.0).iter().all(|b| b[0] != 5));
    }
    #[test]
    fn stummer_trainer() {
        let mut t = trainer();
        t.uebernimm();
        let mut gesendet = 0;
        let mut fehler = vec![];
        for i in 0..200 {
            let (b, f) = t.takt(i as f64 * 100.0);
            gesendet += b.is_some() as u32;
            fehler.extend(f);
        }
        assert_eq!((gesendet, fehler), (2, vec![Steuerfehler::NichtSteuerbar]));
    }
    #[test]
    fn abgelehnte_leistung_nimmt_widerstand_zurueck() {
        let mut t = trainer();
        t.uebernimm();
        laufe(&mut t, 0.0, 1000.0);
        t.setze(Some(Vorgabe::Leistung(200.0)));
        assert_eq!(t.takt(2000.0).0.unwrap()[0], 5);
        assert_eq!(t.antwort(&[0x80, 5, 4]), Some(Steuerfehler::NichtSteuerbar));
        assert_eq!(laufe(&mut t, 2100.0, 2000.0), [vec![5, 50, 0], vec![1]]);
    }
    #[test]
    fn entzug_fordert_einmal_neu_an() {
        let mut t = trainer();
        t.uebernimm();
        t.setze(Some(Vorgabe::Steigung(2.0)));
        laufe(&mut t, 0.0, 2000.0);
        assert_eq!(t.status(&[0xFF]), None);
        assert_eq!(laufe(&mut t, 2000.0, 2000.0).iter().map(|b| b[0]).collect::<Vec<_>>(), [0, 0x11]);
        assert_eq!(t.status(&[0xFF]), Some(Steuerfehler::NichtSteuerbar));
        assert!(laufe(&mut t, 5000.0, 2000.0).is_empty());
    }
    #[test]
    fn freigabe_waehrend_anforderung_offen() {
        let mut t = trainer();
        t.uebernimm();
        assert_eq!(t.takt(0.0).0, Some(vec![0]));
        t.gib_frei();
        assert_eq!(t.takt(100.0).0, None, "erst Antwort abwarten");
        t.antwort(&[0x80, 0, 1]);
        assert_eq!(laufe(&mut t, 200.0, 1000.0), [vec![1]]);
    }

    #[test]
    fn weiter_waehrend_des_zuruecksetzens() {
        let mut t = trainer();
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(200.0)));
        laufe(&mut t, 0.0, 2000.0);
        t.gib_frei();
        assert_eq!(t.takt(2000.0).0.unwrap()[0], 5);
        t.antwort(&[0x80, 5, 1]);
        assert_eq!(t.takt(2100.0).0, Some(vec![1]));
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(200.0)));
        t.antwort(&[0x80, 1, 1]);
        assert_eq!(laufe(&mut t, 2200.0, 2000.0), [vec![0], vec![7], vec![5, 200, 0]]);
    }
    #[test]
    fn tacx_und_wahoo_mit_festen_grenzen() {
        for p in [Protokoll::Tacx, Protokoll::Wahoo] {
            let b = |x| p.bytes(x);
            let mut t = Trainer::neu(p, 75.0);
            t.setze(Some(Vorgabe::Leistung(9999.0)));
            assert!(laufe(&mut t, 0.0, 3000.0).is_empty(), "ohne Übernahme kein Befehl");
            t.uebernimm();
            let mut soll = vec![b(Steuerbefehl::Zielleistung(400))];
            if p == Protokoll::Wahoo {
                soll.insert(0, b(Steuerbefehl::SteuerungAnfordern));
            }
            assert_eq!(laufe(&mut t, 3000.0, 1000.0), soll, "höchstens 400 W");
            t.setze(Some(Vorgabe::Steigung(3.0)));
            assert_eq!(laufe(&mut t, 4000.0, 2000.0), [b(Steuerbefehl::Fahrer(7500)), b(Steuerbefehl::Luft), b(Steuerbefehl::Steigung(300))]);
            t.setze(Some(Vorgabe::Steigung(4.0)));
            assert_eq!(laufe(&mut t, 6000.0, 1000.0), [b(Steuerbefehl::Steigung(400))]);
            t.setze(Some(Vorgabe::Widerstand(100.0)));
            assert_eq!(laufe(&mut t, 7000.0, 1000.0), [b(Steuerbefehl::Widerstand(50))]);
            t.gib_frei();
            assert_eq!(t.takt(8000.0).0, Some(b(Steuerbefehl::Widerstand(0))));
            assert!(t.takt(8100.0).0.is_none() && !t.ist_frei(), "Befehl noch unterwegs");
            assert!(t.takt(8600.0).0.is_none() && t.ist_frei());
            assert_eq!(t.abgelehnt(), Some(Steuerfehler::FreigabeUnbestaetigt));
        }
        assert_eq!(Protokoll::von(&[uuid::DIENST_TACX, uuid::WAHOO_STEUERUNG, uuid::DIENST_FTMS]), Some(Protokoll::Ftms), "FTMS geht vor");
        assert_eq!(Protokoll::von(&[uuid::DIENST_LEISTUNG]), None);
    }
    #[test]
    fn ohne_bestaetigung_fuehrt_ein_fehler_zur_entlastung() {
        let mut t = Trainer::neu(Protokoll::Wahoo, 75.0);
        t.uebernimm();
        t.setze(Some(Vorgabe::Leistung(200.0)));
        laufe(&mut t, 0.0, 1000.0);
        t.setze(Some(Vorgabe::Leistung(210.0)));
        assert!(laufe(&mut t, 1000.0, 1000.0).is_empty(), "neue Zielleistung erst nach zwei Sekunden");
        assert_eq!(laufe(&mut t, 2000.0, 1000.0).len(), 1);
        assert_eq!(t.antwort(&[1, 0x42, 1, 0]), None);
        assert_eq!(t.antwort(&[2, 0x42]), Some(Steuerfehler::NichtSteuerbar));
        assert_eq!(t.abgelehnt(), None, "die Entlastung folgt noch");
        assert_eq!(laufe(&mut t, 3000.0, 2000.0), [vec![0x40, 0xFF, 0x3F]]);
        assert!(t.ist_frei());
    }

    #[test]
    fn freigabe_wiederholt_keine_alte_last() {
        let mut t = trainer_stumm_nach_ziel();
        t.gib_frei();
        let (mut jetzt, mut gesendet) = (100_000.0, vec![]);
        for _ in 0..200 {
            jetzt += 100.0;
            if let (Some(b), _) = t.takt(jetzt) {
                gesendet.push(b);
            }
        }
        assert!(!gesendet.contains(&Steuerbefehl::Zielleistung(300).bytes()), "{gesendet:?}");
        assert_eq!(gesendet.first(), Some(&Steuerbefehl::Zielleistung(50).bytes()));
        assert!(gesendet.contains(&Steuerbefehl::Zuruecksetzen.bytes()));
        assert!(t.ist_frei());
    }
    /// Steuerung bestätigt, 300 W gesendet, Antwort steht noch aus.
    fn trainer_stumm_nach_ziel() -> Trainer {
        Trainer {
            faehig: Faehigkeiten { leistung: true, ..Default::default() },
            leistungsbereich: Some(Bereich { min: 50, max: 600, schritt: 1 }),
            lage: Lage::Aktiv,
            hat_steuerung: true,
            gestartet: true,
            gesetzt: Some(Steuerbefehl::Zielleistung(300)),
            offen: Some(Offen { befehl: Steuerbefehl::Zielleistung(300), gesendet: 100_000.0, versuch: 0 }),
            ..Default::default()
        }
    }
}
