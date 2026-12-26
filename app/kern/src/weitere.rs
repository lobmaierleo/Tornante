//! Geräte ohne Bluetooth-Normprofil: Tacx (FE-C über BLE), ältere Wahoo-Trainer, CORE und Lenkertasten
//! nach OpenBikeControl. Fundstellen und Lizenzen der Beschreibungen in `docs/quellen.md`.

use crate::protokoll::Steuerbefehl;

/// Rollwiderstand 0,0040, Luftwiderstand 0,51 kg/m, dieselben Werte wie bei FTMS.
const CRR_FEC: u8 = 80; // in 0,00005
const CW_FEC: u8 = 51; // in 0,01 kg/m
pub const RAD_KG: f64 = 8.0;

// ---- Tacx ----

const SYNC: u8 = 0xA4;
fn xor(b: &[u8]) -> u8 {
    b.iter().fold(0, |a, x| a ^ x)
}
/// Eine FE-C-Datenseite in eine bestätigte ANT-Nachricht verpacken.
pub(crate) fn fec(seite: [u8; 8]) -> Vec<u8> {
    let mut v = vec![SYNC, 9, 0x4F, 5];
    v.extend(seite);
    v.push(xor(&v));
    v
}
/// Datenseite einer empfangenen Nachricht; bei falscher Prüfsumme nichts.
pub fn fec_seite(b: &[u8]) -> Option<[u8; 8]> {
    let b = b.get(..13)?;
    (b[0] == SYNC && b[1] == 9 && xor(&b[..12]) == b[12]).then(|| b[4..12].try_into().ok()).flatten()
}
pub fn tacx_befehl(b: Steuerbefehl) -> Vec<u8> {
    const F: u8 = 0xFF;
    fec(match b {
        Steuerbefehl::Widerstand(p) => [0x30, F, F, F, F, F, F, p.min(100) * 2],
        Steuerbefehl::Zielleistung(w) => {
            let [a, b] = (w.clamp(0, 4000) as u16 * 4).to_le_bytes();
            [0x31, F, F, F, F, F, a, b]
        }
        Steuerbefehl::Luft => [0x32, F, F, F, F, CW_FEC, 127, 100], // kein Wind, kein Windschatten
        Steuerbefehl::Steigung(s) => {
            let [a, b] = ((s as i32 + 20_000).clamp(0, 40_000) as u16).to_le_bytes();
            [0x33, F, F, F, F, a, b, CRR_FEC]
        }
        Steuerbefehl::Fahrer(kg100) => {
            let [a, b] = kg100.to_le_bytes();
            let rad = (RAD_KG / 0.05) as u16; // 12 Bit in 0,05 kg
            // Raddurchmesser 0,67 m, Übersetzung 2,7
            [0x37, a, b, F, (rad << 4) as u8, (rad >> 4) as u8, 67, 90]
        }
        // Kennt FE-C nicht; der Trainer (`trainer.rs`) fragt danach nicht.
        Steuerbefehl::SteuerungAnfordern | Steuerbefehl::StartenOderFortsetzen | Steuerbefehl::Zuruecksetzen => [0x30, F, F, F, F, F, F, 0],
    })
}
#[derive(Debug, Default, PartialEq)]
pub struct TacxDaten {
    pub tempo_kmh: Option<f64>,
    pub trittfrequenz: Option<f64>,
    pub leistung: Option<i16>,
}
pub fn tacx_daten(b: &[u8]) -> Option<TacxDaten> {
    let s = fec_seite(b)?;
    let mut d = TacxDaten::default();
    match s[0] {
        0x10 => d.tempo_kmh = Some(u16::from_le_bytes([s[4], s[5]])).filter(|t| *t != 0xFFFF).map(|t| t as f64 * 0.0036),
        0x19 => {
            d.trittfrequenz = Some(s[2]).filter(|t| *t != 0xFF).map(f64::from);
            d.leistung = Some(u16::from_le_bytes([s[5], s[6] & 0x0F])).filter(|w| *w != 0xFFF).map(|w| w as i16);
        }
        _ => return None,
    }
    Some(d)
}
/// Meldet der Trainer einen Befehl als gescheitert, ist es die Nummer dieser Seite.
pub fn tacx_abgelehnt(b: &[u8]) -> Option<u8> {
    fec_seite(b).filter(|s| s[0] == 0x47 && (1..=3).contains(&s[3])).map(|s| s[1])
}

// ---- Wahoo ----

pub fn wahoo_befehl(b: Steuerbefehl) -> Vec<u8> {
    let mit = |op: u8, werte: &[u16]| [op].into_iter().chain(werte.iter().flat_map(|w| w.to_le_bytes())).collect();
    match b {
        Steuerbefehl::Widerstand(p) => mit(0x40, &[((100 - p.min(100) as u32) * 16383 / 100) as u16]),
        Steuerbefehl::Zielleistung(w) => mit(0x42, &[w.max(0) as u16]),
        // Gewicht mit Rad in 0,01 kg, Roll- und Luftwiderstand in Tausendsteln
        Steuerbefehl::Fahrer(kg100) => mit(0x43, &[kg100.saturating_add((RAD_KG * 100.0) as u16), 4, 510]),
        // -100 % bis 100 % auf 0 bis 65535
        Steuerbefehl::Steigung(s) => mit(0x46, &[((10_000 + s.clamp(-10_000, 10_000) as i32) * 65535 / 20_000) as u16]),
        Steuerbefehl::Luft => mit(0x47, &[32767]), // Wind 0 m/s
        Steuerbefehl::SteuerungAnfordern => vec![0x20, 0xEE, 0xFC],
        Steuerbefehl::StartenOderFortsetzen | Steuerbefehl::Zuruecksetzen => mit(0x40, &[16383]),
    }
}
/// (Befehl, angenommen)
pub fn wahoo_antwort(b: &[u8]) -> Option<(u8, bool)> {
    Some((*b.get(1)?, b[0] == 1))
}

// ---- CORE ----

/// Core Body Temperature: (Kern, Haut) in °C.
pub fn core_temperatur(b: &[u8]) -> Option<(Option<f64>, Option<f64>)> {
    let f = *b.first()?;
    let lies = |i: usize| b.get(i..i + 2).map(|x| i16::from_le_bytes([x[0], x[1]]));
    let grad = |roh: i16| {
        let t = roh as f64 / 100.0;
        // Außerhalb lebender Körper ist der Wert ein Messfehler.
        Some(if f & 1 << 3 != 0 { (t - 32.0) / 1.8 } else { t }).filter(|t| roh != 0x7FFF && (10.0..=45.0).contains(t))
    };
    let kern = grad(lies(1)?);
    let haut = if f & 1 != 0 { grad(lies(3)?) } else { None };
    Some((kern, haut))
}

// ---- Lenkertasten (OpenBikeControl) ----

pub mod taste {
    pub const HOCH: u8 = 0x01;
    pub const RUNTER: u8 = 0x02;
    pub const GANG: u8 = 0x03;
    pub const SCHWERER: u8 = 0x30;
    pub const LEICHTER: u8 = 0x31;
    pub const UEBERSPRINGEN: u8 = 0x32;
    pub const PAUSE: u8 = 0x33;
    pub const WEITER: u8 = 0x34;
    pub const RUNDE: u8 = 0x35;
}
/// (Taste, Zustand) je geänderter Taste; 0 = losgelassen, 1 = gedrückt, sonst Zahlenwert.
pub fn tasten(b: &[u8]) -> Option<Vec<(u8, u8)>> {
    let (art, rest) = b.split_first()?;
    (*art == 1).then(|| rest.chunks_exact(2).map(|p| (p[0], p[1])).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tacx() {
        let b = tacx_befehl(Steuerbefehl::Zielleistung(200));
        assert_eq!(b[..12], [0xA4, 9, 0x4F, 5, 0x31, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x20, 3]);
        assert_eq!(xor(&b), 0, "Prüfsumme über alles ergibt null");
        assert_eq!(fec_seite(&tacx_befehl(Steuerbefehl::Steigung(-150))).unwrap(), [0x33, 255, 255, 255, 255, 0x8A, 0x4D, 80]);
        assert_eq!(fec_seite(&tacx_befehl(Steuerbefehl::Widerstand(50))).unwrap()[7], 100);
        assert_eq!(fec_seite(&tacx_befehl(Steuerbefehl::Fahrer(7500))).unwrap(), [0x37, 0x4C, 0x1D, 255, 0, 10, 67, 90]);
        let mut d = fec([0x19, 1, 90, 0, 0, 0x2C, 0x61, 0x20]);
        assert_eq!(tacx_daten(&d), Some(TacxDaten { trittfrequenz: Some(90.0), leistung: Some(300), ..Default::default() }));
        d[7] ^= 1;
        assert_eq!(tacx_daten(&d), None, "falsche Prüfsumme");
        assert_eq!(tacx_daten(&fec([0x10, 25, 0, 0, 0x10, 0x27, 255, 0x20])).unwrap().tempo_kmh, Some(36.0));
        assert_eq!(tacx_daten(&fec([0x19, 1, 255, 0, 0, 0xFF, 0x0F, 0])), Some(TacxDaten::default()));
        assert_eq!(tacx_abgelehnt(&fec([0x47, 0x31, 1, 3, 0, 0, 0, 0])), Some(0x31));
        assert_eq!(tacx_abgelehnt(&fec([0x47, 0x31, 1, 0, 0, 0, 0, 0])), None);
        assert_eq!(tacx_daten(&[0xA4, 9]), None);
    }
    #[test]
    fn wahoo() {
        assert_eq!(wahoo_befehl(Steuerbefehl::SteuerungAnfordern), [0x20, 0xEE, 0xFC]);
        assert_eq!(wahoo_befehl(Steuerbefehl::Zielleistung(300)), [0x42, 0x2C, 1]);
        assert_eq!(wahoo_befehl(Steuerbefehl::Widerstand(0)), [0x40, 0xFF, 0x3F]);
        assert_eq!(wahoo_befehl(Steuerbefehl::Steigung(0)), [0x46, 0xFF, 0x7F]);
        assert_eq!(wahoo_befehl(Steuerbefehl::Fahrer(7500)), [0x43, 0x6C, 0x20, 4, 0, 0xFE, 1]);
        assert_eq!(wahoo_antwort(&[1, 0x42, 1, 0, 0x2C, 1]), Some((0x42, true)));
        assert_eq!(wahoo_antwort(&[1]), None);
    }
    #[test]
    fn core() {
        assert_eq!(core_temperatur(&[0x05, 0x74, 0x0E, 0x48, 0x0D, 3]), Some((Some(37.0), Some(34.0))));
        assert_eq!(core_temperatur(&[0, 0xFF, 0x7F]), Some((None, None)), "noch kein Wert");
        let (k, _) = core_temperatur(&[0x08, 0x84, 0x26]).unwrap(); // 98,60 °F
        assert!((k.unwrap() - 37.0).abs() < 1e-9);
        assert_eq!(core_temperatur(&[1, 0x74, 0x0E]), None, "abgeschnitten");
    }
    #[test]
    fn lenkertasten() {
        assert_eq!(tasten(&[1, 1, 1, 2, 0]), Some(vec![(1, 1), (2, 0)]));
        assert_eq!(tasten(&[2, 1, 1]), None);
    }
}
