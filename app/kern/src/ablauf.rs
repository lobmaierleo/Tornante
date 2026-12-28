//! Fortschritt durch ein Workout. Kennt nur gefahrene Zeit; Pausen macht der Aufrufer, indem er nicht weiterzählt.

use crate::workout::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Schritt {
    /// Noch 3, 2 oder 1 s bis zum Wechsel.
    Vorwarnung,
    Wechsel,
    Ende,
}

#[derive(Debug, Clone)]
pub struct Ablauf {
    pub workout: Workout,
    pub block: usize,
    /// Zeit im aktuellen Block.
    pub im_block_ms: f64,
    /// Prozent
    pub intensitaet: u16,
}

pub const INTENSITAET: std::ops::RangeInclusive<i32> = 50..=150;

impl Ablauf {
    pub fn neu(workout: Workout) -> Self {
        Ablauf { workout, block: 0, im_block_ms: 0.0, intensitaet: 100 }
    }
    pub fn aktuell(&self) -> Option<&Block> {
        self.workout.bloecke.get(self.block)
    }
    pub fn rest_ms(&self) -> f64 {
        self.aktuell().map_or(0.0, |b| b.dauer as f64 * 1000.0 - self.im_block_ms)
    }
    pub fn position_s(&self) -> f64 {
        self.workout.bloecke[..self.block.min(self.workout.bloecke.len())].iter().map(|b| b.dauer as f64).sum::<f64>() + self.im_block_ms / 1000.0
    }
    pub fn weiter(&mut self, mut ms: f64) -> Vec<Schritt> {
        let mut schritte = vec![];
        while ms > 0.0 {
            let rest = self.rest_ms();
            if self.aktuell().is_none() {
                break;
            }
            let letzter = self.block + 1 >= self.workout.bloecke.len();
            if ms < rest {
                let sek = |r: f64| (r / 1000.0).ceil();
                let neu = sek(rest - ms);
                // Bei sehr kurzen Blöcken nur warnen, wenn dafür überhaupt Zeit ist.
                if !letzter && neu < sek(rest) && (1.0..=3.0).contains(&neu) && self.aktuell().is_some_and(|b| b.dauer >= 8) {
                    schritte.push(Schritt::Vorwarnung);
                }
                self.im_block_ms += ms;
                break;
            }
            ms -= rest;
            schritte.push(self.naechster_block());
        }
        schritte
    }
    fn naechster_block(&mut self) -> Schritt {
        self.block += 1;
        self.im_block_ms = 0.0;
        if self.aktuell().is_some() { Schritt::Wechsel } else { Schritt::Ende }
    }
    pub fn ueberspringe(&mut self) -> Schritt {
        self.naechster_block()
    }
    pub fn im_letzten(&self) -> bool {
        self.block + 1 >= self.workout.bloecke.len()
    }
    pub fn aendere_intensitaet(&mut self, um: i32) {
        self.intensitaet = (self.intensitaet as i32).saturating_add(um).clamp(*INTENSITAET.start(), *INTENSITAET.end()) as u16;
    }
    fn zwischen(&self, [a, e]: [f64; 2]) -> f64 {
        let dauer = self.aktuell().map_or(1.0, |b| b.dauer as f64 * 1000.0);
        a + (e - a) * (self.im_block_ms / dauer).clamp(0.0, 1.0)
    }
    /// Steigung in Prozent, wenn der Abschnitt eine vorgibt. In kleinen Stufen, damit eine Rampe den Trainer
    /// nicht mit Befehlen überschüttet.
    pub fn steigung(&self) -> Option<f64> {
        self.aktuell()?.steigung.map(|s| (self.zwischen(s) * 10.0).round() / 10.0)
    }
    /// Zielleistung in Watt; `None` in freien Blöcken und bei Steigung.
    pub fn ziel(&self, ftp: f64) -> Option<f64> {
        Some(self.zwischen(self.aktuell()?.leistung?) * ftp * self.intensitaet as f64 / 100.0)
    }
    /// „Intervall 2 von 3“, „Einfahren“, …
    pub fn titel(&self) -> String {
        let Some(b) = self.aktuell() else { return "Geschafft".into() };
        match b.art {
            Blockart::Intervall => {
                let zaehle = |bs: &[Block]| bs.iter().filter(|b| b.art == Blockart::Intervall).count();
                format!("Intervall {} von {}", zaehle(&self.workout.bloecke[..=self.block]), zaehle(&self.workout.bloecke))
            }
            Blockart::Einfahren => "Einfahren".into(),
            Blockart::Pause => "Pause".into(),
            Blockart::Fahren => match b.steigung.map(|[a, e]| (a + e) / 2.0) {
                Some(s) if s >= 1.0 => "Anstieg".into(),
                Some(s) if s <= -1.0 => "Abfahrt".into(),
                Some(_) => "Flach".into(),
                None => "Gleichmäßig".into(),
            },
            Blockart::Ausfahren => "Ausfahren".into(),
            Blockart::Frei => "Frei fahren".into(),
        }
    }
    /// Hinweistext, der gerade gilt (zehn Sekunden lang).
    pub fn text(&self) -> Option<&str> {
        let s = self.im_block_ms / 1000.0;
        self.aktuell()?.texte.iter().rev().find(|(ab, _)| s >= *ab as f64 && s < *ab as f64 + 10.0).map(|(_, t)| t.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> Ablauf {
        let b = |dauer, art, a, e| Block { dauer, art, leistung: Some([a, e]), steigung: None, trittfrequenz: None, texte: vec![] };
        Ablauf::neu(Workout {
            id: "t".into(),
            name: "t".into(),
            beschreibung: String::new(),
            importiert: false,
            eigen: false, fest_ftp: None,
            bloecke: vec![b(10, Blockart::Einfahren, 0.5, 1.0), b(10, Blockart::Intervall, 1.0, 1.0), b(10, Blockart::Pause, 0.5, 0.5), b(10, Blockart::Intervall, 1.2, 1.2)],
        })
    }
    #[test]
    fn verlauf_und_toene() {
        let mut a = w();
        assert_eq!(a.ziel(200.0), Some(100.0));
        let mut s = vec![];
        for _ in 0..160 {
            s.extend(a.weiter(250.0));
        }
        use Schritt::*;
        assert_eq!(s, [Vorwarnung, Vorwarnung, Vorwarnung, Wechsel, Vorwarnung, Vorwarnung, Vorwarnung, Wechsel, Vorwarnung, Vorwarnung, Vorwarnung, Wechsel, Ende]);
        assert!(a.weiter(1000.0).is_empty());
    }
    #[test]
    fn steigung() {
        let mut a = w();
        a.workout.bloecke[0] = Block { leistung: None, steigung: Some([2.0, 6.0]), art: Blockart::Fahren, ..a.workout.bloecke[0].clone() };
        a.weiter(5000.0);
        assert_eq!((a.steigung(), a.ziel(200.0), a.titel().as_str()), (Some(4.0), None, "Anstieg"));
        a.ueberspringe();
        assert_eq!((a.steigung(), a.ziel(200.0)), (None, Some(200.0)));
    }
    #[test]
    fn rampe_intensitaet_ueberspringen() {
        let mut a = w();
        a.weiter(5000.0);
        assert_eq!(a.ziel(200.0), Some(150.0));
        a.aendere_intensitaet(-10);
        assert_eq!(a.ziel(200.0), Some(135.0));
        a.aendere_intensitaet(i32::MIN);
        assert_eq!(a.intensitaet, 50);
        a.aendere_intensitaet(1000);
        assert_eq!(a.intensitaet, 150);
        assert_eq!(a.ueberspringe(), Schritt::Wechsel);
        assert_eq!((a.titel().as_str(), a.position_s()), ("Intervall 1 von 2", 10.0));
        a.weiter(25_000.0);
        assert_eq!((a.titel().as_str(), a.im_block_ms), ("Intervall 2 von 2", 5000.0), "großer Zeitschritt über mehrere Blöcke");
        assert_eq!(a.ueberspringe(), Schritt::Ende);
        assert_eq!(a.ziel(200.0), None);
    }
}
