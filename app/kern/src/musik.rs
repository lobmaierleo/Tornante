//! Was auf diesem Rechner gerade spielt, egal in welcher App, und die Befehle dafür.
//! Rechnet mit der Uhrzeit statt mit der Fahrzeit, denn Musik läuft auch in der beschleunigten Demo normal schnell.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Nach einem Befehl braucht der Spieler einen Moment, bis der neue Titel dasteht.
const NACHFRAGE_MS: f64 = 400.0;
/// So lange gilt nach dem Umschalten, was gewünscht war. Manche Spieler melden noch kurz den alten Stand,
/// und der Knopf spränge sonst auf die zwei Striche zurück.
const UMSCHALTEN_MS: f64 = 3000.0;
/// So lange bleibt der Player nach dem Anhalten stehen, damit man gleich wieder fortsetzen kann.
const NACHLAUF_MS: f64 = 30_000.0;
/// Bilder nur aus der App selbst oder von Spotifys eigenen Servern.
/// Muss zur `csp` in `mac/tauri.conf.json` und `mac/tauri.windows.conf.json` passen.
const BILDER: [&str; 2] = ["i.scdn.co", ".spotifycdn.com"];
const EIGENE: [&str; 2] = ["huelle://localhost/", "http://huelle.localhost/"];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "was", rename_all = "snake_case")]
pub enum Befehl {
    /// Nur nachsehen.
    Stand,
    Umschalten,
    Naechster,
    Voriger,
    /// Die des Geräts, wie mit den Tasten der Tastatur.
    Lautstaerke { prozent: u8 },
}
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wunsch {
    Umschalten,
    Naechster,
    Voriger,
    Lauter,
    Leiser,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lage {
    /// Das System gibt keine Auskunft.
    Fehlt,
    /// Nirgends ist etwas zum Abspielen offen.
    Leer,
    Pause,
    Laeuft,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Titel {
    pub name: String,
    pub interpret: String,
    pub bild: Option<String>,
    pub dauer_s: f64,
}
/// Antwort der Plattform. Auf jeden Befehl folgt genau eine.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Stand {
    pub lage: Lage,
    #[serde(default)]
    pub titel: Option<Titel>,
    #[serde(default)]
    pub position_s: f64,
    /// Null, wenn sie sich nicht stellen lässt, etwa bei manchen Bildschirmen.
    #[serde(default)]
    pub lautstaerke: Option<u8>,
    /// Die App, in der es spielt.
    #[serde(default)]
    pub app: Option<String>,
    /// Gibt es einen nächsten oder vorigen Titel? Ein einzelnes Video hat keinen.
    #[serde(default)]
    pub vor: bool,
    #[serde(default)]
    pub zurueck: bool,
}

#[derive(Debug, Default)]
pub struct Musik {
    stand: Option<Stand>,
    seit: f64,
    /// Befehle, deren Antwort noch aussteht.
    unterwegs: u32,
    naechste_frage: f64,
    /// Zuletzt ging ein Befehl hinaus, dessen Folge sich erst gleich zeigt.
    befohlen: bool,
    /// Lage nach dem Umschalten und bis wann auf ihre Bestätigung gewartet wird.
    erwartet: Option<(Lage, f64)>,
    /// Bis dahin bleibt der Player auch bei angehaltener Musik zu sehen.
    sichtbar_bis: f64,
}
impl Musik {
    pub fn takt(&mut self, jetzt: f64) -> Option<Befehl> {
        if self.unterwegs > 0 || jetzt < self.naechste_frage {
            return None;
        }
        self.unterwegs = 1;
        Some(Befehl::Stand)
    }
    pub fn bedienbar(&self) -> bool {
        self.stand.as_ref().is_some_and(|s| s.lage != Lage::Fehlt)
    }
    pub fn lautstaerke_stellbar(&self) -> bool {
        self.stand.as_ref().is_some_and(|s| s.lage != Lage::Fehlt && s.lautstaerke.is_some())
    }
    pub fn wuensche(&mut self, w: Wunsch, jetzt: f64) -> Option<Befehl> {
        let position = self.position(jetzt);
        let s = self.stand.as_mut()?;
        let b = match (s.lage, w) {
            // Ohne Spieler würde das System von sich aus einen öffnen.
            (Lage::Fehlt, _) | (Lage::Leer, Wunsch::Umschalten | Wunsch::Naechster | Wunsch::Voriger) => return None,
            // Sofort zeigen, nicht erst nach der Antwort.
            (l, Wunsch::Umschalten) => {
                s.position_s = position;
                self.seit = jetzt;
                s.lage = match l {
                    Lage::Laeuft => Lage::Pause,
                    Lage::Pause => Lage::Laeuft,
                    _ => l,
                };
                self.erwartet = Some((s.lage, jetzt + UMSCHALTEN_MS));
                Befehl::Umschalten
            }
            (_, Wunsch::Naechster) => s.vor.then_some(Befehl::Naechster)?,
            (_, Wunsch::Voriger) => s.zurueck.then_some(Befehl::Voriger)?,
            // Runde Zehner: Das System meldet oft 1 % weniger als eingestellt, die Stufen sollen trotzdem gleich bleiben.
            (_, Wunsch::Lauter | Wunsch::Leiser) => {
                let stufe = (s.lautstaerke? as i32 + 5) / 10 + if w == Wunsch::Lauter { 1 } else { -1 };
                let prozent = (stufe * 10).clamp(0, 100) as u8;
                s.lautstaerke = Some(prozent);
                Befehl::Lautstaerke { prozent }
            }
        };
        self.unterwegs += 1;
        self.befohlen = true;
        self.sichtbar_bis = jetzt + NACHLAUF_MS;
        Some(b)
    }
    /// Nimmt eine Antwort an. `true`, wenn sich mehr geändert hat als die Position.
    pub fn antwort(&mut self, mut neu: Stand, jetzt: f64) -> bool {
        self.unterwegs = self.unterwegs.saturating_sub(1);
        // Dahinter steht noch ein Befehl an: Diese Antwort ist schon überholt.
        if self.unterwegs > 0 {
            return false;
        }
        match self.erwartet {
            Some((lage, bis)) if jetzt < bis && neu.lage != lage && matches!(neu.lage, Lage::Laeuft | Lage::Pause) => {
                neu.lage = lage;
                self.befohlen = true;
            }
            _ => self.erwartet = None,
        }
        if let Some(t) = &mut neu.titel {
            t.bild = t.bild.take().filter(|b| erlaubt(b));
            // Webseiten nennen oft keinen Interpreten, manche nicht einmal einen Titel. Dann sagt die App, was läuft.
            for t in [&mut t.name, &mut t.interpret] {
                if t.is_empty() {
                    *t = neu.app.clone().unwrap_or_default();
                }
            }
            if t.interpret == t.name {
                t.interpret.clear();
            }
        }
        let anders = self.stand.as_ref().is_none_or(|s| s.lage != neu.lage || s.titel != neu.titel || (s.vor, s.zurueck) != (neu.vor, neu.zurueck));
        let warte = match neu.lage {
            _ if std::mem::take(&mut self.befohlen) => NACHFRAGE_MS,
            Lage::Fehlt => 3000.0,
            _ => 1000.0,
        };
        self.naechste_frage = jetzt + warte;
        if neu.lage == Lage::Laeuft || self.stand.as_ref().is_some_and(|s| s.lage == Lage::Laeuft) {
            self.sichtbar_bis = jetzt + NACHLAUF_MS;
        }
        self.stand = Some(neu);
        self.seit = jetzt;
        anders
    }
    fn position(&self, jetzt: f64) -> f64 {
        let Some(s) = &self.stand else { return 0.0 };
        let lief = if s.lage == Lage::Laeuft { ((jetzt - self.seit) / 1000.0).max(0.0) } else { 0.0 };
        (s.position_s + lief).clamp(0.0, s.titel.as_ref().map_or(0.0, |t| t.dauer_s.max(0.0)))
    }

    /// Der Player erscheint nur, solange etwas läuft, und kurz danach.
    fn sichtbar(&self, jetzt: f64) -> bool {
        self.stand.as_ref().is_some_and(|s| match s.lage {
            Lage::Laeuft => true,
            Lage::Pause => jetzt < self.sichtbar_bis,
            Lage::Leer | Lage::Fehlt => false,
        })
    }

    pub fn ansicht(&self, jetzt: f64) -> Value {
        let s = self.stand.as_ref();
        json!({
            "sichtbar": self.sichtbar(jetzt),
            "lage": s.map(|s| s.lage),
            "titel": s.and_then(|s| s.titel.as_ref()),
            "position_s": self.position(jetzt),
            "lautstaerke": s.and_then(|s| s.lautstaerke),
            "vor": s.is_some_and(|s| s.vor),
            "zurueck": s.is_some_and(|s| s.zurueck),
        })
    }
}
fn erlaubt(bild: &str) -> bool {
    if EIGENE.iter().any(|e| bild.starts_with(e)) {
        return true;
    }
    let Some(rest) = bild.strip_prefix("https://") else { return false };
    let server = rest.split('/').next().unwrap_or_default();
    BILDER.iter().any(|b| if b.starts_with('.') { server.ends_with(b) } else { server == *b })
}

/// Spielt für die Demo Musik, mit erfundenen Titeln.
#[derive(Debug)]
pub struct Nachbau {
    nr: usize,
    laeuft: bool,
    position_s: f64,
    seit: Option<f64>,
    lautstaerke: u8,
}
impl Default for Nachbau {
    fn default() -> Self {
        Nachbau { nr: 0, laeuft: true, position_s: 48.0, seit: None, lautstaerke: 60 }
    }
}
impl Nachbau {
    const TITEL: [(&'static str, &'static str, f64); 3] = [("Kehre um Kehre", "Die Passhöhe", 214.0), ("Rückenwind", "Talfahrt", 187.0), ("Letzter Kilometer vor dem Gipfel", "Nordrampe", 251.0)];
    pub fn wirke(&mut self, b: Befehl, jetzt: f64) -> Stand {
        if let Some(seit) = self.seit.replace(jetzt).filter(|_| self.laeuft) {
            self.position_s += ((jetzt - seit) / 1000.0).max(0.0);
        }
        let n = Self::TITEL.len();
        if self.position_s >= Self::TITEL[self.nr].2 {
            (self.nr, self.position_s) = ((self.nr + 1) % n, 0.0);
        }
        match b {
            Befehl::Umschalten => self.laeuft = !self.laeuft,
            Befehl::Naechster => (self.nr, self.position_s) = ((self.nr + 1) % n, 0.0),
            Befehl::Voriger => (self.nr, self.position_s) = ((self.nr + n - 1) % n, 0.0),
            Befehl::Lautstaerke { prozent } => self.lautstaerke = prozent,
            Befehl::Stand => {}
        }
        let (name, interpret, dauer_s) = Self::TITEL[self.nr];
        Stand { lage: if self.laeuft { Lage::Laeuft } else { Lage::Pause }, titel: Some(Titel { name: name.into(), interpret: interpret.into(), bild: None, dauer_s }), position_s: self.position_s, lautstaerke: Some(self.lautstaerke), app: None, vor: true, zurueck: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stand(lage: Lage, lautstaerke: u8) -> Stand {
        Stand { lage, titel: Some(Titel { name: "T".into(), interpret: "I".into(), bild: None, dauer_s: 100.0 }), position_s: 10.0, lautstaerke: Some(lautstaerke), app: Some("Browser".into()), vor: true, zurueck: false }
    }
    #[test]
    fn ueberholte_antwort_zaehlt_nicht() {
        let mut m = Musik::default();
        assert_eq!(m.takt(0.0), Some(Befehl::Stand));
        assert_eq!(m.takt(5000.0), None, "nie zwei Fragen zugleich");
        assert!(m.antwort(stand(Lage::Laeuft, 49), 0.0));
        // Das System meldet 49 statt 50; die nächste Stufe ist trotzdem 60.
        m.takt(1000.0);
        assert_eq!(m.wuensche(Wunsch::Lauter, 1000.0), Some(Befehl::Lautstaerke { prozent: 60 }));
        assert!(!m.antwort(stand(Lage::Laeuft, 49), 1000.0), "Antwort von vor dem Befehl");
        assert_eq!(m.ansicht(1000.0)["lautstaerke"], 60);
        m.antwort(stand(Lage::Laeuft, 59), 1100.0);
        assert_eq!(m.wuensche(Wunsch::Leiser, 1100.0), Some(Befehl::Lautstaerke { prozent: 50 }));
    }
    #[test]
    fn position_und_umschalten() {
        let mut m = Musik::default();
        assert_eq!(m.wuensche(Wunsch::Umschalten, 0.0), None, "Stand noch unbekannt");
        m.antwort(stand(Lage::Laeuft, 50), 0.0);
        assert_eq!(m.ansicht(2000.0)["position_s"], 12.0);
        assert_eq!(m.ansicht(1e9)["position_s"], 100.0);
        m.wuensche(Wunsch::Umschalten, 2000.0);
        assert_eq!((&m.ansicht(9000.0)["position_s"], &m.ansicht(0.0)["lage"]), (&json!(12.0), &json!("pause")));
    }
    #[test]
    fn umschalten_springt_nicht_zurueck() {
        let lage = |m: &Musik, t: f64| m.ansicht(t)["lage"].clone();
        for (vorher, nachher, wort, altes) in [(Lage::Laeuft, Lage::Pause, "pause", "laeuft"), (Lage::Pause, Lage::Laeuft, "laeuft", "pause")] {
            let mut m = Musik::default();
            m.antwort(stand(vorher, 50), 0.0);
            m.wuensche(Wunsch::Umschalten, 1000.0);
            // Der Spieler meldet erst noch den alten Stand; es wird bald wieder gefragt.
            m.antwort(stand(vorher, 50), 1050.0);
            assert_eq!(lage(&m, 1050.0), wort);
            assert_eq!(m.takt(1450.0), Some(Befehl::Stand));
            m.antwort(stand(nachher, 50), 1450.0);
            // Bestätigt: Ab jetzt zählt wieder jede Meldung, auch wenn jemand im Spieler selbst umschaltet.
            m.antwort(stand(vorher, 50), 2000.0);
            assert_eq!(lage(&m, 2000.0), altes);
            // Führt der Spieler den Befehl nicht aus, zeigt der Knopf nach der Frist die Wahrheit.
            m.wuensche(Wunsch::Umschalten, 5000.0);
            m.antwort(stand(vorher, 50), 7999.0);
            assert_eq!(lage(&m, 7999.0), wort);
            m.antwort(stand(vorher, 50), 8000.0);
            assert_eq!(lage(&m, 8000.0), altes);
        }
        // Spieler geschlossen: sofort zeigen.
        let mut m = Musik::default();
        m.antwort(stand(Lage::Laeuft, 50), 0.0);
        m.wuensche(Wunsch::Umschalten, 0.0);
        m.antwort(Stand { titel: None, ..stand(Lage::Leer, 50) }, 10.0);
        assert_eq!(lage(&m, 10.0), "leer");
    }
    #[test]
    fn nur_zu_sehen_wenn_etwas_laeuft() {
        let sichtbar = |m: &Musik, t: f64| m.ansicht(t)["sichtbar"] == json!(true);
        let mut m = Musik::default();
        assert!(!sichtbar(&m, 0.0), "noch keine Antwort");
        // Seit Stunden angehaltene Musik zählt nicht.
        m.antwort(stand(Lage::Pause, 50), 0.0);
        assert!(!sichtbar(&m, 0.0));
        m.antwort(stand(Lage::Laeuft, 50), 1000.0);
        assert!(sichtbar(&m, 1000.0) && sichtbar(&m, 1e6));
        // Angehalten: Der Knopf zum Fortsetzen bleibt noch kurz, egal wo angehalten wurde.
        m.antwort(stand(Lage::Pause, 50), 2000.0);
        assert!(sichtbar(&m, 31_000.0) && !sichtbar(&m, 32_000.0));
        // Fortsetzen geht auch, wenn er schon weg ist, etwa mit dem Click.
        assert_eq!(m.wuensche(Wunsch::Umschalten, 60_000.0), Some(Befehl::Umschalten));
        assert!(sichtbar(&m, 60_000.0));
        m.wuensche(Wunsch::Umschalten, 70_000.0);
        assert!(sichtbar(&m, 99_000.0) && !sichtbar(&m, 100_000.0));
        // Wer den Player gerade bedient, dem verschwindet er nicht unter der Hand.
        m.wuensche(Wunsch::Lauter, 99_000.0);
        assert!(sichtbar(&m, 128_000.0) && !sichtbar(&m, 129_000.0));
        // Spieler geschlossen oder keine Auskunft: sofort weg.
        for lage in [Lage::Leer, Lage::Fehlt] {
            let mut m = Musik::default();
            m.antwort(stand(Lage::Laeuft, 50), 0.0);
            m.antwort(Stand { titel: None, ..stand(lage, 50) }, 1000.0);
            assert!(!sichtbar(&m, 1000.0));
        }
    }
    #[test]
    fn nur_was_der_spieler_kann() {
        let mut m = Musik::default();
        m.antwort(stand(Lage::Laeuft, 50), 0.0);
        assert_eq!((m.wuensche(Wunsch::Voriger, 0.0), m.wuensche(Wunsch::Naechster, 0.0)), (None, Some(Befehl::Naechster)));
        // Nichts offen: Nur die Lautstärke des Geräts lässt sich stellen.
        let mut m = Musik::default();
        m.antwort(Stand { titel: None, ..stand(Lage::Leer, 50) }, 0.0);
        assert_eq!((m.wuensche(Wunsch::Umschalten, 0.0), m.wuensche(Wunsch::Lauter, 0.0)), (None, Some(Befehl::Lautstaerke { prozent: 60 })));
        let mut m = Musik::default();
        m.antwort(Stand { lautstaerke: None, ..stand(Lage::Laeuft, 0) }, 0.0);
        assert_eq!(m.wuensche(Wunsch::Lauter, 0.0), None);
        m.antwort(Stand { titel: None, ..stand(Lage::Fehlt, 0) }, 0.0);
        assert!(!m.bedienbar() && m.wuensche(Wunsch::Umschalten, 0.0).is_none());
    }
    #[test]
    fn ohne_angaben_steht_die_app_da() {
        let mut m = Musik::default();
        let mut s = stand(Lage::Laeuft, 50);
        s.titel.as_mut().unwrap().interpret.clear();
        m.antwort(s.clone(), 0.0);
        assert_eq!((&m.ansicht(0.0)["titel"]["name"], &m.ansicht(0.0)["titel"]["interpret"]), (&json!("T"), &json!("Browser")));
        s.titel.as_mut().unwrap().name.clear();
        m.antwort(s, 0.0);
        assert_eq!((&m.ansicht(0.0)["titel"]["name"], &m.ansicht(0.0)["titel"]["interpret"]), (&json!("Browser"), &json!("")));
    }
    #[test]
    fn nur_erlaubte_bilder() {
        assert!(erlaubt("https://i.scdn.co/image/ab67") && erlaubt("https://image-cdn-ak.spotifycdn.com/image/ab"));
        assert!(erlaubt("huelle://localhost/3") && erlaubt("http://huelle.localhost/3") && !erlaubt("http://huelle.localhost.example.com/3"));
        assert!(!erlaubt("http://i.scdn.co/image/ab") && !erlaubt("https://i.scdn.co.example.com/x") && !erlaubt("https://example.com/i.scdn.co"));
    }
}
