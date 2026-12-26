//! Virtuelle Gänge. Der Trainer bekommt eine andere Steigung, sodass am Pedal die Kraft entsteht, die ein
//! Rad mit dieser Übersetzung hätte.

use crate::weitere::RAD_KG;

/// Übersetzung gegenüber dem echten Gang des Rads, je Gang rund 8 % mehr.
const FAKTOREN: [f64; 21] = [0.46, 0.50, 0.54, 0.58, 0.63, 0.68, 0.74, 0.79, 0.86, 0.93, 1.0, 1.08, 1.17, 1.26, 1.36, 1.47, 1.59, 1.71, 1.85, 2.0, 2.16];
pub const GAENGE: u8 = FAKTOREN.len() as u8;
/// In diesem Gang ändert die App nichts.
pub const NEUTRAL: u8 = 11;
pub fn neutral() -> u8 {
    NEUTRAL
}

pub fn faktor(gang: u8) -> f64 {
    FAKTOREN[gang.clamp(1, GAENGE) as usize - 1]
}
pub fn begrenze(gang: i32) -> u8 {
    gang.clamp(1, GAENGE as i32) as u8
}

/// Steigung in Prozent, die der Trainer braucht. `tempo` ist das Tempo der Trainerrolle in km/h.
///
/// Soll am Rad: k · (m·g·(s + crr) + c·(k·v)²), der Trainer stellt: m·g·(s' + crr) + c·v².
pub fn steigung(soll: f64, gang: u8, tempo: Option<f64>, gewicht_kg: f64) -> f64 {
    let k = faktor(gang);
    if k == 1.0 {
        return soll;
    }
    let v = tempo.unwrap_or(0.0).clamp(0.0, 80.0) / 3.6;
    let luft = 0.5 * 0.51 * v * v * (k * k * k - 1.0) / ((gewicht_kg + RAD_KG) * 9.81);
    let s = k * soll + ((k - 1.0) * 0.004 + luft) * 100.0;
    // Grobe Stufen: Schwankt das Tempo leicht, braucht der Trainer keinen neuen Befehl.
    (s.clamp(-10.0, 20.0) * 5.0).round() / 5.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gaenge() {
        assert_eq!(steigung(3.37, NEUTRAL, Some(30.0), 75.0), 3.37);
        let s: Vec<_> = (1..=GAENGE).map(|g| steigung(4.0, g, Some(25.0), 75.0)).collect();
        assert!(s.windows(2).all(|w| w[0] < w[1] || w[1] == 20.0), "höherer Gang ist schwerer: {s:?}");
        assert_eq!(steigung(20.0, GAENGE, Some(80.0), 75.0), 20.0);
        assert_eq!((begrenze(-3), begrenze(99)), (1, GAENGE));
        assert!(steigung(4.0, 14, None, 75.0) > 4.0, "ohne Tempo zählt nur die Steigung");
    }
}
