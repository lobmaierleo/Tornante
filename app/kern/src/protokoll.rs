//! Bluetooth-Messdaten lesen und FTMS-Befehle schreiben.
//!
//! Grundlage sind nur die offiziellen Dokumente der Bluetooth SIG (Fundstellen in `docs/quellen.md`).
//! Zu kurze Pakete ergeben `None`, überzählige Bytes am Ende werden ignoriert: Der Van Rysel hängt
//! zehn nicht genormte Bytes an Indoor Bike Data.

/// Kurzform (16 Bit) der verwendeten Dienste und Merkmale.
pub mod uuid {
    pub const DIENST_FTMS: u16 = 0x1826;
    pub const DIENST_LEISTUNG: u16 = 0x1818;
    pub const DIENST_CSC: u16 = 0x1816;
    pub const DIENST_PULS: u16 = 0x180D;

    pub const FTMS_FEATURE: u16 = 0x2ACC;
    pub const INDOOR_BIKE_DATA: u16 = 0x2AD2;
    pub const WIDERSTANDSBEREICH: u16 = 0x2AD6;
    pub const LEISTUNGSBEREICH: u16 = 0x2AD8;
    pub const STEUERPUNKT: u16 = 0x2AD9;
    pub const FTMS_STATUS: u16 = 0x2ADA;
    pub const LEISTUNGSMESSUNG: u16 = 0x2A63;
    pub const CSC_MESSUNG: u16 = 0x2A5B;
    pub const PULSMESSUNG: u16 = 0x2A37;

    // Eigene Nummern für Dienste und Merkmale mit langer Kennung (siehe `LANG`). Sie liegen in einem
    // Bereich, den die Bluetooth SIG nicht vergeben hat, und verlassen die App nie.
    pub const DIENST_TACX: u16 = 0xE001;
    pub const TACX_LESEN: u16 = 0xE002;
    pub const TACX_SCHREIBEN: u16 = 0xE003;
    /// Steuermerkmal älterer Wahoo-Trainer im Dienst 0x1818; steht als Kennzeichen auch in der Dienstliste.
    pub const WAHOO_STEUERUNG: u16 = 0xE011;
    pub const DIENST_CORE: u16 = 0xE021;
    pub const CORE_TEMPERATUR: u16 = 0xE022;
    pub const DIENST_TASTEN: u16 = 0xE031;
    pub const TASTEN: u16 = 0xE032;
    /// Zwift Click, ältere Bauart; die neuere wirbt mit einer kurzen Kennung. Die Merkmale sind dieselben.
    pub const DIENST_CLICK: u16 = 0xE041;
    pub const DIENST_CLICK_2: u16 = 0xFC82;
    pub const CLICK_MELDUNG: u16 = 0xE042;
    pub const CLICK_SCHREIBEN: u16 = 0xE043;
    pub const CLICK_ANTWORT: u16 = 0xE044;
    pub const DIENST_BATTERIE: u16 = 0x180F;
    pub const BATTERIESTAND: u16 = 0x2A19;
    pub const DIENST_GERAETEINFO: u16 = 0x180A;
    pub const SERIENNUMMER: u16 = 0x2A25;
}

/// Lange Kennungen zu den eigenen Nummern.
pub const LANG: [(u16, &str); 12] = [
    (uuid::DIENST_TACX, "6e40fec1-b5a3-f393-e0a9-e50e24dcca9e"),
    (uuid::TACX_LESEN, "6e40fec2-b5a3-f393-e0a9-e50e24dcca9e"),
    (uuid::TACX_SCHREIBEN, "6e40fec3-b5a3-f393-e0a9-e50e24dcca9e"),
    (uuid::WAHOO_STEUERUNG, "a026e005-0a7d-4ab3-97fa-f1500f9feb8b"),
    (uuid::DIENST_CORE, "00002100-5b1e-4347-b07c-97b514dae121"),
    (uuid::CORE_TEMPERATUR, "00002101-5b1e-4347-b07c-97b514dae121"),
    (uuid::DIENST_TASTEN, "d273f680-d548-419d-b9d1-fa0472345229"),
    (uuid::TASTEN, "d273f681-d548-419d-b9d1-fa0472345229"),
    (uuid::DIENST_CLICK, "00000001-19ca-4651-86e5-fa29dcdd09d1"),
    (uuid::CLICK_MELDUNG, "00000002-19ca-4651-86e5-fa29dcdd09d1"),
    (uuid::CLICK_SCHREIBEN, "00000003-19ca-4651-86e5-fa29dcdd09d1"),
    (uuid::CLICK_ANTWORT, "00000004-19ca-4651-86e5-fa29dcdd09d1"),
];

/// Was die Plattform mit einem Dienst tun soll. Reihenfolge gilt: erst lesen, dann abonnieren.
#[derive(Debug, serde::Serialize)]
pub struct Dienst {
    pub nr: u16,
    pub lesen: &'static [u16],
    pub hoeren: &'static [u16],
    pub schreiben: &'static [u16],
    /// Nur öffnen, wenn das Gerät keinen der Dienste davor hat: Auch manche Trainer tragen Zwifts Dienst.
    pub allein: bool,
    /// Beiwerk: nur öffnen, wenn einer dieser Dienste da ist. Danach wird nicht gesucht.
    pub nur_mit: &'static [u16],
}
/// Hier wartet die Plattform nicht auf eine Bestätigung des Geräts.
pub const OHNE_ANTWORT: [u16; 1] = [uuid::CLICK_SCHREIBEN];
const CLICK: [u16; 2] = [uuid::DIENST_CLICK, uuid::DIENST_CLICK_2];
/// Welche der gefundenen Dienste die Plattform öffnen soll.
pub fn zu_oeffnen(da: &[u16]) -> Vec<&'static Dienst> {
    let mut v: Vec<&Dienst> = vec![];
    for d in DIENSTE.iter().filter(|d| da.contains(&d.nr)) {
        if !(d.allein && !v.is_empty()) && (d.nur_mit.is_empty() || v.iter().any(|x| d.nur_mit.contains(&x.nr))) {
            v.push(d);
        }
    }
    v
}
pub const DIENSTE: [Dienst; 11] = [
    Dienst { nr: uuid::DIENST_FTMS, lesen: &[uuid::FTMS_FEATURE, uuid::LEISTUNGSBEREICH, uuid::WIDERSTANDSBEREICH], hoeren: &[uuid::STEUERPUNKT, uuid::FTMS_STATUS, uuid::INDOOR_BIKE_DATA], schreiben: &[uuid::STEUERPUNKT], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_LEISTUNG, lesen: &[], hoeren: &[uuid::LEISTUNGSMESSUNG, uuid::WAHOO_STEUERUNG], schreiben: &[uuid::WAHOO_STEUERUNG], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_CSC, lesen: &[], hoeren: &[uuid::CSC_MESSUNG], schreiben: &[], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_PULS, lesen: &[], hoeren: &[uuid::PULSMESSUNG], schreiben: &[], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_TACX, lesen: &[], hoeren: &[uuid::TACX_LESEN], schreiben: &[uuid::TACX_SCHREIBEN], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_CORE, lesen: &[uuid::CORE_TEMPERATUR], hoeren: &[uuid::CORE_TEMPERATUR], schreiben: &[], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_TASTEN, lesen: &[], hoeren: &[uuid::TASTEN], schreiben: &[], allein: false, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_CLICK_2, lesen: &[], hoeren: &[uuid::CLICK_ANTWORT, uuid::CLICK_MELDUNG], schreiben: &[uuid::CLICK_SCHREIBEN], allein: true, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_CLICK, lesen: &[], hoeren: &[uuid::CLICK_ANTWORT, uuid::CLICK_MELDUNG], schreiben: &[uuid::CLICK_SCHREIBEN], allein: true, nur_mit: &[] },
    Dienst { nr: uuid::DIENST_BATTERIE, lesen: &[uuid::BATTERIESTAND], hoeren: &[], schreiben: &[], nur_mit: &CLICK, allein: false },
    Dienst { nr: uuid::DIENST_GERAETEINFO, lesen: &[uuid::SERIENNUMMER], hoeren: &[], schreiben: &[], nur_mit: &CLICK, allein: false },
];

struct Leser<'a>(&'a [u8]);
impl Leser<'_> {
    fn u8(&mut self) -> Option<u8> {
        let (&a, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(a)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.u8()?, self.u8()?]))
    }
    fn i16(&mut self) -> Option<i16> {
        self.u16().map(|w| w as i16)
    }
    fn u24(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes([self.u8()?, self.u8()?, self.u8()?, 0]))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(self.u16()? as u32 | (self.u16()? as u32) << 16)
    }
    fn weiter(&mut self, n: usize) -> Option<()> {
        self.0 = self.0.get(n..)?;
        Some(())
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct RadDaten {
    pub tempo_kmh: Option<f64>,
    pub trittfrequenz: Option<f64>,
    pub leistung: Option<i16>,
    pub puls: Option<u8>,
}

/// Indoor Bike Data (GSS 3.139). Bit 0 „More Data“ bedeutet umgekehrt: 0 = Tempo vorhanden.
pub fn indoor_bike_data(b: &[u8]) -> Option<RadDaten> {
    let mut l = Leser(b);
    let f = l.u16()?;
    let hat = |bit: u16| f & (1 << bit) != 0;
    let mut d = RadDaten::default();
    if !hat(0) {
        d.tempo_kmh = Some(l.u16()? as f64 / 100.0);
    }
    if hat(1) {
        l.u16()?;
    }
    if hat(2) {
        d.trittfrequenz = Some(l.u16()? as f64 / 2.0);
    }
    if hat(3) {
        l.u16()?;
    }
    if hat(4) {
        l.u24()?;
    }
    if hat(5) {
        l.u8()?;
    }
    if hat(6) {
        d.leistung = Some(l.i16()?);
    }
    if hat(7) {
        l.u16()?;
    }
    if hat(8) {
        l.weiter(5)?;
    }
    if hat(9) {
        d.puls = Some(l.u8()?).filter(|p| *p > 0);
    }
    Some(d)
}

/// Umdrehungszähler mit Zeitpunkt des letzten Ereignisses; beide laufen über.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zaehler {
    pub umdrehungen: u32,
    pub zeit: u16,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Leistungsmessung {
    pub leistung: i16,
    /// Rad: Zeit in 1/2048 s.
    pub rad: Option<Zaehler>,
    /// Kurbel: Zeit in 1/1024 s.
    pub kurbel: Option<Zaehler>,
}

/// Cycling Power Measurement (GSS 3.75).
pub fn leistungsmessung(b: &[u8]) -> Option<Leistungsmessung> {
    let mut l = Leser(b);
    let f = l.u16()?;
    let mut m = Leistungsmessung { leistung: l.i16()?, ..Default::default() };
    if f & 1 != 0 {
        l.u8()?;
    }
    if f & 1 << 2 != 0 {
        l.u16()?;
    }
    if f & 1 << 4 != 0 {
        m.rad = Some(Zaehler { umdrehungen: l.u32()?, zeit: l.u16()? });
    }
    if f & 1 << 5 != 0 {
        m.kurbel = Some(Zaehler { umdrehungen: l.u16()? as u32, zeit: l.u16()? });
    }
    Some(m)
}

/// CSC Measurement (GSS 3.71): (Rad, Kurbel), beide Zeiten in 1/1024 s.
pub fn csc_messung(b: &[u8]) -> Option<(Option<Zaehler>, Option<Zaehler>)> {
    let mut l = Leser(b);
    let f = l.u8()?;
    let rad = if f & 1 != 0 { Some(Zaehler { umdrehungen: l.u32()?, zeit: l.u16()? }) } else { None };
    let kurbel = if f & 2 != 0 { Some(Zaehler { umdrehungen: l.u16()? as u32, zeit: l.u16()? }) } else { None };
    Some((rad, kurbel))
}

/// RR-Intervalle in Millisekunden aus Heart Rate Measurement, das älteste zuerst (Einheit 1/1024 s).
pub fn rr_intervalle(b: &[u8]) -> Vec<u16> {
    let Some(f) = b.first().filter(|f| *f & 1 << 4 != 0) else { return vec![] };
    let ab = 2 + (f & 1) as usize + if f & 1 << 3 != 0 { 2 } else { 0 };
    b.get(ab..).unwrap_or_default().chunks_exact(2).map(|p| ((u16::from_le_bytes([p[0], p[1]]) as u32 * 1000 + 512) / 1024) as u16).filter(|r| *r > 0).collect()
}

/// Heart Rate Measurement (GSS 3.126). 0 oder „kein Hautkontakt“ gilt als kein Wert.
pub fn pulsmessung(b: &[u8]) -> Option<Option<u16>> {
    let mut l = Leser(b);
    let f = l.u8()?;
    let puls = if f & 1 != 0 { l.u16()? } else { l.u8()? as u16 };
    let kontakt_fehlt = f & 0b100 != 0 && f & 0b010 == 0;
    Some((puls > 0 && !kontakt_fehlt).then_some(puls))
}

/// Unterstützte Zielvorgaben aus Fitness Machine Feature (FTMS 4.3.1.2).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Faehigkeiten {
    pub widerstand: bool,
    pub leistung: bool,
    pub simulation: bool,
}
pub fn ftms_feature(b: &[u8]) -> Option<Faehigkeiten> {
    let mut l = Leser(b);
    l.u32()?;
    let z = l.u32()?;
    Some(Faehigkeiten { widerstand: z & 1 << 2 != 0, leistung: z & 1 << 3 != 0, simulation: z & 1 << 13 != 0 })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bereich {
    pub min: i16,
    pub max: i16,
    pub schritt: u16,
}
impl Bereich {
    fn neu(min: i16, max: i16, schritt: u16) -> Option<Self> {
        (min <= max).then_some(Bereich { min, max, schritt: schritt.max(1) })
    }
    /// Nächster zulässiger Wert; verlässt den Bereich nie.
    pub fn begrenze(&self, w: f64) -> i16 {
        let (min, max, s) = (self.min as f64, self.max as f64, self.schritt as f64);
        if !w.is_finite() {
            return self.min;
        }
        let stufen_max = ((max - min) / s).floor();
        let stufe = ((w - min) / s).round().clamp(0.0, stufen_max);
        (min + stufe * s) as i16
    }
}

/// Supported Power Range (GSS 3.230): min, max (sint16), Schritt (uint16) in Watt.
pub fn leistungsbereich(b: &[u8]) -> Option<Bereich> {
    let mut l = Leser(b);
    Bereich::neu(l.i16()?, l.i16()?, l.u16()?)
}

/// Supported Resistance Level Range in Rohstufen.
/// Aktuelles GSS: drei uint8. Ältere Trainer senden drei 16-Bit-Werte; die Länge unterscheidet sie.
/// Der Steuerbefehl überträgt nur einen uint8, deshalb endet der Bereich bei 255.
pub fn widerstandsbereich(b: &[u8]) -> Option<Bereich> {
    let mut l = Leser(b);
    let (min, max, s) = if b.len() >= 6 {
        (l.i16()?, l.i16()?, l.u16()?)
    } else {
        (l.u8()? as i16, l.u8()? as i16, l.u8()? as u16)
    };
    Bereich::neu(min.clamp(0, 255), max.clamp(0, 255), s)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Steuerbefehl {
    SteuerungAnfordern,
    Zuruecksetzen,
    Widerstand(u8),
    Zielleistung(i16),
    StartenOderFortsetzen,
    /// Steigung in Hundertstel Prozent.
    Steigung(i16),
    /// Nur Tacx und Wahoo: Gewicht des Fahrers in 0,01 kg.
    Fahrer(u16),
    /// Nur Tacx und Wahoo: Luftwiderstand, windstill.
    Luft,
}

/// Rollwiderstand 0,0040 und Luftwiderstand 0,51 kg/m: übliche Werte für ein Rennrad.
const CRR: u8 = 40;
const CW: u8 = 51;

impl Steuerbefehl {
    pub fn op(&self) -> u8 {
        match self {
            Self::SteuerungAnfordern => 0x00,
            Self::Zuruecksetzen => 0x01,
            Self::Widerstand(_) => 0x04,
            Self::Zielleistung(_) => 0x05,
            Self::StartenOderFortsetzen => 0x07,
            // `Fahrer` und `Luft` stecken bei FTMS schon in der Steigung und werden dort nie gesendet.
            Self::Steigung(_) | Self::Fahrer(_) | Self::Luft => 0x11,
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        let mut v = vec![self.op()];
        match self {
            Self::Widerstand(w) => v.push(*w),
            Self::Zielleistung(w) => v.extend(w.to_le_bytes()),
            Self::Steigung(s) => {
                v.extend(0i16.to_le_bytes()); // Wind
                v.extend(s.to_le_bytes());
                v.extend([CRR, CW]);
            }
            _ => {}
        }
        v
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ergebnis {
    Erfolg,
    NichtUnterstuetzt,
    UngueltigerWert,
    Fehlgeschlagen,
    KeineSteuerung,
}
/// Antwort des Steuerpunkts: (beantworteter Op-Code, Ergebnis), FTMS 4.16.2.22.
pub fn steuerantwort(b: &[u8]) -> Option<(u8, Ergebnis)> {
    let mut l = Leser(b);
    if l.u8()? != 0x80 {
        return None;
    }
    let op = l.u8()?;
    Some((op, match l.u8()? {
        1 => Ergebnis::Erfolg,
        2 => Ergebnis::NichtUnterstuetzt,
        3 => Ergebnis::UngueltigerWert,
        5 => Ergebnis::KeineSteuerung,
        _ => Ergebnis::Fehlgeschlagen,
    }))
}
/// Fitness Machine Status 0xFF: Steuerung entzogen.
pub fn steuerung_verloren(b: &[u8]) -> bool {
    b.first() == Some(&0xFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rad_daten_mit_ueberlaenge() {
        // Flags 0x0044: Trittfrequenz und Leistung; 30,00 km/h, 90/min, 250 W, dahinter 10 fremde Bytes
        let mut b = vec![0x44, 0x00, 0xB8, 0x0B, 180, 0, 0xFA, 0x00];
        b.extend([0xAA; 10]);
        let d = indoor_bike_data(&b).unwrap();
        assert_eq!(d, RadDaten { tempo_kmh: Some(30.0), trittfrequenz: Some(90.0), leistung: Some(250), puls: None });
    }
    #[test]
    fn rad_daten_alle_felder() {
        let mut b = vec![0xFE, 0x03, 0x10, 0x27, 1, 1, 160, 0, 1, 1, 9, 9, 9, 7, 0x9C, 0xFF, 1, 1, 1, 1, 1, 1, 1, 140];
        let d = indoor_bike_data(&b).unwrap();
        assert_eq!(d, RadDaten { tempo_kmh: Some(100.0), trittfrequenz: Some(80.0), leistung: Some(-100), puls: Some(140) });
        b.pop();
        assert_eq!(indoor_bike_data(&b), None, "abgeschnittenes Paket");
        assert_eq!(indoor_bike_data(&[1, 0]).unwrap(), RadDaten::default(), "More Data: kein Tempo");
    }
    #[test]
    fn leistung_mit_allen_vorfeldern() {
        let b = [0x35, 0x00, 0x2C, 0x01, 100, 5, 0, 1, 0, 0, 0, 0, 8, 0xFF, 0xFF, 0x00, 0x04];
        let m = leistungsmessung(&b).unwrap();
        assert_eq!(m.leistung, 300);
        assert_eq!(m.rad, Some(Zaehler { umdrehungen: 1, zeit: 2048 }));
        assert_eq!(m.kurbel, Some(Zaehler { umdrehungen: 65535, zeit: 1024 }));
    }
    #[test]
    fn puls_formate() {
        assert_eq!(pulsmessung(&[0, 62]), Some(Some(62)));
        assert_eq!(pulsmessung(&[0x11, 0x2C, 0x01, 0, 4]), Some(Some(300)));
        assert_eq!(pulsmessung(&[0b100, 62]), Some(None), "Gurt ohne Hautkontakt");
        assert_eq!(pulsmessung(&[0b110, 62]), Some(Some(62)));
        assert_eq!(pulsmessung(&[0]), None);
        assert_eq!(rr_intervalle(&[0x10, 60, 0, 4, 0, 2]), [1000, 500]);
        assert_eq!(rr_intervalle(&[0x19, 60, 0, 9, 9, 0, 4, 7]), [1000], "breiter Puls, Energie davor, halber Wert dahinter");
        assert!(rr_intervalle(&[0, 60, 0, 4]).is_empty() && rr_intervalle(&[0x10]).is_empty());
    }
    #[test]
    fn bereiche() {
        let b = leistungsbereich(&[50, 0, 0x58, 0x02, 1, 0]).unwrap();
        assert_eq!((b.min, b.max), (50, 600));
        for (w, soll) in [(-5.0, 50), (49.9, 50), (123.4, 123), (9999.0, 600), (f64::NAN, 50), (f64::INFINITY, 50)] {
            assert_eq!(b.begrenze(w), soll);
        }
        let grob = Bereich { min: 0, max: 104, schritt: 10 };
        assert_eq!(grob.begrenze(104.0), 100, "nur erreichbare Stufen");
        assert_eq!(leistungsbereich(&[10, 0, 5, 0, 1, 0]), None, "verdrehter Bereich");
        assert_eq!(widerstandsbereich(&[0, 100, 1]).unwrap().max, 100);
        assert_eq!(widerstandsbereich(&[0, 0, 0xE8, 3, 1, 0]).unwrap().max, 255);
    }
    #[test]
    fn befehle() {
        assert_eq!(Steuerbefehl::Zielleistung(250).bytes(), [5, 0xFA, 0]);
        assert_eq!(Steuerbefehl::Steigung(-150).bytes(), [0x11, 0, 0, 0x6A, 0xFF, 40, 51]);
        assert_eq!(steuerantwort(&[0x80, 5, 1]), Some((5, Ergebnis::Erfolg)));
        assert_eq!(steuerantwort(&[0x80, 5]), None);
        assert_eq!(ftms_feature(&[0, 0, 0, 0, 0x0C, 0x20, 0, 0]).unwrap(), Faehigkeiten { widerstand: true, leistung: true, simulation: true });
    }
}
