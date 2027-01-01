//! Tempo auf der Straße aus Leistung, Gewicht und Steigung. Die Rolle taugt dafür nicht: Bei fester Zielleistung
//! bestimmt allein der eingelegte Gang, wie schnell sie dreht.

use crate::weitere::RAD_KG;

/// Übliche Werte für ein Rennrad auf Asphalt: Rollwiderstand, Stirnfläche mal cw (Hände am Bremsgriff), Luft auf Meereshöhe.
const ROLLEN: f64 = 0.004;
const CWA: f64 = 0.32;
const LUFT: f64 = 1.225;
const SCHRITT_S: f64 = 0.25;

/// Tempo in km/h, `ms` später. Gerechnet wird über die Bewegungsenergie, so geht auch das Anfahren aus dem Stand.
pub fn weiter(kmh: f64, watt: f64, steigung: f64, gewicht_kg: f64, ms: f64) -> f64 {
    let masse = gewicht_kg + RAD_KG;
    let mut v = kmh / 3.6;
    let mut rest = (ms / 1000.0).clamp(0.0, 60.0);
    while rest > 0.0 {
        let s = rest.min(SCHRITT_S);
        let kraft = masse * 9.81 * (steigung / 100.0 + ROLLEN) + 0.5 * LUFT * CWA * v * v;
        // Bergab rollt das Rad auch aus dem Stand und ohne Tritt los.
        let weg = if kraft < 0.0 { v.max(0.5) } else { v };
        v = (v * v + 2.0 * (watt.max(0.0) - kraft * weg) * s / masse).max(0.0).sqrt();
        rest -= s;
    }
    (v * 3.6).min(120.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nach(watt: f64, steigung: f64, kg: f64) -> f64 {
        weiter(weiter(weiter(weiter(0.0, watt, steigung, kg, 60e3), watt, steigung, kg, 60e3), watt, steigung, kg, 60e3), watt, steigung, kg, 60e3)
    }
    #[test]
    fn tempo_auf_der_strasse() {
        // 200 W mit 81 kg: in der Ebene rund 34 km/h, nicht 47.
        assert!((33.0..35.0).contains(&nach(200.0, 0.0, 81.0)), "{}", nach(200.0, 0.0, 81.0));
        assert!((13.5..15.0).contains(&nach(250.0, 7.0, 75.0)), "{}", nach(250.0, 7.0, 75.0));
        assert!(nach(200.0, 2.0, 60.0) > nach(200.0, 2.0, 90.0));
        assert_eq!(nach(0.0, 0.0, 75.0), 0.0);
        assert!((50.0..90.0).contains(&nach(0.0, -8.0, 75.0)));
    }
    #[test]
    fn traege() {
        let v = weiter(0.0, 200.0, 0.0, 81.0, 5000.0);
        assert!((10.0..20.0).contains(&v), "Anfahren dauert: {v}");
        assert!(weiter(34.0, 0.0, 0.0, 81.0, 3000.0) > 28.0, "Ausrollen auch");
    }
}
