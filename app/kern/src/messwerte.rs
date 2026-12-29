//! Letzte Messwerte je Gerät, Trittfrequenz und Tempo aus Zählern, Quellenwahl je Messwert.

use crate::{protokoll::{self, uuid, Zaehler}, trainer::Protokoll, weitere};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Groesse {
    Leistung,
    Trittfrequenz,
    Puls,
    Tempo,
    Kerntemperatur,
    Hauttemperatur,
}
/// Längstes Mittel für die angezeigte Leistung.
pub const MITTEL_MAX_S: u16 = 30;
pub const GROESSEN: [Groesse; 6] = [Groesse::Leistung, Groesse::Trittfrequenz, Groesse::Puls, Groesse::Tempo, Groesse::Kerntemperatur, Groesse::Hauttemperatur];

impl Groesse {
    /// Danach gilt ein Wert als ausgefallen. Pulsgurte senden etwas seltener.
    fn frist_ms(self) -> f64 {
        match self {
            Groesse::Puls => 5000.0,
            // Körpertemperatur ändert sich langsam und kommt selten.
            Groesse::Kerntemperatur | Groesse::Hauttemperatur => 60_000.0,
            _ => 3000.0,
        }
    }
    /// Vorrang bei automatischer Wahl. Der Trainer steht immer hinten: Er glättet die Leistung und
    /// meldet beim Van Rysel keine Trittfrequenz.
    fn rang(self, d: &[u16]) -> Option<u8> {
        let hat = |u| d.contains(&u);
        let (trainer, pm, csc, hr) = (Protokoll::von(d).is_some(), hat(uuid::DIENST_LEISTUNG), hat(uuid::DIENST_CSC), hat(uuid::DIENST_PULS));
        let einzeln = match self {
            Groesse::Leistung => pm.then_some(0),
            Groesse::Trittfrequenz => pm.then_some(0).or(csc.then_some(1)),
            Groesse::Puls => hr.then_some(0),
            Groesse::Tempo => csc.then_some(0).or(pm.then_some(1)),
            Groesse::Kerntemperatur | Groesse::Hauttemperatur => return hat(uuid::DIENST_CORE).then_some(0),
        };
        if trainer { Some(9) } else { einzeln }
    }
}

/// Umdrehungen je Sekunde aus einem überlaufenden Zähler.
#[derive(Debug, Default)]
struct Drehzahl {
    letzter: Option<(Zaehler, f64)>,
    wert: Option<f64>,
}
impl Drehzahl {
    const STILLSTAND_MS: f64 = 2500.0;
    fn neu(&mut self, z: Zaehler, breite16: bool, takt: f64, max: f64, jetzt: f64) -> Option<f64> {
        let Some((alt, seit)) = self.letzter else {
            self.letzter = Some((z, jetzt));
            return None;
        };
        if z == alt {
            if jetzt - seit > Self::STILLSTAND_MS {
                self.wert = Some(0.0);
            }
            return self.wert;
        }
        self.letzter = Some((z, jetzt));
        let du = if breite16 { (z.umdrehungen as u16).wrapping_sub(alt.umdrehungen as u16) as u32 } else { z.umdrehungen.wrapping_sub(alt.umdrehungen) };
        let dt = z.zeit.wrapping_sub(alt.zeit) as f64 / takt;
        // Die Zeit läuft nach 32 bzw. 64 s über; nach einer langen Pause ist die Differenz wertlos.
        if jetzt - seit > 20_000.0 || dt <= 0.0 {
            return self.wert;
        }
        let u = du as f64 / dt;
        if u <= max {
            self.wert = Some(u);
        }
        self.wert
    }
}

#[derive(Debug, Clone, Copy)]
struct Wert {
    wert: f64,
    zeit: f64,
    merkmal: u16,
}

#[derive(Debug, Default)]
pub struct Geraetewerte {
    werte: [Option<Wert>; GROESSEN.len()],
    leistungen: VecDeque<(f64, f64)>,
    kurbel: Drehzahl,
    rad: Drehzahl,
}

impl Geraetewerte {
    /// Nimmt ein Messpaket an. `umfang_m` ist der Radumfang für Geschwindigkeitssensoren.
    pub fn daten(&mut self, merkmal: u16, b: &[u8], jetzt: f64, umfang_m: f64) {
        match merkmal {
            uuid::INDOOR_BIKE_DATA => {
                if let Some(d) = protokoll::indoor_bike_data(b) {
                    self.setze(Groesse::Leistung, d.leistung.map(f64::from), merkmal, jetzt);
                    self.setze(Groesse::Trittfrequenz, d.trittfrequenz, merkmal, jetzt);
                    self.setze(Groesse::Tempo, d.tempo_kmh, merkmal, jetzt);
                    self.setze(Groesse::Puls, d.puls.map(f64::from), merkmal, jetzt);
                }
            }
            uuid::LEISTUNGSMESSUNG => {
                if let Some(m) = protokoll::leistungsmessung(b) {
                    self.setze(Groesse::Leistung, Some(m.leistung as f64), merkmal, jetzt);
                    self.zaehler(m.rad, 2048.0, m.kurbel, merkmal, jetzt, umfang_m);
                }
            }
            uuid::CSC_MESSUNG => {
                if let Some((rad, kurbel)) = protokoll::csc_messung(b) {
                    self.zaehler(rad, 1024.0, kurbel, merkmal, jetzt, umfang_m);
                }
            }
            uuid::TACX_LESEN => {
                if let Some(d) = weitere::tacx_daten(b) {
                    self.setze(Groesse::Leistung, d.leistung.map(f64::from), merkmal, jetzt);
                    self.setze(Groesse::Trittfrequenz, d.trittfrequenz, merkmal, jetzt);
                    self.setze(Groesse::Tempo, d.tempo_kmh, merkmal, jetzt);
                }
            }
            uuid::CORE_TEMPERATUR => {
                if let Some((kern, haut)) = weitere::core_temperatur(b) {
                    self.setze(Groesse::Kerntemperatur, kern, merkmal, jetzt);
                    self.setze(Groesse::Hauttemperatur, haut, merkmal, jetzt);
                }
            }
            uuid::PULSMESSUNG => {
                if let Some(p) = protokoll::pulsmessung(b) {
                    self.setze(Groesse::Puls, p.map(f64::from), merkmal, jetzt);
                }
            }
            _ => {}
        }
    }
    fn zaehler(&mut self, rad: Option<Zaehler>, radtakt: f64, kurbel: Option<Zaehler>, merkmal: u16, jetzt: f64, umfang_m: f64) {
        if let Some(k) = kurbel {
            let u = self.kurbel.neu(k, true, 1024.0, 250.0 / 60.0, jetzt);
            self.setze(Groesse::Trittfrequenz, u.map(|u| u * 60.0), merkmal, jetzt);
        }
        if let Some(r) = rad {
            let u = self.rad.neu(r, false, radtakt, 25.0, jetzt);
            self.setze(Groesse::Tempo, u.map(|u| u * umfang_m * 3.6), merkmal, jetzt);
        }
    }
    fn setze(&mut self, g: Groesse, wert: Option<f64>, merkmal: u16, jetzt: f64) {
        let Some(wert) = wert else { return };
        let platz = &mut self.werte[g as usize];
        // Ein Trainer kann denselben Wert über sein Steuerprotokoll und als Leistungsmesser senden; das Steuerprotokoll gewinnt, solange es liefert.
        if let Some(a) = platz {
            if a.merkmal != merkmal && matches!(a.merkmal, uuid::INDOOR_BIKE_DATA | uuid::TACX_LESEN) && jetzt - a.zeit < g.frist_ms() {
                return;
            }
        }
        *platz = Some(Wert { wert, zeit: jetzt, merkmal });
        if g == Groesse::Leistung {
            self.leistungen.push_back((jetzt, wert));
            while self.leistungen.front().is_some_and(|(t, _)| jetzt - t > MITTEL_MAX_S as f64 * 1000.0) {
                self.leistungen.pop_front();
            }
        }
    }
    pub fn wert(&self, g: Groesse, jetzt: f64) -> Option<f64> {
        self.werte[g as usize].filter(|w| jetzt - w.zeit < g.frist_ms()).map(|w| w.wert)
    }
    /// Mittlere Leistung der letzten `fenster` Millisekunden, sonst der letzte gültige Wert.
    pub fn leistung(&self, fenster: f64, jetzt: f64) -> Option<f64> {
        let letzte = self.wert(Groesse::Leistung, jetzt)?;
        let (s, n) = self.leistungen.iter().filter(|(t, _)| jetzt - t <= fenster).fold((0.0, 0.0), |(s, n), (_, w)| (s + w, n + 1.0));
        Some(if n > 0.0 { s / n } else { letzte })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quellenwahl {
    pub leistung: Option<String>,
    pub trittfrequenz: Option<String>,
    pub puls: Option<String>,
    pub tempo: Option<String>,
    pub kerntemperatur: Option<String>,
    pub hauttemperatur: Option<String>,
}
impl Quellenwahl {
    pub fn feld(&mut self, g: Groesse) -> &mut Option<String> {
        match g {
            Groesse::Leistung => &mut self.leistung,
            Groesse::Trittfrequenz => &mut self.trittfrequenz,
            Groesse::Puls => &mut self.puls,
            Groesse::Tempo => &mut self.tempo,
            Groesse::Kerntemperatur => &mut self.kerntemperatur,
            Groesse::Hauttemperatur => &mut self.hauttemperatur,
        }
    }
    pub fn wahl(&self, g: Groesse) -> Option<&str> {
        match g {
            Groesse::Leistung => &self.leistung,
            Groesse::Trittfrequenz => &self.trittfrequenz,
            Groesse::Puls => &self.puls,
            Groesse::Tempo => &self.tempo,
            Groesse::Kerntemperatur => &self.kerntemperatur,
            Groesse::Hauttemperatur => &self.hauttemperatur,
        }
        .as_deref()
    }
}

pub struct Kandidat<'a> {
    pub id: &'a str,
    pub dienste: &'a [u16],
    pub werte: &'a Geraetewerte,
}

/// Geräte, die diesen Messwert liefern können, das bevorzugte zuerst.
pub fn kandidaten<'a, 'b>(g: Groesse, alle: &'b [Kandidat<'a>]) -> Vec<&'b Kandidat<'a>> {
    let mut v: Vec<_> = alle.iter().filter_map(|k| g.rang(k.dienste).map(|r| (r, k))).collect();
    v.sort_by_key(|(r, _)| *r);
    v.into_iter().map(|(_, k)| k).collect()
}

/// Feste Wahl gilt ohne Ersatz (der Wert fehlt dann sichtbar); automatisch springt das nächste Gerät ein.
pub fn quelle<'a, 'b>(g: Groesse, wahl: Option<&str>, alle: &'b [Kandidat<'a>], jetzt: f64) -> Option<&'b Kandidat<'a>> {
    let v = kandidaten(g, alle);
    v.into_iter().filter(|k| wahl.is_none_or(|w| w == k.id)).find(|k| k.werte.wert(g, jetzt).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kurbel(u: u16, t: u16) -> Vec<u8> {
        let mut v = vec![0x20, 0, 200, 0];
        v.extend(u.to_le_bytes());
        v.extend(t.to_le_bytes());
        v
    }
    #[test]
    fn trittfrequenz_mit_ueberlauf_und_stillstand() {
        let mut g = Geraetewerte::default();
        // 1024 Einheiten je Umdrehung = 60/min, beide Zähler laufen über
        for i in 0..5u16 {
            g.daten(uuid::LEISTUNGSMESSUNG, &kurbel(65534u16.wrapping_add(i), 63000u16.wrapping_add(i * 1024)), i as f64 * 1000.0, 2.1);
        }
        assert_eq!(g.wert(Groesse::Trittfrequenz, 4000.0), Some(60.0));
        let steht = kurbel(65534u16.wrapping_add(4), 63000u16.wrapping_add(4 * 1024));
        g.daten(uuid::LEISTUNGSMESSUNG, &steht, 5000.0, 2.1);
        assert_eq!(g.wert(Groesse::Trittfrequenz, 5000.0), Some(60.0));
        g.daten(uuid::LEISTUNGSMESSUNG, &steht, 7000.0, 2.1);
        assert_eq!(g.wert(Groesse::Trittfrequenz, 7000.0), Some(0.0));
        assert_eq!(g.wert(Groesse::Trittfrequenz, 11_000.0), None, "Sensor verstummt");
    }
    #[test]
    fn neustart_des_sensors_gibt_keinen_ausreisser() {
        let mut g = Geraetewerte::default();
        g.daten(uuid::LEISTUNGSMESSUNG, &kurbel(500, 1000), 0.0, 2.1);
        g.daten(uuid::LEISTUNGSMESSUNG, &kurbel(501, 1683), 700.0, 2.1);
        let vorher = g.wert(Groesse::Trittfrequenz, 700.0).unwrap();
        g.daten(uuid::LEISTUNGSMESSUNG, &kurbel(0, 0), 1400.0, 2.1);
        assert_eq!(g.wert(Groesse::Trittfrequenz, 1400.0), Some(vorher));
    }
    #[test]
    fn tempo_aus_radsensor() {
        let mut g = Geraetewerte::default();
        g.daten(uuid::CSC_MESSUNG, &[1, 0, 0, 0, 0, 0, 0], 0.0, 2.0);
        g.daten(uuid::CSC_MESSUNG, &[1, 5, 0, 0, 0, 0, 4], 1000.0, 2.0);
        assert_eq!(g.wert(Groesse::Tempo, 1000.0), Some(36.0));
    }
    #[test]
    fn quellenwahl() {
        let (mut t, mut p) = (Geraetewerte::default(), Geraetewerte::default());
        t.daten(uuid::INDOOR_BIKE_DATA, &[0x40, 0, 0, 0, 100, 0], 0.0, 2.1);
        p.daten(uuid::LEISTUNGSMESSUNG, &[0, 0, 200, 0], 0.0, 2.1);
        let alle = [
            Kandidat { id: "t", dienste: &[uuid::DIENST_FTMS, uuid::DIENST_LEISTUNG], werte: &t },
            Kandidat { id: "p", dienste: &[uuid::DIENST_LEISTUNG], werte: &p },
        ];
        let id = |w, ms| quelle(Groesse::Leistung, w, &alle, ms).map(|k| k.id);
        assert_eq!(id(None, 100.0), Some("p"), "Pedal vor Trainer");
        assert_eq!(id(Some("t"), 100.0), Some("t"));
        assert_eq!(id(Some("fehlt"), 100.0), None, "feste Wahl ohne Ersatz");
        assert_eq!(quelle(Groesse::Trittfrequenz, None, &alle, 100.0).map(|k| k.id), None);
        t.daten(uuid::INDOOR_BIKE_DATA, &[0x40, 0, 0, 0, 100, 0], 4000.0, 2.1);
        let alle = [
            Kandidat { id: "t", dienste: &[uuid::DIENST_FTMS], werte: &t },
            Kandidat { id: "p", dienste: &[uuid::DIENST_LEISTUNG], werte: &p },
        ];
        assert_eq!(quelle(Groesse::Leistung, None, &alle, 4000.0).map(|k| k.id), Some("t"), "Pedal ausgefallen");
    }
}
