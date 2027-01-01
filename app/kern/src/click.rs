//! Zwift Click: der ältere mit einem Teil und der neuere aus zwei Teilen (links und rechts).
//! Fundstellen der Protokollbeschreibungen in `docs/quellen.md`. Kein fremder Code.
//!
//! Der linke Teil des neueren Click schweigt, wenn Zwift ihn nicht regelmäßig freigibt. Die App umgeht
//! diese Sperre nicht: Sie erkennt sie, sagt es, und der rechte Teil allein reicht zum Schalten.

use crate::protokoll::{uuid, DIENSTE};
use serde::{Deserialize, Serialize};

pub const GRUSS: &[u8] = b"RideOn";
/// Leere Antwort auf die Freigabefrage; danach meldet der neuere Click seine Tasten.
const LEERE_ANTWORT: &[u8] = &[0xFF, 0x04, 0x00];
/// Firmenkennung in der Werbung, danach die Bauart.
pub const HERSTELLER: u16 = 0x094A;
/// Zwei Teile melden denselben Druck, der linke reicht ihn bis zu 200 ms später weiter.
pub const ECHO_MS: f64 = 500.0;
/// Zweimal Z innerhalb dieser Zeit heißt voriger Titel. So lange wartet ein einzelner Druck auf den zweiten.
pub const DOPPEL_MS: f64 = 400.0;
/// Ohne Fahrt und ohne Tastendruck darf der Click danach schlafen, das schont die Knopfzelle.
const WACH_MS: f64 = 600_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seite {
    Links,
    Rechts,
}
impl Seite {
    /// Bauart aus Werbung oder Seriennummer.
    fn von(art: u8) -> Option<Seite> {
        match art {
            0x0A => Some(Seite::Rechts),
            0x0B => Some(Seite::Links),
            _ => None,
        }
    }
    /// Aus den Herstellerdaten der Werbung, ohne die Firmenkennung.
    pub fn aus_werbung(b: &[u8]) -> Option<Seite> {
        Seite::von(*b.first()?)
    }
    /// Die Seriennummer beginnt mit der Bauart, etwa „0B-…“.
    pub fn aus_seriennummer(b: &[u8]) -> Option<Seite> {
        Seite::von(u8::from_str_radix(std::str::from_utf8(b.get(..2)?).ok()?, 16).ok()?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Knopf {
    Plus,
    Minus,
    A,
    B,
    Y,
    Z,
    Links,
    Hoch,
    Rechts,
    Runter,
}
/// Was eine Taste während der Fahrt tut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Funktion {
    Schwerer,
    Leichter,
    Pause,
    /// Frei gefahren: neue Runde.
    Ueberspringen,
    Zurueck,
    Beenden,
    Modus,
    Werte,
    Musik,
    /// Einmal: nächster Titel, zweimal schnell: voriger.
    Titel,
    Lauter,
    Leiser,
}
/// Jede Taste hat genau eine Funktion und jede Funktion genau eine Taste, nur Z wechselt den Titel in beide
/// Richtungen. Bildschirm und Anleitung lesen dieselbe
/// Liste über die Ansicht. In Menüs und Rückfragen gilt stattdessen: + und − wählen, A drückt, B geht zurück.
pub const BELEGUNG: [(Knopf, Funktion); 10] = [
    (Knopf::Plus, Funktion::Schwerer),
    (Knopf::Minus, Funktion::Leichter),
    (Knopf::A, Funktion::Pause),
    (Knopf::B, Funktion::Beenden),
    (Knopf::Links, Funktion::Zurueck),
    (Knopf::Rechts, Funktion::Ueberspringen),
    (Knopf::Hoch, Funktion::Modus),
    (Knopf::Runter, Funktion::Werte),
    (Knopf::Y, Funktion::Musik),
    (Knopf::Z, Funktion::Titel),
];
/// Mit verbundenem Player, dessen Lautstärke sich stellen lässt: Lauter und Leiser brauchen eigene Tasten. Betriebsart
/// und weitere Werte ändert man beim Fahren selten, sie bleiben auf dem Bildschirm.
pub const MIT_MUSIK: [(Knopf, Funktion); 10] = {
    let mut b = BELEGUNG;
    b[6].1 = Funktion::Lauter;
    b[7].1 = Funktion::Leiser;
    b
};
/// Ersatz, solange der linke Teil fehlt oder gesperrt ist: Der rechte muss zum Fahren reichen.
pub const NUR_RECHTS: [(Knopf, Funktion); 5] =
    [(Knopf::Plus, Funktion::Schwerer), (Knopf::B, Funktion::Leichter), (Knopf::A, Funktion::Pause), (Knopf::Z, Funktion::Ueberspringen), (Knopf::Y, Funktion::Musik)];

/// Der ältere Click hat nur + und −, die ersten zwei Einträge.
pub fn belegung(zweiteilig: bool, nur_rechts: bool, lautstaerke: bool) -> &'static [(Knopf, Funktion)] {
    if !zweiteilig {
        &BELEGUNG[..2]
    } else if nur_rechts {
        &NUR_RECHTS
    } else if lautstaerke {
        &MIT_MUSIK
    } else {
        &BELEGUNG
    }
}
pub fn funktion(nur_rechts: bool, lautstaerke: bool, k: Knopf) -> Option<Funktion> {
    belegung(true, nur_rechts, lautstaerke).iter().find(|b| b.0 == k).map(|b| b.1)
}

/// Bit in der Tastenmaske des neueren Click.
const BITS: [(u32, Knopf); 10] =
    [(0, Knopf::Links), (1, Knopf::Hoch), (2, Knopf::Rechts), (3, Knopf::Runter), (4, Knopf::A), (5, Knopf::B), (6, Knopf::Y), (7, Knopf::Z), (8, Knopf::Minus), (12, Knopf::Plus)];
impl Knopf {
    pub fn ist_links(self) -> bool {
        matches!(self, Knopf::Minus | Knopf::Links | Knopf::Hoch | Knopf::Rechts | Knopf::Runter)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Meldung {
    /// Alle gerade gedrückten Tasten.
    Tasten(Vec<Knopf>),
    Batterie(u8),
    /// Nur der linke Teil fragt nach einer Freigabe.
    Freigabefrage,
    Gesperrt(bool),
}

fn zahl(b: &mut &[u8]) -> Option<u64> {
    let mut n = 0u64;
    for i in 0..10 {
        let (&x, rest) = b.split_first()?;
        *b = rest;
        n |= ((x & 0x7F) as u64).checked_shl(7 * i)?;
        if x & 0x80 == 0 {
            return Some(n);
        }
    }
    None
}
enum Feld<'a> {
    Zahl(u64),
    Bytes(&'a [u8]),
}
/// Erstes Feld mit dieser Nummer in einer Protocol-Buffers-Nachricht.
fn feld(mut b: &[u8], nr: u64) -> Option<Feld<'_>> {
    while !b.is_empty() {
        let k = zahl(&mut b)?;
        let f = match k & 7 {
            0 => Feld::Zahl(zahl(&mut b)?),
            2 => {
                let n = usize::try_from(zahl(&mut b)?).ok().filter(|n| *n <= b.len())?;
                let (x, rest) = b.split_at(n);
                b = rest;
                Feld::Bytes(x)
            }
            _ => return None,
        };
        if k >> 3 == nr {
            return Some(f);
        }
    }
    None
}
fn zahlfeld(b: &[u8], nr: u64) -> Option<u64> {
    match feld(b, nr)? {
        Feld::Zahl(n) => Some(n),
        Feld::Bytes(_) => None,
    }
}

pub fn lies(b: &[u8]) -> Option<Meldung> {
    let (art, rest) = b.split_first()?;
    match art {
        // Älterer Click: Feld 1 ist Plus, Feld 2 ist Minus, 0 heißt gedrückt.
        0x37 => {
            let (plus, minus) = (zahlfeld(rest, 1), zahlfeld(rest, 2));
            (plus.is_some() || minus.is_some()).then(|| Meldung::Tasten([(plus, Knopf::Plus), (minus, Knopf::Minus)].into_iter().filter(|(z, _)| *z == Some(0)).map(|x| x.1).collect()))
        }
        // Neuerer Click: eine Maske, gelöschtes Bit heißt gedrückt.
        0x23 => zahlfeld(rest, 1).map(|m| Meldung::Tasten(BITS.iter().filter(|(bit, _)| m >> bit & 1 == 0).map(|x| x.1).collect())),
        0x19 => zahlfeld(rest, 2).and_then(|n| u8::try_from(n).ok()).filter(|n| *n <= 100).map(Meldung::Batterie),
        0xFF if rest.starts_with(&[3, 0]) => Some(Meldung::Freigabefrage),
        0xFF if rest.starts_with(&[5, 0]) => match feld(&rest[2..], 93)? {
            Feld::Bytes(x) => zahlfeld(x, 2).map(|n| Meldung::Gesperrt(n == 1)),
            Feld::Zahl(_) => None,
        },
        _ => None,
    }
}

/// Zustand eines verbundenen Click.
#[derive(Debug, Default)]
pub struct Click {
    pub seite: Option<Seite>,
    pub gesperrt: bool,
    pub batterie: Option<u8>,
    pub gedrueckt: Vec<Knopf>,
    /// Der Click hat auf unseren Gruß geantwortet.
    pub bereit: bool,
    antworte: bool,
    letzter_druck: f64,
    naechster_gruss: f64,
}
impl Click {
    pub fn neu(gesperrt: bool, jetzt: f64) -> Self {
        // Die Abonnements brauchen einen Moment, bis der Click sie beachtet.
        Click { gesperrt, letzter_druck: jetzt, naechster_gruss: jetzt + 500.0, ..Default::default() }
    }
    /// Nimmt ein Paket an und liefert neu gedrückte Tasten.
    pub fn daten(&mut self, merkmal: u16, b: &[u8], jetzt: f64) -> Vec<Knopf> {
        let mut neu = vec![];
        match merkmal {
            uuid::BATTERIESTAND => self.batterie = b.first().copied().filter(|p| *p <= 100),
            uuid::SERIENNUMMER => self.seite = Seite::aus_seriennummer(b).or(self.seite),
            uuid::CLICK_ANTWORT if b.starts_with(GRUSS) => {
                self.antworte |= !self.bereit;
                self.bereit = true;
            }
            uuid::CLICK_MELDUNG => match lies(b) {
                Some(Meldung::Tasten(t)) => {
                    neu = t.iter().copied().filter(|k| !self.gedrueckt.contains(k)).collect();
                    self.gedrueckt = t;
                    self.bereit = true;
                    if !neu.is_empty() {
                        self.letzter_druck = jetzt;
                    }
                    if neu.iter().any(|k| k.ist_links()) {
                        self.gesperrt = false;
                    }
                }
                Some(Meldung::Batterie(p)) => self.batterie = Some(p),
                Some(Meldung::Freigabefrage) => self.seite = Some(Seite::Links),
                Some(Meldung::Gesperrt(g)) => {
                    self.gesperrt = g;
                    self.seite = Some(Seite::Links);
                }
                None => {}
            },
            _ => {}
        }
        neu
    }
    /// Fälliger Befehl: grüßen, bis eine Antwort kommt, danach wach halten.
    pub fn takt(&mut self, zweiteilig: bool, faehrt: bool, jetzt: f64) -> Option<&'static [u8]> {
        if std::mem::take(&mut self.antworte) && zweiteilig {
            return Some(LEERE_ANTWORT);
        }
        if jetzt < self.naechster_gruss || (self.bereit && !faehrt && jetzt - self.letzter_druck > WACH_MS) {
            return None;
        }
        self.naechster_gruss = jetzt + if !self.bereit { 2000.0 } else if zweiteilig { 25_000.0 } else { 5000.0 };
        Some(GRUSS)
    }
}

/// Paket des neueren Click mit einer gedrückten Taste, für die Demo.
pub fn maske(k: Knopf) -> Vec<u8> {
    let mut m = u32::MAX & !BITS.iter().find(|b| b.1 == k).map_or(0, |b| 1 << b.0);
    let mut v = vec![0x23, 8];
    while m >= 0x80 {
        v.push(m as u8 | 0x80);
        m >>= 7;
    }
    v.push(m as u8);
    v
}
pub fn maske_frei() -> Vec<u8> {
    vec![0x23, 8, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F]
}

pub fn ist_click(dienste: &[u16]) -> bool {
    dienste.iter().any(|d| [uuid::DIENST_CLICK, uuid::DIENST_CLICK_2].contains(d)) && !dienste.iter().any(|d| DIENSTE.iter().any(|x| x.nr == *d && !x.allein && x.nur_mit.is_empty()))
}
pub fn ist_zweiteilig(dienste: &[u16]) -> bool {
    dienste.contains(&uuid::DIENST_CLICK_2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meldungen() {
        use Knopf::*;
        assert_eq!(lies(&[0x37, 8, 0, 16, 1]), Some(Meldung::Tasten(vec![Plus])));
        assert_eq!(lies(&[0x37, 8, 1, 16, 0]), Some(Meldung::Tasten(vec![Minus])));
        assert_eq!(lies(&[0x37, 8, 1, 16, 1]), Some(Meldung::Tasten(vec![])));
        assert_eq!(lies(&[0x37]), None);
        assert_eq!(lies(&[0x23, 8, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F]), Some(Meldung::Tasten(vec![])));
        // 0xFFFFEFFF: Bit 12, 0xFFFFFEF7: Bits 3 und 8
        assert_eq!(lies(&[0x23, 8, 0xFF, 0xDF, 0xFF, 0xFF, 0x0F]), Some(Meldung::Tasten(vec![Plus])));
        assert_eq!(lies(&[0x23, 8, 0xF7, 0xFD, 0xFF, 0xFF, 0x0F]), Some(Meldung::Tasten(vec![Runter, Minus])));
        assert_eq!(lies(&[0x23, 8, 0xFF]), None, "abgeschnitten");
        assert_eq!(lies(&[0x19, 0x10, 87]), Some(Meldung::Batterie(87)));
        assert_eq!(lies(&[0xFF, 3, 0, 0x0A, 1, 2]), Some(Meldung::Freigabefrage));
        assert_eq!(lies(&[0xFF, 5, 0, 0xEA, 5, 4, 8, 1, 16, 1]), Some(Meldung::Gesperrt(true)));
        assert_eq!(lies(&[0xFF, 5, 0, 0xEA, 5, 2, 16, 0]), Some(Meldung::Gesperrt(false)));
        assert!(BITS.iter().all(|(_, k)| lies(&maske(*k)) == Some(Meldung::Tasten(vec![*k]))));
        assert_eq!(lies(&maske_frei()), Some(Meldung::Tasten(vec![])));
        for kaputt in [&[][..], &[0xFF], &[0xFF, 5, 0, 0xEA, 5], &[0xFF, 5, 0, 0xEA, 5, 9, 1], &[0x23, 8, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]] {
            assert_eq!(lies(kaputt), None, "{kaputt:?}");
        }
        assert_eq!((Seite::aus_seriennummer(b"0B-1234"), Seite::aus_seriennummer(b"09-1"), Seite::aus_seriennummer(b"x")), (Some(Seite::Links), None, None));
    }
    #[test]
    fn jede_taste_hat_eine_funktion() {
        for b in [&BELEGUNG[..], &MIT_MUSIK, &NUR_RECHTS] {
            for (i, x) in b.iter().enumerate() {
                assert!(b[i + 1..].iter().all(|y| x.0 != y.0 && x.1 != y.1), "{x:?} doppelt");
            }
        }
        assert_eq!((funktion(false, true, Knopf::Hoch), funktion(false, true, Knopf::Runter)), (Some(Funktion::Lauter), Some(Funktion::Leiser)));
        assert_eq!((funktion(false, true, Knopf::Plus), funktion(false, true, Knopf::Minus)), (Some(Funktion::Schwerer), Some(Funktion::Leichter)));
    }
    #[test]
    fn begruessung() {
        let mut c = Click::neu(false, 0.0);
        assert_eq!(c.takt(true, false, 250.0), None);
        assert_eq!(c.takt(true, false, 500.0), Some(GRUSS));
        assert_eq!(c.takt(true, false, 2500.0), Some(GRUSS), "ohne Antwort noch einmal");
        c.daten(uuid::CLICK_ANTWORT, GRUSS, 2600.0);
        assert_eq!(c.takt(true, false, 2700.0), Some(LEERE_ANTWORT));
        c.daten(uuid::CLICK_ANTWORT, GRUSS, 2800.0);
        assert_eq!(c.takt(true, false, 2900.0), None, "nur einmal");
        assert_eq!(c.takt(true, false, 700_000.0), None, "darf ohne Fahrt schlafen");
        assert_eq!(c.takt(true, true, 700_000.0), Some(GRUSS));
    }
    #[test]
    fn trainer_mit_zwift_dienst_ist_kein_click() {
        assert!(ist_click(&[uuid::DIENST_CLICK_2, uuid::DIENST_BATTERIE]));
        assert!(!ist_click(&[uuid::DIENST_FTMS, uuid::DIENST_CLICK_2]));
        assert!(!ist_click(&[uuid::DIENST_PULS]));
    }
}
