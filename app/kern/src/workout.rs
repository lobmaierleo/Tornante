//! Workout-Format, Prüfung und Kennzahlen. Leistungen sind Anteile der FTP (1.0 = 100 %); mit `fest_ftp`
//! bezieht sich der Anteil immer auf diese FTP, das Workout behält also seine Watt.

use crate::sprache::{t, tf};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blockart {
    Einfahren,
    Intervall,
    Pause,
    Fahren,
    Ausfahren,
    /// Ohne Zielleistung.
    Frei,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub dauer: u32,
    pub art: Blockart,
    /// Leistung am Anfang und am Ende; `None` = frei.
    pub leistung: Option<[f64; 2]>,
    /// Steigung in Prozent am Anfang und am Ende. Ein Abschnitt hat Leistung oder Steigung oder keins von beiden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steigung: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trittfrequenz: Option<u16>,
    /// (Sekunde im Block, Text)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub texte: Vec<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workout {
    pub id: String,
    pub name: String,
    pub beschreibung: String,
    #[serde(default)]
    pub importiert: bool,
    /// Im Editor angelegt oder geändert.
    #[serde(default)]
    pub eigen: bool,
    /// In Watt geplant: Die Anteile gelten für diese FTP, egal welche gerade eingestellt ist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fest_ftp: Option<f64>,
    pub bloecke: Vec<Block>,
}

/// Anzeigefertige Kennzahlen, in Watt für die aktuelle FTP.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Info {
    pub id: String,
    pub name: String,
    pub beschreibung: String,
    pub importiert: bool,
    pub eigen: bool,
    pub dauer_s: u32,
    pub mittel_w: u32,
    pub hoechst_w: u32,
    pub intervall_w: Option<u32>,
    /// Kleinste und größte Steigung, wenn es Abschnitte mit Steigung gibt.
    pub steigung: Option<[f64; 2]>,
    pub bloecke: Vec<Block>,
}

pub const HOECHSTANTEIL: f64 = 4.0;
pub const HOECHSTLEISTUNG: f64 = 2000.0;
pub const STEIGUNG: std::ops::RangeInclusive<f64> = -10.0..=20.0;
pub const HOECHSTZAHL: usize = 2000;

impl Workout {
    /// Dasselbe Workout mit Anteilen der eingestellten FTP. Damit rechnen Fahrt, Anzeige und Export.
    pub fn fuer(mut self, ftp: f64) -> Self {
        if let Some(fest) = self.fest_ftp.take().filter(|f| *f != ftp) {
            for l in self.bloecke.iter_mut().filter_map(|b| b.leistung.as_mut()).flatten() {
                *l *= fest / ftp;
            }
        }
        self
    }
    pub fn dauer(&self) -> u32 {
        self.bloecke.iter().map(|b| b.dauer).sum()
    }
    /// Zeitgewichtetes Mittel; freie Blöcke zählen nicht mit.
    pub fn mittel(&self) -> f64 {
        let (s, d) = self.bloecke.iter().filter_map(|b| b.leistung.map(|[a, e]| ((a + e) / 2.0 * b.dauer as f64, b.dauer as f64))).fold((0.0, 0.0), |x, y| (x.0 + y.0, x.1 + y.1));
        if d > 0.0 { s / d } else { 0.0 }
    }
    pub fn hoechstes(&self) -> f64 {
        self.bloecke.iter().filter_map(|b| b.leistung).flatten().fold(0.0, f64::max)
    }
    pub fn info(&self, ftp: f64) -> Info {
        let w = |a: f64| (a * ftp).round() as u32;
        let mut intervalle = self.bloecke.iter().filter(|b| b.art == Blockart::Intervall).filter_map(|b| b.leistung);
        let erstes = intervalle.next();
        Info {
            id: self.id.clone(),
            name: self.name.clone(),
            beschreibung: self.beschreibung.clone(),
            importiert: self.importiert,
            eigen: self.eigen,
            dauer_s: self.dauer(),
            mittel_w: w(self.mittel()),
            hoechst_w: w(self.hoechstes()),
            intervall_w: erstes.filter(|e| e[0] == e[1] && intervalle.all(|i| i == *e)).map(|e| w(e[0])),
            steigung: self.bloecke.iter().filter_map(|b| b.steigung).map(|[a, e]| [a.min(e), a.max(e)]).reduce(|x, y| [x[0].min(y[0]), x[1].max(y[1])]),
            bloecke: self.bloecke.clone(),
        }
    }
    pub fn pruefe(&self) -> Result<(), String> {
        if self.bloecke.is_empty() {
            return Err(t("Das Workout enthält keine Abschnitte.").into());
        }
        if self.bloecke.len() > HOECHSTZAHL || self.bloecke.iter().map(|b| b.dauer as u64).sum::<u64>() > 24 * 3600 {
            return Err(t("Das Workout ist zu lang (höchstens 24 Stunden).").into());
        }
        let hoechstens = self.fest_ftp.map_or(HOECHSTANTEIL, |f| HOECHSTLEISTUNG / f);
        for (i, b) in self.bloecke.iter().enumerate() {
            if b.dauer == 0 {
                return Err(tf("Abschnitt {} hat keine Dauer.", &[&(i + 1)]));
            }
            if b.leistung.into_iter().flatten().any(|l| !l.is_finite() || !(0.0..=hoechstens).contains(&l)) {
                return Err(tf("Abschnitt {} hat eine unmögliche Leistung.", &[&(i + 1)]));
            }
            if b.steigung.into_iter().flatten().any(|s| !STEIGUNG.contains(&s)) {
                return Err(tf("Abschnitt {}: Die Steigung muss zwischen −10 und 20 % liegen.", &[&(i + 1)]));
            }
            if b.leistung.is_some() && b.steigung.is_some() {
                return Err(tf("Abschnitt {} hat Leistung und Steigung zugleich.", &[&(i + 1)]));
            }
        }
        Ok(())
    }
}

/// Workouts zum Prüfen; die App selbst bringt keine mit.
#[cfg(test)]
pub fn beispiele() -> Vec<Workout> {
    serde_json::from_str(include_str!("../tests/daten/workouts.json")).unwrap()
}
