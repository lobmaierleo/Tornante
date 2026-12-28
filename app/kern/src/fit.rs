//! FIT-Aktivitätsdatei schreiben. Eigener Encoder, kein Code aus dem Garmin-SDK;
//! Lizenzlage und genutzte Teile des Protokolls stehen in `docs/fit-lizenz.md`.

use crate::aufzeichnung::*;
use crate::sprache::t;

/// FIT zählt Sekunden ab dem 31.12.1989 00:00 UTC.
const EPOCHE: i64 = 631_065_600;
/// „development“: für Software ohne eigene, von Garmin vergebene Herstellernummer.
const HERSTELLER: u16 = 255;
const PRODUKTNAME: &str = "Tornante";

// Nachrichtennummern
const FILE_ID: u16 = 0;
const SESSION: u16 = 18;
const LAP: u16 = 19;
const RECORD: u16 = 20;
const EVENT: u16 = 21;
const DEVICE_INFO: u16 = 23;
const ACTIVITY: u16 = 34;
const HRV: u16 = 78;

// Aufzählungswerte
const DATEI_AKTIVITAET: u8 = 4;
const EV_TIMER: u8 = 0;
const EV_SESSION: u8 = 8;
const EV_LAP: u8 = 9;
const EV_ACTIVITY: u8 = 26;
const TYP_START: u8 = 0;
const TYP_STOP: u8 = 1;
const TYP_STOP_ALLE: u8 = 4;
const RADFAHREN: u8 = 2;
const ROLLENTRAINER: u8 = 6;
const RUNDE_MANUELL: u8 = 0;
const RUNDE_ZEIT: u8 = 1;
const RUNDE_ENDE: u8 = 7;

const ZEITSTEMPEL: u8 = 253;
const INDEX: u8 = 254;

enum W {
    Enum(u8),
    U8(Option<u8>),
    U16(Option<u16>),
    U32(Option<u32>),
    U32z(u32),
    Text(&'static str),
    I16(Option<i16>),
    /// Feld aus fünf Werten, leere Plätze am Ende sind ungültig.
    U16x5([u16; 5]),
}
impl W {
    /// (Größe in Byte, Basistyp)
    fn typ(&self) -> (u8, u8) {
        match self {
            W::Enum(_) => (1, 0x00),
            W::U8(_) => (1, 0x02),
            W::U16(_) => (2, 0x84),
            W::U32(_) => (4, 0x86),
            W::U32z(_) => (4, 0x8C),
            W::Text(t) => (t.len() as u8 + 1, 0x07),
            W::I16(_) => (2, 0x83),
            W::U16x5(_) => (10, 0x84),
        }
    }
    fn schreibe(&self, v: &mut Vec<u8>) {
        match self {
            W::Enum(x) => v.push(*x),
            W::U8(x) => v.push(x.unwrap_or(0xFF)),
            W::U16(x) => v.extend(x.unwrap_or(0xFFFF).to_le_bytes()),
            W::U32(x) => v.extend(x.unwrap_or(0xFFFF_FFFF).to_le_bytes()),
            W::U32z(x) => v.extend(x.to_le_bytes()),
            W::I16(x) => v.extend(x.unwrap_or(0x7FFF).to_le_bytes()),
            W::U16x5(x) => v.extend(x.iter().flat_map(|x| x.to_le_bytes())),
            W::Text(t) => {
                v.extend(t.as_bytes());
                v.push(0);
            }
        }
    }
}

fn crc(b: &[u8]) -> u16 {
    b.iter().fold(0, |c, x| (0..8).fold(c ^ *x as u16, |c, _| if c & 1 != 0 { c >> 1 ^ 0xA001 } else { c >> 1 }))
}

#[derive(Default)]
struct Schreiber {
    daten: Vec<u8>,
    /// Definierte Nachrichten; der Platz in der Liste ist die lokale Nummer (höchstens 16).
    definiert: Vec<u16>,
}
impl Schreiber {
    /// Jede Nachrichtenart hat innerhalb einer Datei immer dieselben Felder, deshalb genügt eine Definition je Art.
    fn nachricht(&mut self, nummer: u16, felder: &[(u8, W)]) {
        let lokal = self.definiert.iter().position(|n| *n == nummer).unwrap_or_else(|| {
            let l = self.definiert.len();
            self.definiert.push(nummer);
            self.daten.extend([0x40 | l as u8, 0, 0]); // Definition, reserviert, Little Endian
            self.daten.extend(nummer.to_le_bytes());
            self.daten.push(felder.len() as u8);
            for (n, w) in felder {
                let (groesse, typ) = w.typ();
                self.daten.extend([*n, groesse, typ]);
            }
            l
        });
        self.daten.push(lokal as u8);
        for (_, w) in felder {
            w.schreibe(&mut self.daten);
        }
    }
    fn fertig(self) -> Vec<u8> {
        let mut v = vec![14, 0x10]; // Kopfgröße, Protokoll 1.0
        v.extend(2100u16.to_le_bytes()); // Profilversion 21.00
        v.extend((self.daten.len() as u32).to_le_bytes());
        v.extend(b".FIT");
        v.extend(crc(&v).to_le_bytes());
        v.extend(self.daten);
        v.extend(crc(&v).to_le_bytes());
        v
    }
}

fn u16_(x: f64) -> u16 {
    x.round().clamp(0.0, 65534.0) as u16
}
/// 0,1 km/h in mm/s
fn mm_s(t: u16) -> u16 {
    u16_(t as f64 / 0.036)
}

pub fn schreibe(e: &Einheit, p: &[Punkt]) -> Result<Vec<u8>, String> {
    let (Some(erster), Some(letzter)) = (p.first(), p.last()) else {
        return Err(t("Diese Einheit enthält keine Messpunkte.").into());
    };
    let beginn = u32::try_from(e.start - EPOCHE).map_err(|_| t("Die Uhrzeit der Einheit ist ungültig."))?;
    // Der Punkt mit Sekunde v steht für die Sekunde, die bei v endet.
    let zeit = |v: u32| W::U32(Some(beginn + v));
    let hat_tempo = p.iter().any(|x| x.4.is_some());
    let (hat_steigung, hat_kern) = (p.iter().any(|x| x.6.steigung.is_some()), p.iter().any(|x| x.6.kern.is_some()));
    let mut s = Schreiber::default();

    s.nachricht(FILE_ID, &[(0, W::Enum(DATEI_AKTIVITAET)), (1, W::U16(Some(HERSTELLER))), (2, W::U16(Some(1))), (3, W::U32z(beginn)), (4, W::U32(Some(beginn))), (8, W::Text(PRODUKTNAME))]);
    s.nachricht(DEVICE_INFO, &[(ZEITSTEMPEL, W::U32(Some(beginn))), (0, W::U8(Some(0))), (2, W::U16(Some(HERSTELLER))), (4, W::U16(Some(1))), (5, W::U16(Some(100))), (27, W::Text(PRODUKTNAME))]);
    let ereignis = |s: &mut Schreiber, v: u32, typ: u8| s.nachricht(EVENT, &[(ZEITSTEMPEL, W::U32(Some(beginn + v))), (0, W::Enum(EV_TIMER)), (1, W::Enum(typ)), (4, W::U8(Some(0)))]);

    let anfang = erster.0.saturating_sub(1);
    ereignis(&mut s, anfang, TYP_START);
    let mut strecke = 0.0;
    let mut vorher = anfang;
    for x in p {
        if x.0 > vorher + 1 {
            ereignis(&mut s, vorher, TYP_STOP_ALLE);
            ereignis(&mut s, x.0 - 1, TYP_START);
        }
        vorher = x.0;
        strecke += x.4.map_or(0.0, |t| t as f64 / 36.0);
        let mut felder = vec![
            (ZEITSTEMPEL, zeit(x.0)),
            (7, W::U16(x.1)),
            (4, W::U8(x.2)),
            (3, W::U8(x.3)),
            (6, W::U16(x.4.map(mm_s))),
            (5, W::U32(hat_tempo.then_some((strecke * 100.0).round() as u32))),
        ];
        if hat_steigung {
            felder.push((9, W::I16(x.6.steigung.map(|s| s * 10)))); // 0,01 %
        }
        if hat_kern {
            felder.push((139, W::U16(x.6.kern))); // 0,01 °C
        }
        s.nachricht(RECORD, &felder);
        // RR-Intervalle stehen in der Datei hinter dem Messpunkt ihrer Sekunde, in 1/1000 s.
        for teil in x.6.rr.chunks(5) {
            let mut feld = [0xFFFF; 5];
            feld[..teil.len()].copy_from_slice(teil);
            s.nachricht(HRV, &[(0, W::U16x5(feld))]);
        }
    }
    ereignis(&mut s, letzter.0, TYP_STOP_ALLE);

    let teile = runden(e, p.len());
    let zusammen = |bereich: std::ops::Range<usize>| {
        let q = &p[bereich.clone()];
        let k = kennzahlen(q);
        // Eine Runde beginnt, wo die vorige endet; Pausen dazwischen gehören zur neuen Runde.
        let ab = if bereich.start == 0 { anfang } else { p[bereich.start - 1].0 };
        let bis = q[q.len() - 1].0;
        (k, ab, bis)
    };
    let umdrehungen = |b: std::ops::Range<usize>| p[b].iter().filter_map(|x| x.2).map(f64::from).sum::<f64>() / 60.0;
    let hat_tf = p.iter().any(|x| x.2.is_some());
    let u8_ = |x: Option<f64>| W::U8(x.map(|x| x.round().clamp(0.0, 254.0) as u8));
    let grad = |t: Option<f64>| W::U16(t.map(|t| u16_(t * 100.0)));
    for (i, r) in teile.iter().enumerate() {
        let (k, ab, bis) = zusammen(r.clone());
        let ausloeser = if i + 1 == teile.len() {
            RUNDE_ENDE
        } else if e.workout.is_some() {
            RUNDE_ZEIT
        } else {
            RUNDE_MANUELL
        };
        s.nachricht(
            LAP,
            &[
                (INDEX, W::U16(Some(i as u16))),
                (ZEITSTEMPEL, zeit(bis)),
                (0, W::Enum(EV_LAP)),
                (1, W::Enum(TYP_STOP)),
                (2, zeit(ab)),
                (7, W::U32(Some(bis.saturating_sub(ab) * 1000))),
                (8, W::U32(Some(k.dauer_s * 1000))),
                (9, W::U32(hat_tempo.then_some((k.distanz_m * 100.0).round() as u32))),
                (10, W::U32(hat_tf.then_some(umdrehungen(r.clone()).round() as u32))),
                (13, W::U16(hat_tempo.then_some(u16_(k.distanz_m / k.dauer_s as f64 * 1000.0)))),
                (14, W::U16(k.tempo_max.map(mm_s))),
                (15, u8_(k.puls)),
                (16, W::U8(k.puls_max)),
                (17, u8_(k.trittfrequenz)),
                (18, W::U8(k.trittfrequenz_max)),
                (19, W::U16(k.leistung.map(u16_))),
                (20, W::U16(k.leistung_max)),
                (24, W::Enum(ausloeser)),
                (25, W::Enum(RADFAHREN)),
                (39, W::Enum(ROLLENTRAINER)),
                (41, W::U32(k.leistung.map(|_| (k.arbeit_kj * 1000.0).round() as u32))),
                (158, grad(k.kern)),
                (160, grad(k.kern_max)),
            ],
        );
    }
    let (k, ab, bis) = zusammen(0..p.len());
    s.nachricht(
        SESSION,
        &[
            (INDEX, W::U16(Some(0))),
            (ZEITSTEMPEL, zeit(bis)),
            (0, W::Enum(EV_SESSION)),
            (1, W::Enum(TYP_STOP)),
            (2, zeit(ab)),
            (5, W::Enum(RADFAHREN)),
            (6, W::Enum(ROLLENTRAINER)),
            (7, W::U32(Some(bis.saturating_sub(ab) * 1000))),
            (8, W::U32(Some(k.dauer_s * 1000))),
            (9, W::U32(hat_tempo.then_some((k.distanz_m * 100.0).round() as u32))),
            (10, W::U32(hat_tf.then_some(umdrehungen(0..p.len()).round() as u32))),
            // Übliche Näherung: 1 kJ Arbeit am Pedal entspricht etwa 1 kcal Energieverbrauch.
            (11, W::U16(k.leistung.map(|_| u16_(k.arbeit_kj)))),
            (14, W::U16(hat_tempo.then_some(u16_(k.distanz_m / k.dauer_s as f64 * 1000.0)))),
            (15, W::U16(k.tempo_max.map(mm_s))),
            (16, u8_(k.puls)),
            (17, W::U8(k.puls_max)),
            (18, u8_(k.trittfrequenz)),
            (19, W::U8(k.trittfrequenz_max)),
            (20, W::U16(k.leistung.map(u16_))),
            (21, W::U16(k.leistung_max)),
            (25, W::U16(Some(0))),
            (26, W::U16(Some(teile.len() as u16))),
            (28, W::Enum(0)), // activity_end
            (45, W::U16(Some(u16_(e.ftp)))),
            (48, W::U32(k.leistung.map(|_| (k.arbeit_kj * 1000.0).round() as u32))),
            (208, grad(k.kern)),
            (210, grad(k.kern_max)),
        ],
    );
    s.nachricht(
        ACTIVITY,
        &[
            (ZEITSTEMPEL, zeit(bis)),
            (0, W::U32(Some(k.dauer_s * 1000))),
            (1, W::U16(Some(1))),
            (2, W::Enum(0)), // manual: eine einzelne Sportart
            (3, W::Enum(EV_ACTIVITY)),
            (4, W::Enum(TYP_STOP)),
            (5, W::U32(Some((beginn as i64 + bis as i64 + e.zone_min as i64 * 60).clamp(0, u32::MAX as i64) as u32))),
        ],
    );
    Ok(s.fertig())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pruefsumme() {
        // Bekannter Prüfwert für CRC-16/ARC
        assert_eq!(crc(b"123456789"), 0xBB3D);
    }
    #[test]
    fn aufbau() {
        let e = Einheit { id: "1".into(), start: 1_798_300_000, zone_min: 60, name: "x".into(), workout: None, ftp: 200.0, gewicht_kg: 70.0, fertig: true, runden: vec![0], werte: None, umriss: vec![], demo: false };
        let p: Vec<_> = (1..=5).chain(20..25).map(|v| Punkt(v, Some(200), None, Some(120), None, None, Zusatz::default())).collect();
        let d = schreibe(&e, &p).unwrap();
        assert_eq!(&d[8..12], b".FIT");
        assert_eq!(u32::from_le_bytes(d[4..8].try_into().unwrap()) as usize, d.len() - 16);
        assert_eq!(crc(&d), 0, "Prüfsumme über alles samt CRC ergibt null");
        assert!(schreibe(&e, &[]).is_err());
        assert!(schreibe(&Einheit { start: 0, ..e }, &p).is_err());
    }
}
