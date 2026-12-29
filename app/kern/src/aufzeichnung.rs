//! Aufgezeichnete Einheit: Kopf, sekündliche Punkte, Runden, Auswertung.

use crate::workout::Workout;
use serde::{Deserialize, Serialize};

/// Ein Punkt je gefahrener Sekunde: (Sekunde seit Beginn mit Pausen, Watt, U/min, Puls, 0,1 km/h, Zielwatt).
/// Springt die erste Zahl um mehr als eins, lag dort eine Pause. Das siebte Feld kam mit Version 1.1 dazu und
/// fehlt in älteren Aufzeichnungen und überall, wo es leer wäre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Punkt(pub u32, pub Option<u16>, pub Option<u8>, pub Option<u8>, pub Option<u16>, pub Option<u16>, #[serde(default, skip_serializing_if = "Zusatz::leer")] pub Zusatz);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zusatz {
    /// Eingestellte Steigung in 0,1 %.
    #[serde(rename = "s", skip_serializing_if = "Option::is_none")]
    pub steigung: Option<i16>,
    /// Körperkern- und Hauttemperatur in 0,01 °C.
    #[serde(rename = "k", skip_serializing_if = "Option::is_none")]
    pub kern: Option<u16>,
    #[serde(rename = "h", skip_serializing_if = "Option::is_none")]
    pub haut: Option<u16>,
    /// RR-Intervalle dieser Sekunde in Millisekunden.
    #[serde(rename = "r", skip_serializing_if = "Vec::is_empty")]
    pub rr: Vec<u16>,
}
impl Zusatz {
    fn leer(&self) -> bool {
        *self == Zusatz::default()
    }
}

/// So viele Punkte liegen in einem gespeicherten Stück.
pub const STUECK: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Einheit {
    pub id: String,
    /// Beginn in Unix-Sekunden.
    pub start: i64,
    /// Abstand zu UTC in Minuten.
    pub zone_min: i32,
    pub name: String,
    pub workout: Option<Workout>,
    pub ftp: f64,
    pub gewicht_kg: f64,
    pub fertig: bool,
    /// Index des ersten Punkts jeder Runde.
    pub runden: Vec<u32>,
    #[serde(default)]
    pub werte: Option<Kennzahlen>,
    /// Grober Leistungsverlauf für die Liste.
    #[serde(default)]
    pub umriss: Vec<u16>,
    /// Mit simulierten Geräten gefahren.
    #[serde(default)]
    pub demo: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kennzahlen {
    pub dauer_s: u32,
    /// Mit Pausen.
    pub vergangen_s: u32,
    pub leistung: Option<f64>,
    pub leistung_max: Option<u16>,
    pub puls: Option<f64>,
    pub puls_max: Option<u8>,
    pub trittfrequenz: Option<f64>,
    pub trittfrequenz_max: Option<u8>,
    pub distanz_m: f64,
    pub tempo_max: Option<u16>,
    pub arbeit_kj: f64,
    /// °C
    pub kern: Option<f64>,
    pub kern_max: Option<f64>,
    /// Zahl der aufgezeichneten RR-Intervalle.
    pub rr: u32,
}

fn mittel(w: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = w.fold((0.0, 0u32), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}

pub fn kennzahlen(p: &[Punkt]) -> Kennzahlen {
    Kennzahlen {
        dauer_s: p.len() as u32,
        vergangen_s: match (p.first(), p.last()) {
            (Some(a), Some(b)) => b.0.saturating_sub(a.0) + 1,
            _ => 0,
        },
        leistung: mittel(p.iter().filter_map(|p| p.1).map(f64::from)),
        leistung_max: p.iter().filter_map(|p| p.1).max(),
        puls: mittel(p.iter().filter_map(|p| p.3).map(f64::from)),
        puls_max: p.iter().filter_map(|p| p.3).max(),
        // Rollen ohne Treten soll den Schnitt nicht drücken.
        trittfrequenz: mittel(p.iter().filter_map(|p| p.2).filter(|t| *t > 0).map(f64::from)),
        trittfrequenz_max: p.iter().filter_map(|p| p.2).max(),
        distanz_m: p.iter().filter_map(|p| p.4).map(|t| t as f64 / 36.0).sum(),
        tempo_max: p.iter().filter_map(|p| p.4).max(),
        arbeit_kj: p.iter().filter_map(|p| p.1).map(f64::from).sum::<f64>() / 1000.0,
        kern: mittel(p.iter().filter_map(|p| p.6.kern).map(|t| t as f64 / 100.0)),
        kern_max: p.iter().filter_map(|p| p.6.kern).max().map(|t| t as f64 / 100.0),
        rr: p.iter().map(|p| p.6.rr.len() as u32).sum(),
    }
}

/// Sekunden je Leistungszone; `grenzen` sind die Obergrenzen der Zonen 1 bis 6 in Prozent der FTP.
pub fn zonenzeiten(p: &[Punkt], ftp: f64, grenzen: &[u16; 6]) -> [u32; 7] {
    let mut z = [0; 7];
    for w in p.iter().filter_map(|p| p.1) {
        z[zone(w as f64, ftp, grenzen)] += 1;
    }
    z
}
pub fn zone(watt: f64, ftp: f64, grenzen: &[u16; 6]) -> usize {
    let prozent = (watt / ftp * 100.0).round();
    grenzen.iter().position(|g| prozent <= *g as f64).unwrap_or(6)
}

/// (von, bis) der Punkte je Runde; leere Runden (sofort übersprungen) entfallen.
pub fn runden(e: &Einheit, anzahl: usize) -> Vec<std::ops::Range<usize>> {
    let mut g: Vec<usize> = e.runden.iter().map(|r| *r as usize).filter(|r| *r > 0 && *r < anzahl).collect();
    g.dedup();
    let mut v = vec![];
    let mut ab = 0;
    for bis in g.into_iter().chain([anzahl]) {
        if bis > ab {
            v.push(ab..bis);
            ab = bis;
        }
    }
    v
}

#[derive(Debug, Serialize)]
pub struct Kurve {
    /// (Sekunde der Fahrzeit, Watt, Puls), auf wenige hundert Stützstellen gemittelt.
    pub punkte: Vec<(u32, Option<u16>, Option<u8>)>,
    /// (von, bis, Zielwatt Anfang, Zielwatt Ende) je Runde mit Ziel.
    pub ziele: Vec<(u32, u32, u16, u16)>,
}
pub fn kurve(e: &Einheit, p: &[Punkt], stellen: usize) -> Kurve {
    let breite = p.len().div_ceil(stellen.max(1)).max(1);
    Kurve {
        punkte: p
            .chunks(breite)
            .enumerate()
            .map(|(i, c)| ((i * breite) as u32, mittel(c.iter().filter_map(|p| p.1).map(f64::from)).map(|w| w.round() as u16), mittel(c.iter().filter_map(|p| p.3).map(f64::from)).map(|w| w.round() as u8)))
            .collect(),
        ziele: runden(e, p.len()).into_iter().filter_map(|r| Some((r.start as u32, r.end as u32, p[r.start].5?, p[r.end - 1].5?))).collect(),
    }
}

/// Mittlere Leistung in höchstens `n` Abschnitten: das kleine Profil einer freien Fahrt im Verlauf.
pub fn umriss(p: &[Punkt], n: usize) -> Vec<u16> {
    p.chunks(p.len().div_ceil(n.max(1)).max(1)).map(|c| mittel(c.iter().filter_map(|p| p.1).map(f64::from)).unwrap_or(0.0).round() as u16).collect()
}

/// Die bisherige Leistung einer freien Fahrt: Mittelwerte und wie viele davon ins Bild passen.
/// Das Bild fasst mindestens zehn Minuten, damit es sich am Anfang füllt statt dauernd zu schrumpfen.
pub fn verlauf(p: &[Punkt], n: usize) -> (Vec<u16>, usize) {
    let platz = p.len().max(600);
    let breite = platz.div_ceil(n.max(1));
    (p.chunks(breite).map(|c| mittel(c.iter().filter_map(|p| p.1).map(f64::from)).unwrap_or(0.0).round() as u16).collect(), platz.div_ceil(breite))
}

/// Ein Stück der Fahrt, das ohne Sprung durch den Plan lief: Punkte `von..bis`, beginnend bei Sekunde `plan_s` im Plan.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Weg {
    pub von: u32,
    /// `None`, solange das Stück noch läuft.
    pub bis: Option<u32>,
    pub plan_s: u32,
}

/// Gefahrene Leistung entlang des Plans als (Sekunde im Plan, Watt), höchstens etwa `n` Werte.
/// Nach dem Überspringen entsteht im Plan eine Lücke.
pub fn spur(p: &[Punkt], wege: &[Weg], dauer: u32, n: u32) -> Vec<(u32, u16)> {
    let breite = dauer.div_ceil(n.max(1)).max(1);
    let mut v = vec![];
    for w in wege {
        let von = (w.von as usize).min(p.len());
        let bis = w.bis.map_or(p.len(), |b| (b as usize).clamp(von, p.len()));
        for (k, teil) in p[von..bis].chunks(breite as usize).enumerate() {
            if let Some(l) = mittel(teil.iter().filter_map(|p| p.1).map(f64::from)) {
                v.push(((w.plan_s + k as u32 * breite + teil.len() as u32 / 2).min(dauer), l.round() as u16));
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn einheit(runden: Vec<u32>) -> Einheit {
        Einheit { id: "1".into(), start: 0, zone_min: 0, name: "x".into(), workout: None, ftp: 200.0, gewicht_kg: 70.0, fertig: false, runden, werte: None, umriss: vec![], demo: false }
    }
    #[test]
    fn zahlen() {
        let p = [Punkt(0, Some(100), Some(0), None, Some(360), None, Zusatz::default()), Punkt(1, Some(200), Some(90), Some(120), Some(360), None, Zusatz::default()), Punkt(60, None, None, Some(130), None, None, Zusatz::default())];
        let k = kennzahlen(&p);
        assert_eq!((k.dauer_s, k.vergangen_s, k.leistung, k.trittfrequenz, k.puls), (3, 61, Some(150.0), Some(90.0), Some(125.0)));
        assert_eq!((k.distanz_m, k.arbeit_kj), (20.0, 0.3));
        assert_eq!(kennzahlen(&[]), Kennzahlen::default());
    }
    #[test]
    fn punkte_alt_und_neu() {
        let alt = "[[1,100,90,null,250,null]]";
        let p: Vec<Punkt> = serde_json::from_str(alt).unwrap();
        assert_eq!(serde_json::to_string(&p).unwrap(), alt, "ohne neue Werte bleibt das alte Format");
        let neu = Punkt(2, None, None, None, None, None, Zusatz { steigung: Some(-15), kern: Some(3712), haut: None, rr: vec![812, 790] });
        let t = serde_json::to_string(&neu).unwrap();
        assert_eq!(t, r#"[2,null,null,null,null,null,{"s":-15,"k":3712,"r":[812,790]}]"#);
        assert_eq!(serde_json::from_str::<Punkt>(&t).unwrap(), neu);
    }
    #[test]
    fn runden_ohne_leere() {
        assert_eq!(runden(&einheit(vec![0, 0, 5, 5, 9, 99]), 10), [0..5, 5..9, 9..10]);
        assert!(runden(&einheit(vec![0]), 0).is_empty());
    }
    #[test]
    fn spur_folgt_dem_plan() {
        let p: Vec<_> = (0..50).map(|i| Punkt(i, (i != 45).then_some(if i < 30 { 100 } else { 200 }), None, None, None, None, Zusatz::default())).collect();
        // 60 s Plan, nach 30 s übersprungen: Der zweite Abschnitt beginnt bei Sekunde 60.
        let wege = [Weg { von: 0, bis: Some(30), plan_s: 0 }, Weg { von: 30, bis: None, plan_s: 60 }];
        let s = spur(&p, &wege, 180, 18);
        assert_eq!(s, [(5, 100), (15, 100), (25, 100), (65, 200), (75, 200)]);
        assert_eq!(spur(&p, &wege, 180, 180).len(), 49);
        assert!(spur(&[], &wege, 60, 10).is_empty());
    }
    #[test]
    fn verlauf_fuellt_sich_und_wird_dann_groeber() {
        let p = |n: u32| (0..n).map(|i| Punkt(i, Some(if i < 6 { 100 } else { 200 }), None, None, None, None, Zusatz::default())).collect::<Vec<_>>();
        assert_eq!(verlauf(&[], 200), (vec![], 200));
        assert_eq!(verlauf(&p(8), 200), (vec![100, 100, 200], 200));
        let (watt, stellen) = verlauf(&p(3601), 200);
        assert!(watt.len() == stellen && stellen <= 200, "{stellen}");
    }
    #[test]
    fn zonen() {
        let g = [55, 75, 90, 105, 120, 150];
        assert_eq!([0.0, 110.0, 111.0, 200.0, 301.0].map(|w| zone(w, 200.0, &g)), [0, 0, 1, 3, 6]);
    }
}
