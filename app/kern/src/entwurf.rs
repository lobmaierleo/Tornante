//! Entwurf im Workout-Editor: Abschnitte in Gruppen mit Wiederholungen. Gespeichert wird immer die flache
//! Liste; die Gruppen erkennt der Kern beim Öffnen wieder.

use crate::sprache::{t, tf};
use crate::workout::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gruppe {
    pub mal: u32,
    pub bloecke: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entwurf {
    /// Eigenes Workout, das überschrieben wird; sonst entsteht ein neues.
    pub id: Option<String>,
    pub name: String,
    pub beschreibung: String,
    /// In Watt geplant; sonst wächst das Workout mit der FTP. Die Abschnitte tragen immer Anteile der eingestellten FTP.
    #[serde(default)]
    pub watt: bool,
    pub gruppen: Vec<Gruppe>,
}

/// Fasst direkt aufeinanderfolgende gleiche Folgen (bis acht Abschnitte lang) zusammen.
pub fn gruppiere(b: &[Block]) -> Vec<Gruppe> {
    let mut v = vec![];
    let mut i = 0;
    while i < b.len() {
        let rest = &b[i..];
        // Die Folge, die am meisten abdeckt; bei Gleichstand die kürzeste
        let (laenge, mal) = (1..=8.min(rest.len() / 2))
            .map(|l| (l, rest.chunks_exact(l).take_while(|c| *c == &rest[..l]).count()))
            .filter(|(_, n)| *n >= 2)
            .fold((1, 1), |a, x| if x.0 * x.1 > a.0 * a.1 { x } else { a });
        v.push(Gruppe { mal: mal as u32, bloecke: rest[..laenge].to_vec() });
        i += laenge * mal;
    }
    v
}

impl Entwurf {
    pub fn neu(ftp: f64) -> Self {
        let b = |min: u32, art, a: f64, e: f64| Block { dauer: min * 60, art, leistung: Some([a, e]), steigung: None, trittfrequenz: None, texte: vec![] };
        Entwurf {
            id: None,
            name: t("Neues Workout").into(),
            beschreibung: String::new(),
            watt: true,
            gruppen: vec![
                Gruppe { mal: 1, bloecke: vec![b(10, Blockart::Einfahren, 0.45, 0.7)] },
                Gruppe { mal: 3, bloecke: vec![b(5, Blockart::Intervall, 0.95, 0.95), b(3, Blockart::Pause, 0.55, 0.55)] },
                Gruppe { mal: 1, bloecke: vec![b(5, Blockart::Ausfahren, 0.58, 0.4)] },
            ],
        }
        .gerundet(ftp, 5.0)
    }
    /// Glatte Watt statt krummer Reste aus Prozenten.
    fn gerundet(mut self, ftp: f64, schritt: f64) -> Self {
        for l in self.gruppen.iter_mut().flat_map(|g| &mut g.bloecke).filter_map(|b| b.leistung.as_mut()).flatten() {
            *l = (*l * ftp / schritt).round() * schritt / ftp;
        }
        self
    }
    /// `eigen`: wird überschrieben, sonst öffnet sich eine Kopie. Kopien sind in Watt; ein eigenes Workout behält seine Art.
    pub fn aus(w: &Workout, eigen: bool, ftp: f64) -> Self {
        let watt = !eigen || w.fest_ftp.is_some();
        let w = w.clone().fuer(ftp);
        let e = Entwurf {
            id: eigen.then(|| w.id.clone()),
            name: if eigen { w.name.clone() } else { tf("{} (Kopie)", &[&w.name]) },
            beschreibung: w.beschreibung.clone(),
            watt,
            gruppen: gruppiere(&w.bloecke),
        };
        if watt { e.gerundet(ftp, 1.0) } else { e }
    }
    pub fn workout(&self, id: String, ftp: f64) -> Result<Workout, String> {
        let kurz = |t: &str, n: usize| t.trim().chars().take(n).collect::<String>();
        let name = kurz(&self.name, 120);
        if name.is_empty() {
            return Err(t("Gib dem Workout einen Namen.").into());
        }
        if self.gruppen.iter().any(|g| !(1..=500).contains(&g.mal)) {
            return Err(t("Wiederholungen müssen zwischen 1 und 500 liegen.").into());
        }
        if self.gruppen.iter().map(|g| g.mal as usize * g.bloecke.len()).sum::<usize>() > HOECHSTZAHL {
            return Err(tf("Das Workout hat zu viele Abschnitte (höchstens {}).", &[&HOECHSTZAHL]));
        }
        let mut bloecke: Vec<Block> = self.gruppen.iter().flat_map(|g| (0..g.mal).flat_map(|_| g.bloecke.iter().cloned())).collect();
        for b in &mut bloecke {
            b.art = match (b.art, b.leistung.is_some() || b.steigung.is_some()) {
                (_, false) => Blockart::Frei,
                (Blockart::Frei, true) => Blockart::Fahren,
                (a, true) => a,
            };
            b.trittfrequenz = b.trittfrequenz.filter(|t| *t > 0);
            if b.trittfrequenz.is_some_and(|t| !(20..=200).contains(&t)) {
                return Err(t("Die Trittfrequenz muss zwischen 20 und 200 liegen.").into());
            }
        }
        let w = Workout { id, name, beschreibung: kurz(&self.beschreibung, 1000), importiert: false, eigen: true, fest_ftp: self.watt.then_some(ftp), bloecke };
        w.pruefe()?;
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gruppen_ergeben_wieder_dasselbe() {
        for w in beispiele() {
            let e = Entwurf::aus(&w, false, 200.0);
            assert_eq!(e.workout("x".into(), 200.0).unwrap().bloecke, w.bloecke, "{}", w.name);
        }
        let w = beispiele().into_iter().find(|w| w.id == "dreissig-fuenfzehn").unwrap();
        let g: Vec<_> = gruppiere(&w.bloecke).iter().map(|g| (g.mal, g.bloecke.len())).collect();
        assert_eq!(g, [(1, 1), (9, 2), (1, 1), (1, 1), (9, 2), (1, 1), (1, 1)]);
    }
    #[test]
    fn grenzen() {
        let gut = Entwurf::neu(200.0);
        let w = gut.workout("x".into(), 200.0).unwrap();
        assert_eq!((w.bloecke.len(), w.dauer(), w.eigen), (8, 39 * 60, true));
        let mit = |f: fn(&mut Entwurf)| { let mut e = gut.clone(); f(&mut e); e.workout("x".into(), 200.0) };
        assert!(mit(|e| e.name = "  ".into()).is_err());
        assert!(mit(|e| e.gruppen[1].mal = 0).is_err());
        assert!(mit(|e| e.gruppen[1].mal = u32::MAX).is_err());
        assert!(mit(|e| for g in &mut e.gruppen { g.mal = 500; g.bloecke = vec![g.bloecke[0].clone(); 9] }).is_err(), "zu viele Abschnitte");
        assert!(mit(|e| e.gruppen.clear()).is_err());
        assert!(mit(|e| e.gruppen[0].bloecke[0].dauer = 0).is_err());
        assert!(mit(|e| e.gruppen[0].bloecke[0].steigung = Some([1.0, 1.0])).is_err(), "beides zugleich");
        let frei = mit(|e| e.gruppen[0].bloecke[0].leistung = None).unwrap();
        assert_eq!(frei.bloecke[0].art, Blockart::Frei);
    }
}
