//! Komplette Einheiten über die JSON-Schnittstelle, mit simulierten Geräten und nachgebautem Speicher.

use kern::app::App;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const UNIX: f64 = 1_798_300_000_000.0;

#[derive(Default)]
struct Stand {
    app: App,
    ms: f64,
    speicher: BTreeMap<(String, String), String>,
    toene: Vec<String>,
    wirkungen: Vec<Value>,
}
impl Stand {
    fn neu() -> Self {
        let mut s = Stand::default();
        s.starte();
        s
    }
    fn starte(&mut self) {
        self.app = App::default();
        let e: Vec<_> = self.speicher.iter().map(|((t, s), w)| json!([t, s, w])).collect();
        self.ok(json!({ "art": "start", "bluetooth": true, "zone_min": 60, "eintraege": e }));
    }
    fn roh(&mut self, e: Value) -> Value {
        let r: Value = serde_json::from_str(&self.app.aufruf(&e.to_string(), self.ms, UNIX + self.ms)).unwrap();
        for w in r["wirkungen"].as_array().unwrap() {
            match w["art"].as_str().unwrap() {
                "speichere" => {
                    for x in w["eintraege"].as_array().unwrap() {
                        let k = (x[0].as_str().unwrap().to_string(), x[1].as_str().unwrap().to_string());
                        match x[2].as_str() {
                            Some(v) => self.speicher.insert(k, v.into()),
                            None => self.speicher.remove(&k),
                        };
                    }
                }
                "ton" => self.toene.push(w["ton"].as_str().unwrap().into()),
                _ => self.wirkungen.push(w.clone()),
            }
        }
        r
    }
    fn ok(&mut self, e: Value) -> Value {
        let r = self.roh(e.clone());
        assert_eq!(r["fehler"], Value::Null, "{e}");
        r
    }
    fn tu(&mut self, art: &str) -> Value {
        self.ok(json!({ "art": art }))
    }
    /// Lässt Zeit vergehen und liefert die letzte Ansicht.
    fn warte(&mut self, s: f64) -> Value {
        let mut r = Value::Null;
        for _ in 0..(s * 4.0) as u32 {
            self.ms += 250.0;
            r = self.tu("takt");
        }
        r["ansicht"].clone()
    }
    fn stuecke(&self, id: &str) -> Vec<String> {
        self.speicher.iter().filter(|((t, s), _)| t == "punkte" && s.starts_with(&format!("{id}/"))).map(|(_, w)| w.clone()).collect()
    }
    fn mit_id(&mut self, art: &str, id: &str) -> Value {
        let s = self.stuecke(id);
        self.ok(json!({ "art": art, "id": id, "stuecke": s }))["antwort"].clone()
    }
    fn befehle(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.app.simulation().unwrap().protokoll)
    }
}
/// Speicher mit den Beispielen; die App selbst bringt keine Workouts mit.
fn mit_workouts() -> Stand {
    let mut s = Stand::default();
    for w in serde_json::from_str::<Vec<Value>>(include_str!("daten/workouts.json")).unwrap() {
        s.speicher.insert(("workouts".into(), w["id"].as_str().unwrap().into()), w.to_string());
    }
    s.starte();
    s
}
fn demo() -> Stand {
    let mut s = mit_workouts();
    s.ok(json!({ "art": "demo", "an": true }));
    s.warte(3.0);
    s
}
fn los(s: &mut Stand, w: &str) {
    s.ok(json!({ "art": "losfahren", "workout": w }));
}

#[test]
fn ganze_einheit() {
    let mut s = demo();
    assert!(s.befehle().is_empty(), "vor dem Losfahren wird nichts gesteuert");
    los(&mut s, "lockere-beine-20");
    let a = s.warte(30.0);
    let f = &a["fahrt"];
    assert_eq!((f["titel"].as_str().unwrap(), f["zeit_s"].as_f64().unwrap(), f["rest_s"].as_f64().unwrap()), ("Einfahren", 30.0, 210.0));
    assert_eq!(f["steuert"], true);
    assert_eq!(a["quellen"]["leistung"]["aktiv"], "demo:pedale");
    assert_eq!(a["werte"]["trittfrequenz"], 88.0);
    let b = s.befehle();
    assert_eq!(b[..2], [vec![0], vec![7]]);
    assert!(b[2..].iter().all(|b| b[0] == 5));

    // Pause: Widerstand zurück, Zeit steht
    s.tu("pause");
    let a = s.warte(20.0);
    assert_eq!((&a["fahrt"]["pausiert"], a["fahrt"]["zeit_s"].as_f64().unwrap()), (&json!("nutzer"), 30.0));
    assert_eq!(s.befehle(), [vec![5, 50, 0], vec![1]]);
    s.tu("weiter");
    s.warte(10.0);
    assert_eq!(s.befehle()[..2], [vec![0], vec![7]]);

    // Intensität und Überspringen
    s.ok(json!({ "art": "stelle", "stufen": 2 }));
    s.tu("ueberspringen");
    let a = s.warte(20.0);
    assert_eq!(a["fahrt"]["titel"], "Gleichmäßig");
    assert_eq!(a["fahrt"]["ziel_w"], 110.0, "200 W FTP · 50 % · 110 %");
    assert_eq!(a["fahrt"]["abweichung"], "im_ziel");

    // Pulsgurt fällt aus: Fahrt läuft, Wert fehlt, Hinweis steht da, Verbindung kommt wieder
    s.ok(json!({ "art": "demo_ausfall", "geraet": "demo:puls", "sekunden": 12 }));
    let a = s.warte(4.0);
    assert_eq!((&a["werte"]["puls"], &a["fahrt"]["pausiert"]), (&Value::Null, &Value::Null));
    assert!(a["fahrt"]["hinweise"][0].as_str().unwrap().starts_with("Demo-Pulsgurt getrennt"));
    let a = s.warte(20.0);
    assert!(a["werte"]["puls"].is_number() && a["fahrt"]["hinweise"].as_array().unwrap().is_empty());

    // Bis zum Ende: Das Workout ist geschafft, die Fahrt läuft locker und frei weiter.
    s.tu("ueberspringen");
    s.toene.clear();
    let a = s.warte(245.0);
    let f = &a["fahrt"];
    assert_eq!((f["titel"].as_str(), f["workout"].is_null(), &f["pausiert"], f["modus"].as_str()), (Some("Workout geschafft"), true, &Value::Null, Some("erg")));
    assert_eq!(s.toene.last().unwrap(), "ende");
    assert!(f["ziel_w"].as_f64().unwrap() <= 100.0, "höchstens halbe FTP: {}", f["ziel_w"]);
    let a = s.tu("beenden")["ansicht"].clone();
    s.warte(3.0);
    let id = a["zuletzt"].as_str().unwrap().to_string();
    assert_eq!(s.befehle().last().unwrap(), &vec![1], "am Ende zurückgesetzt");
    let w = s.mit_id("auswertung", &id);
    assert_eq!((w["werte"]["dauer_s"].as_u64(), w["werte"]["vergangen_s"].as_u64()), (Some(30 + 10 + 44 + 245), Some(349)));
    assert_eq!(w["runden"].as_array().unwrap().len(), 4);
    assert!(!s.speicher.keys().any(|k| k.0 == "stand"));

    // FIT für die unabhängige Prüfung ablegen
    let fit: Vec<u8> = serde_json::from_value(s.mit_id("fit", &id)["bytes"].clone()).unwrap();
    if let Ok(ziel) = std::env::var("FIT_ZIEL") {
        std::fs::write(ziel, &fit).unwrap();
    }
    assert_eq!(&fit[8..12], b".FIT");

    s.ok(json!({ "art": "verwerfen", "id": id }));
    assert!(!s.speicher.keys().any(|k| k.0 == "punkte" || k.0 == "einheiten"));
}

#[test]
fn trainerabbruch_pausiert_und_wartet_auf_weiter() {
    let mut s = demo();
    los(&mut s, "schwelle-3x10");
    s.warte(60.0);
    s.ok(json!({ "art": "demo_ausfall", "geraet": "demo:trainer", "sekunden": 8 }));
    let a = s.warte(3.0);
    assert_eq!((&a["fahrt"]["pausiert"], a["fahrt"]["zeit_s"].as_f64().unwrap()), (&json!("trainer_getrennt"), 60.0));
    s.befehle();
    let a = s.warte(20.0);
    assert_eq!((&a["fahrt"]["trainer_da"], &a["fahrt"]["pausiert"]), (&json!(true), &json!("trainer_getrennt")));
    assert!(s.befehle().is_empty(), "wieder verbunden, aber noch nicht gesteuert");
    s.tu("weiter");
    let a = s.warte(5.0);
    assert_eq!((&a["fahrt"]["steuert"], a["fahrt"]["zeit_s"].as_f64().unwrap()), (&json!(true), 65.0));
}

#[test]
fn absturz_und_fortsetzen() {
    let mut s = demo();
    los(&mut s, "schwelle-3x10");
    s.warte(125.0);
    s.tu("ueberspringen");
    s.warte(70.5);
    s.ms += 600_000.0;
    s.starte(); // Absturz: neue App, nur der Speicher bleibt
    let a = s.tu("takt")["ansicht"].clone();
    assert_eq!((a["offen"]["name"].as_str(), a["offen"]["dauer_s"].as_u64()), (Some("Schwelle 3 × 10"), Some(195)));
    assert_ne!(s.roh(json!({ "art": "frei_fahren" }))["fehler"], Value::Null);
    let a = s.tu("fortsetzen")["ansicht"].clone();
    assert_eq!((a["fahrt"]["pausiert"].as_str(), a["fahrt"]["titel"].as_str()), (Some("wiederhergestellt"), Some("Intervall 1 von 3")));
    s.warte(5.0);
    assert!(s.befehle().is_empty());
    s.tu("weiter");
    let a = s.warte(10.0);
    assert_eq!((a["fahrt"]["zeit_s"].as_f64(), a["fahrt"]["rest_s"].as_f64()), (Some(205.0), Some(520.0)));
    let a = s.tu("beenden")["ansicht"].clone();
    let w = s.mit_id("auswertung", a["zuletzt"].as_str().unwrap());
    assert_eq!(w["werte"]["dauer_s"], 205);
    assert!(w["werte"]["vergangen_s"].as_u64().unwrap() > 800);
}

#[test]
fn absturz_und_speichern() {
    let mut s = demo();
    s.tu("frei_fahren");
    s.warte(61.0);
    s.starte();
    s.tu("sichern");
    s.starte();
    let v = s.tu("verlauf")["antwort"].clone();
    assert_eq!((v[0]["werte"]["dauer_s"].as_u64(), v[0]["demo"].as_bool()), (Some(61), Some(true)));
    assert_eq!(s.tu("takt")["ansicht"]["offen"], Value::Null);
}

#[test]
fn freie_fahrt_mit_runden_und_betriebsarten() {
    let mut s = demo();
    let a = s.tu("frei_fahren")["ansicht"].clone();
    assert_eq!((&a["fahrt"]["modus"], &a["fahrt"]["modi"]), (&json!("steigung"), &json!(["erg", "steigung", "widerstand", "ohne"])));
    s.ok(json!({ "art": "stelle", "stufen": 4 }));
    s.warte(5.0);
    assert_eq!(s.befehle().last().unwrap()[..5], [0x11, 0, 0, 200, 0]);
    s.tu("runde");
    s.ok(json!({ "art": "modus", "modus": "widerstand" }));
    s.warte(5.0);
    assert_eq!(s.befehle(), [vec![4, 20]]);
    s.ok(json!({ "art": "modus", "modus": "erg" }));
    s.ok(json!({ "art": "stelle", "stufen": 100 }));
    s.ok(json!({ "art": "stelle", "stufen": 100 }));
    let a = s.warte(2.0);
    assert_eq!(s.befehle(), [vec![5, 0x58, 2]], "nie über 600 W");
    assert!(a["fahrt"]["hinweise"][0].as_str().unwrap().contains("600 W"));
    let a = s.tu("beenden")["ansicht"].clone();
    let w = s.mit_id("auswertung", a["zuletzt"].as_str().unwrap());
    assert_eq!(w["runden"].as_array().unwrap().len(), 2);
}

#[test]
fn einbruch_der_trittfrequenz_senkt_das_ziel() {
    let mut s = demo();
    los(&mut s, "schwelle-3x10");
    s.tu("ueberspringen");
    let a = s.warte(20.0);
    assert_eq!(a["fahrt"]["ziel_w"], 200.0);
    s.ok(json!({ "art": "demo_schwach", "sekunden": 6 }));
    let a = s.warte(6.0);
    assert_eq!(a["fahrt"]["ziel_w"], 120.0);
    let mitte = s.warte(3.0)["fahrt"]["ziel_w"].as_f64().unwrap();
    assert!(mitte > 120.0 && mitte < 200.0, "{mitte}");
    let a = s.warte(12.0);
    assert_eq!((a["fahrt"]["ziel_w"].as_f64(), a["fahrt"]["hinweise"].as_array().unwrap().len()), (Some(200.0), 0));
}

#[test]
fn stummer_trainer_pausiert_mit_hinweis() {
    let mut s = demo();
    s.app.simulation().unwrap().stumm = true;
    los(&mut s, "schwelle-3x10");
    let a = s.warte(10.0);
    assert_eq!(a["fahrt"]["pausiert"], "steuerfehler");
}

#[test]
fn ruhezustand_wird_zur_pause() {
    let mut s = demo();
    los(&mut s, "schwelle-3x10");
    s.warte(10.0);
    s.ms += 3_600_000.0;
    let a = s.tu("takt")["ansicht"].clone();
    assert_eq!((a["fahrt"]["pausiert"].as_str(), a["fahrt"]["zeit_s"].as_f64()), (Some("unterbrochen"), Some(10.0)));
}

#[test]
fn echte_geraete_steuerung_erst_nach_start() {
    let mut s = mit_workouts();
    s.ok(json!({ "art": "suche", "an": true }));
    s.ok(json!({ "art": "gefunden", "id": "AA", "name": "VANRYSEL-HT", "dienste": [0x1826] }));
    s.ok(json!({ "art": "geraet_verbinden", "id": "AA" }));
    assert_eq!(s.wirkungen.last().unwrap(), &json!({ "art": "verbinde", "id": "AA" }));
    s.ok(json!({ "art": "verbunden", "id": "AA", "name": "VANRYSEL-HT", "dienste": [0x1826] }));
    for (m, d) in [(0x2ACC, vec![0u8, 0, 0, 0, 0x0C, 0x20, 0, 0]), (0x2AD8, vec![50, 0, 0x58, 2, 1, 0])] {
        s.ok(json!({ "art": "daten", "id": "AA", "merkmal": m, "daten": d }));
    }
    s.warte(30.0);
    let schreibt = |s: &Stand| s.wirkungen.iter().filter(|w| w["art"] == "schreibe").count();
    assert_eq!(schreibt(&s), 0);
    assert!(s.speicher.contains_key(&("geraete".into(), "AA".into())));
    los(&mut s, "schwelle-3x10");
    s.warte(1.0);
    assert_eq!(schreibt(&s), 1);
    // Abbruch: Pause, dann neue Versuche mit wachsendem Abstand
    s.ok(json!({ "art": "getrennt", "id": "AA" }));
    s.wirkungen.clear();
    for _ in 0..5 {
        s.warte(9.0);
        s.ok(json!({ "art": "fehlgeschlagen", "id": "AA" }));
    }
    assert_eq!(s.wirkungen.iter().filter(|w| w["art"] == "verbinde").count(), 5);
    assert_eq!(schreibt(&s), 0);
    // Nach dem Neustart verbindet sich die App von selbst
    s.wirkungen.clear();
    s.starte();
    assert_eq!(s.wirkungen, [json!({ "art": "verbinde", "id": "AA" })]);
}

#[test]
fn trennen_und_vergessen_nimmt_erst_widerstand_zurueck() {
    let mut s = demo();
    los(&mut s, "schwelle-3x10");
    s.warte(5.0);
    s.befehle();
    s.ok(json!({ "art": "geraet_trennen", "id": "demo:trainer" }));
    let a = s.warte(3.0);
    assert_eq!(s.befehle(), [vec![5, 50, 0], vec![1]]);
    assert_eq!((&a["fahrt"]["trainer_da"], &a["geraete"][0]["zustand"]), (&json!(false), &json!("getrennt")));
}

#[test]
fn import_profil_und_filter() {
    let mut s = Stand::neu();
    let zwo = r#"<workout_file><name>Mein Test</name><workout><SteadyState Duration="1800" Power="0.6"/></workout></workout_file>"#;
    let i = json!({ "art": "importiere", "dateiname": "x.zwo", "text": zwo });
    assert_eq!(s.ok(i.clone())["antwort"]["schon_da"], false);
    assert_eq!(s.ok(i)["antwort"]["schon_da"], true);
    s.starte();
    let v = s.ok(json!({ "art": "bibliothek", "suche": "mein" }))["antwort"].clone();
    assert_eq!((v.as_array().unwrap().len(), v[0]["mittel_w"].as_u64()), (1, Some(120)));
    for (von, bis, n) in [(0, 30, 1), (31, 45, 0), (30, 30, 1)] {
        let v = s.ok(json!({ "art": "bibliothek", "von_min": von, "bis_min": bis }))["antwort"].clone();
        assert_eq!(v.as_array().unwrap().len(), n);
    }
    let mut p = s.tu("takt")["ansicht"]["profil"].clone();
    p["ftp"] = json!(250);
    s.ok(json!({ "art": "profil", "profil": p }));
    p["ftp"] = json!(5);
    assert_ne!(s.roh(json!({ "art": "profil", "profil": p }))["fehler"], Value::Null);
    s.starte();
    assert_eq!(s.tu("takt")["ansicht"]["profil"]["ftp"], 250.0);
    assert_ne!(s.roh(json!({ "art": "quatsch" }))["fehler"], Value::Null);
}

// ---- Version 1.1 ----

const BERG: &str = r#"<workout_file><name>Berg</name><workout><SteadyState Duration="30" Power="0.8"/><FreeRide Duration="60" SlopeLow="2" SlopeHigh="6"/><SteadyState Duration="30" Power="0.6"/><FreeRide Duration="30"/></workout></workout_file>"#;
fn mit_berg(trainer: &str) -> (Stand, String) {
    let mut s = Stand::neu();
    let id = s.ok(json!({ "art": "importiere", "dateiname": "b.zwo", "text": BERG }))["antwort"]["id"].as_str().unwrap().to_string();
    s.ok(json!({ "art": "demo", "an": true, "trainer": trainer }));
    s.warte(3.0);
    (s, id)
}
fn auswertung(s: &mut Stand) -> (String, Value) {
    let id = s.tu("takt")["ansicht"]["zuletzt"].as_str().unwrap().to_string();
    let w = s.mit_id("auswertung", &id);
    (id, w)
}

#[test]
fn steigung_und_leistung_gemischt() {
    let (mut s, id) = mit_berg("ftms");
    los(&mut s, &id);
    let a = s.warte(29.0);
    assert_eq!((&a["fahrt"]["ziel_w"], &a["fahrt"]["ziel_steigung"], &a["fahrt"]["schaltung"]), (&json!(160.0), &Value::Null, &Value::Null));
    assert_eq!(a["fahrt"]["danach"]["steigung"], 2.0);
    s.befehle();
    let a = s.warte(31.0);
    assert_eq!((a["fahrt"]["titel"].as_str(), &a["fahrt"]["ziel_w"], a["fahrt"]["ziel_steigung"].as_f64()), (Some("Anstieg"), &Value::Null, Some(4.0)));
    assert_eq!(a["fahrt"]["stellwert"], json!({ "was": "gang", "wert": 11 }));
    let b = s.befehle();
    assert!(b.iter().all(|b| b[0] == 0x11) && b.len() <= 41, "eine Rampe in Zehntelprozent: {}", b.len());
    assert_eq!(b.last().unwrap()[3..5], 400i16.to_le_bytes());
    // Ein höherer Gang stellt den Trainer steiler, nicht aber die angezeigte Steigung
    s.ok(json!({ "art": "schalte", "stufen": 3 }));
    let a = s.warte(1.0);
    assert_eq!((a["fahrt"]["schaltung"]["gang"].as_u64(), a["fahrt"]["ziel_steigung"].as_f64()), (Some(14), Some(4.1)));
    let hoch = s.befehle().last().unwrap()[3..5].to_vec();
    assert!(i16::from_le_bytes([hoch[0], hoch[1]]) > 500);
    // Danach wieder Zielleistung; Schalten verstellt dort die Intensität
    s.tu("ueberspringen");
    s.ok(json!({ "art": "schalte", "stufen": 1 }));
    let a = s.warte(5.0);
    assert_eq!((a["fahrt"]["ziel_w"].as_f64(), a["fahrt"]["stellwert"]["wert"].as_u64()), (Some(126.0), Some(105)));
    // Endet das Workout auf der Straße, bleibt es bei der Straße: eben und im selben Gang.
    let a = s.warte(60.0);
    assert_eq!((a["fahrt"]["titel"].as_str(), a["fahrt"]["modus"].as_str(), a["fahrt"]["ziel_steigung"].as_f64(), a["fahrt"]["schaltung"]["gang"].as_u64()), (Some("Workout geschafft"), Some("steigung"), Some(0.0), Some(14)));
    s.tu("beenden");
    s.warte(3.0);
    assert_eq!(s.befehle().last().unwrap(), &vec![1]);
    let (id, w) = auswertung(&mut s);
    assert!(w["werte"]["rr"].as_u64().unwrap() > 100 && w["werte"]["kern"].as_f64().unwrap() > 36.5);
    let punkte: Vec<Vec<Value>> = s.stuecke(&id).iter().flat_map(|p| serde_json::from_str::<Vec<Vec<Value>>>(p).unwrap()).collect();
    assert_eq!((&punkte[10][6]["s"], &punkte[59][6]["s"]), (&Value::Null, &json!(40)));
    let rr: Vec<u64> = punkte.iter().flat_map(|p| p[6]["r"].as_array().cloned().unwrap_or_default()).map(|r| r.as_u64().unwrap()).collect();
    assert!(rr.iter().all(|r| (300..1200).contains(r)));
    let fit: Vec<u8> = serde_json::from_value(s.mit_id("fit", &id)["bytes"].clone()).unwrap();
    if let Ok(ziel) = std::env::var("FIT_ZIEL") {
        std::fs::write(format!("{ziel}.berg.fit"), &fit).unwrap();
        std::fs::write(format!("{ziel}.berg.json"), json!({ "rr": rr, "kern": punkte.iter().map(|p| p[6]["k"].clone()).collect::<Vec<_>>(), "steigung": punkte.iter().map(|p| p[6]["s"].clone()).collect::<Vec<_>>() }).to_string()).unwrap();
    }
}

#[test]
fn trainer_ohne_ftms() {
    for (art, befehl) in [("tacx", 0x31u8), ("wahoo", 0x42)] {
        let (mut s, id) = mit_berg(art);
        assert!(s.befehle().is_empty());
        let nr = |b: &Vec<u8>| if art == "tacx" { b[4] } else { b[0] };
        los(&mut s, &id);
        let a = s.warte(25.0);
        assert_eq!((&a["fahrt"]["steuert"], &a["fahrt"]["abweichung"]), (&json!(true), &json!("im_ziel")), "{art}");
        assert_eq!(nr(s.befehle().last().unwrap()), befehl);
        assert!(a["geraete"][0]["leistung"].is_number() && a["werte"]["tempo"].as_f64().unwrap() > 15.0, "{art}: {}", a["werte"]);
        s.warte(20.0);
        let b = s.befehle();
        assert_eq!(b.iter().map(nr).take(3).collect::<Vec<_>>(), if art == "tacx" { [0x37, 0x32, 0x33] } else { [0x43, 0x47, 0x46] });
        s.tu("pause");
        let a = s.warte(3.0);
        let b = s.befehle();
        assert_eq!((b.len(), nr(&b[0])), (1, if art == "tacx" { 0x30 } else { 0x40 }), "Pause nimmt den Widerstand zurück");
        assert_eq!(a["steuerung_offen"], false);
        // Zu hohe Ziele bleiben unter der festen Grenze
        s.tu("beenden");
        s.tu("frei_fahren");
        s.ok(json!({ "art": "modus", "modus": "erg" }));
        s.ok(json!({ "art": "stelle", "stufen": 100 }));
        let a = s.warte(6.0);
        assert_eq!(a["fahrt"]["ziel_w"], 400.0);
        assert!(a["fahrt"]["hinweise"][0].as_str().unwrap().contains("400 W"));
        // Kommt ein Befehl nicht an, pausiert die Fahrt und der Widerstand geht zurück
        s.befehle();
        s.ok(json!({ "art": "schreibfehler", "id": "demo:trainer" }));
        let a = s.warte(2.0);
        assert_eq!(a["fahrt"]["pausiert"], "steuerfehler");
        assert_eq!(s.befehle().len(), 1);
    }
}

#[test]
fn echter_wahoo_und_ftms_vorrang() {
    let mut s = Stand::neu();
    let schreibt = |s: &Stand| s.wirkungen.iter().filter(|w| w["art"] == "schreibe").map(|w| w["merkmal"].as_u64().unwrap()).collect::<Vec<_>>();
    s.ok(json!({ "art": "verbunden", "id": "K", "name": "KICKR", "dienste": [0x1818, 0xE011] }));
    s.warte(10.0);
    assert!(schreibt(&s).is_empty(), "verbinden steuert nicht");
    s.tu("frei_fahren");
    s.warte(3.0);
    assert!(schreibt(&s).len() >= 3 && schreibt(&s).iter().all(|m| *m == 0xE011));
    let mut s = Stand::neu();
    s.ok(json!({ "art": "verbunden", "id": "K", "name": "KICKR", "dienste": [0x1826, 0x1818, 0xE011] }));
    s.tu("frei_fahren");
    s.warte(1.0);
    assert_eq!(schreibt(&s), [0x2AD9]);
}

#[test]
fn lenkertasten() {
    let mut s = demo();
    let druecke = |s: &mut Stand, t: &[u8]| {
        s.ok(json!({ "art": "demo_tasten", "tasten": t }));
        s.warte(0.5)
    };
    let a = druecke(&mut s, &[1]);
    assert_eq!(a["fahrt"], Value::Null, "ohne Fahrt wirkungslos");
    s.tu("frei_fahren");
    s.ok(json!({ "art": "modus", "modus": "steigung" }));
    let gang = |a: &Value| a["fahrt"]["schaltung"]["gang"].as_u64().unwrap();
    assert_eq!(gang(&druecke(&mut s, &[1])), 12);
    assert_eq!(gang(&druecke(&mut s, &[1, 0x30, 0x14])), 13, "mehrere Bedeutungen, eine Wirkung");
    assert_eq!(gang(&druecke(&mut s, &[2])), 12);
    assert_eq!(gang(&druecke(&mut s, &[1, 2])), 11, "beide zugleich: neutral");
    for _ in 0..30 {
        druecke(&mut s, &[1]);
    }
    assert_eq!(gang(&s.warte(1.0)), 21);
    let steil = s.befehle().iter().filter(|b| b[0] == 0x11).map(|b| i16::from_le_bytes([b[3], b[4]])).max().unwrap();
    assert!(steil > 300 && steil <= 2000);
    assert_eq!(druecke(&mut s, &[0x33])["fahrt"]["pausiert"], "nutzer");
    assert_eq!(druecke(&mut s, &[0x34])["fahrt"]["pausiert"], Value::Null);
    assert_eq!(druecke(&mut s, &[0x35])["fahrt"]["runde"]["nr"], 2);
    s.starte();
    s.tu("fortsetzen");
    assert_eq!(gang(&s.warte(3.0)), 21, "der Gang übersteht einen Absturz");
}

#[test]
fn editor_speichert_und_exportiert() {
    let mut s = Stand::neu();
    let mut e = s.ok(json!({ "art": "workout_entwurf", "id": null }))["antwort"].clone();
    e["name"] = json!("Mein <Berg>");
    e["gruppen"][1]["bloecke"][0] = json!({ "dauer": 120, "art": "intervall", "leistung": null, "steigung": [3, 5], "trittfrequenz": 70 });
    let i = s.ok(json!({ "art": "workout_pruefen", "entwurf": e }))["antwort"].clone();
    assert_eq!((&i["dauer_s"], &i["steigung"]), (&json!(600 + 3 * 300 + 300), &json!([3.0, 5.0])));
    let id = s.ok(json!({ "art": "workout_speichern", "entwurf": e }))["antwort"]["id"].as_str().unwrap().to_string();
    s.starte();
    let mut e = s.ok(json!({ "art": "workout_entwurf", "id": id }))["antwort"].clone();
    assert_eq!((&e["id"], &e["gruppen"][1]["mal"]), (&json!(id), &json!(3)));
    // Überschreiben, nicht verdoppeln
    e["gruppen"][1]["mal"] = json!(4);
    assert_eq!(s.ok(json!({ "art": "workout_speichern", "entwurf": e }))["antwort"]["id"], json!(id));
    let v = s.ok(json!({ "art": "bibliothek", "suche": "mein" }))["antwort"].clone();
    assert_eq!((v.as_array().unwrap().len(), &v[0]["eigen"], &v[0]["dauer_s"]), (1, &json!(true), &json!(2100)));
    let x = s.ok(json!({ "art": "workout_export", "id": id }))["antwort"].clone();
    assert!(x["text"].as_str().unwrap().contains("Mein &lt;Berg&gt;"));
    let k = s.ok(json!({ "art": "workout_entwurf", "id": id, "kopie": true }))["antwort"].clone();
    assert_eq!((&k["id"], k["name"].as_str()), (&Value::Null, Some("Mein <Berg> (Kopie)")));
    e["name"] = json!(" ");
    assert_ne!(s.roh(json!({ "art": "workout_speichern", "entwurf": e }))["fehler"], Value::Null);
}

#[test]
fn watt_bleiben_bei_neuer_ftp() {
    let mut s = Stand::neu();
    let ftp = |s: &mut Stand, w: f64| {
        let mut p = s.tu("takt")["ansicht"]["profil"].clone();
        p["ftp"] = json!(w);
        s.ok(json!({ "art": "profil", "profil": p }));
    };
    let hoechst = |s: &mut Stand, name: &str| s.ok(json!({ "art": "bibliothek", "suche": name }))["antwort"][0]["hoechst_w"].clone();
    ftp(&mut s, 230.0);
    let mut e = s.ok(json!({ "art": "workout_entwurf", "id": null }))["antwort"].clone();
    assert_eq!(e["watt"], json!(true), "Watt ist der Standard");
    for l in e["gruppen"].as_array().unwrap().iter().flat_map(|g| g["bloecke"].as_array().unwrap()).flat_map(|b| b["leistung"].as_array().unwrap()) {
        let w = l.as_f64().unwrap() * 230.0;
        assert!((w / 5.0 - (w / 5.0).round()).abs() < 1e-9, "glatte Watt: {w}");
    }
    e["gruppen"][1]["bloecke"][0]["leistung"] = json!([205.0 / 230.0, 205.0 / 230.0]);
    e["name"] = json!("Fest");
    let id = s.ok(json!({ "art": "workout_speichern", "entwurf": e }))["antwort"]["id"].clone();
    e["name"] = json!("Mitwachsend");
    e["watt"] = json!(false);
    s.ok(json!({ "art": "workout_speichern", "entwurf": e }));
    // Auch nach einem Neustart, einer stark gefallenen und einer gestiegenen FTP
    for (neu, wachsend) in [(50.0, 45), (460.0, 410)] {
        ftp(&mut s, neu);
        s.starte();
        assert_eq!((hoechst(&mut s, "fest"), hoechst(&mut s, "mitwachsend")), (json!(205), json!(wachsend)));
        let mut k = s.ok(json!({ "art": "workout_entwurf", "id": id }))["antwort"].clone();
        assert_eq!((k["watt"].clone(), (k["gruppen"][1]["bloecke"][0]["leistung"][0].as_f64().unwrap() * neu).round()), (json!(true), 205.0));
        k["name"] = json!("Fest");
        s.ok(json!({ "art": "workout_speichern", "entwurf": k }));
    }
    let a = s.ok(json!({ "art": "losfahren", "workout": id }))["ansicht"].clone();
    assert_eq!(a["fahrt"]["workout"]["hoechst_w"], json!(205), "auch in der Fahrt");
}

#[test]
fn daten_aus_version_1() {
    let alt: Vec<(String, String, String)> = serde_json::from_str(include_str!("daten/v1.json")).unwrap();
    let mut s = Stand::default();
    s.speicher = alt.iter().map(|(t, k, w)| ((t.clone(), k.clone()), w.clone())).collect();
    s.starte();
    let a = s.tu("takt")["ansicht"].clone();
    assert_eq!((a["profil"]["ftp"].as_f64(), a["profil"]["thema"].as_str(), a["profil"]["radumfang_mm"].as_u64()), (Some(251.0), Some("dunkel"), Some(2096)));
    assert_eq!((a["geraete"].as_array().unwrap().len(), &a["quellen"]["puls"]["wahl"]), (2, &json!("echt-2")));
    let w = s.ok(json!({ "art": "bibliothek", "suche": "alt importiert" }))["antwort"].clone();
    assert_eq!((w.as_array().unwrap().len(), &w[0]["importiert"]), (1, &json!(true)));
    let v = s.tu("verlauf")["antwort"].clone();
    let id = v[0]["id"].as_str().unwrap().to_string();
    let w = s.mit_id("auswertung", &id);
    assert_eq!(w["werte"]["dauer_s"], v[0]["werte"]["dauer_s"]);
    assert_eq!(&serde_json::from_value::<Vec<u8>>(s.mit_id("fit", &id)["bytes"].clone()).unwrap()[8..12], b".FIT");
    let dauer = a["offen"]["dauer_s"].as_u64().unwrap();
    let a = s.tu("fortsetzen")["ansicht"].clone();
    assert_eq!((a["fahrt"]["zeit_s"].as_u64().or(a["fahrt"]["zeit_s"].as_f64().map(|z| z as u64)), a["fahrt"]["pausiert"].as_str()), (Some(dauer), Some("wiederhergestellt")));
    s.tu("weiter");
    s.warte(70.0);
    s.tu("beenden");
    assert_eq!(auswertung(&mut s).1["werte"]["dauer_s"].as_u64(), Some(dauer + 70), "alte und neue Punkte zusammen");
}

#[test]
fn zwift_click_in_der_demo() {
    let mut s = demo();
    assert_eq!(s.warte(1.0)["click"], Value::Null, "verbindet sich erst auf Wunsch");
    for id in ["demo:click-links", "demo:click-rechts"] {
        s.ok(json!({ "art": "geraet_verbinden", "id": id }));
    }
    let a = s.warte(2.0);
    assert_eq!((&a["click"]["zweiteilig"], &a["click"]["neu"]), (&json!(true), &json!(true)));
    assert!(a["click"]["teile"].as_array().unwrap().iter().all(|t| t["bereit"] == true && t["batterie"] == 90));
    assert_eq!(a["geraete"][5]["name"], "Demo-Click links");
    assert_eq!(s.tu("click_erklaert")["ansicht"]["click"]["neu"], false);
    let druecke = |s: &mut Stand, k: &str| {
        s.ok(json!({ "art": "demo_click", "knopf": k }));
        s.warte(1.0)
    };
    assert_eq!(druecke(&mut s, "plus")["click"]["zaehler"]["plus"], 1, "das Echo des linken Teils zählt nicht");
    s.tu("frei_fahren");
    s.ok(json!({ "art": "modus", "modus": "steigung" }));
    let gang = |a: &Value| a["fahrt"]["schaltung"]["gang"].as_u64().unwrap();
    assert_eq!(gang(&druecke(&mut s, "plus")), 12);
    assert_eq!(gang(&druecke(&mut s, "plus")), 13);
    assert_eq!(gang(&druecke(&mut s, "minus")), 12);
    assert_eq!(druecke(&mut s, "rechts")["fahrt"]["runde"]["nr"], 2);
    assert_eq!(druecke(&mut s, "a")["fahrt"]["pausiert"], "nutzer");
    assert_eq!(druecke(&mut s, "a")["fahrt"]["pausiert"], Value::Null);
    // Beenden, Betriebsart und Werte öffnet die Oberfläche; im Kern ändert die Taste nichts.
    for k in ["b", "hoch", "runter", "y", "z", "links"] {
        let a = druecke(&mut s, k);
        assert_eq!((gang(&a), &a["fahrt"]["pausiert"], &a["fahrt"]["stellwert"]["wert"], &a["fahrt"]["runde"]["nr"]), (12, &Value::Null, &json!(0.0), &json!(2)), "{k}");
    }
    assert_eq!((&a["click"]["belegung"]["leichter"], &a["click"]["belegung"]["beenden"], a["click"]["belegung"].as_object().unwrap().len()), (&json!("minus"), &json!("b"), 10));
    // Links gesperrt: Rechts übernimmt das Nötigste, auch wenn der linke Teil dabei einschläft.
    s.ok(json!({ "art": "demo_click", "knopf": null, "gesperrt": true }));
    let a = druecke(&mut s, "minus");
    assert_eq!(gang(&a), 12, "gesperrt");
    assert!(a["fahrt"]["hinweise"].to_string().contains("gesperrt"));
    assert_eq!(a["click"]["belegung"], json!({ "schwerer": "plus", "leichter": "b", "pause": "a", "ueberspringen": "z", "musik": "y" }));
    assert_eq!(gang(&druecke(&mut s, "b")), 11);
    assert_eq!(druecke(&mut s, "z")["fahrt"]["runde"]["nr"], 3);
    s.ok(json!({ "art": "demo_ausfall", "geraet": "demo:click-links", "sekunden": 5 }));
    assert_eq!(gang(&druecke(&mut s, "b")), 10);
    s.warte(8.0);
    s.ok(json!({ "art": "demo_click", "knopf": null, "gesperrt": false }));
    assert_eq!(druecke(&mut s, "minus")["click"]["nur_rechts"], false);
    s.tu("beenden");
    los(&mut s, "schwelle-3x10");
    druecke(&mut s, "plus");
    assert_eq!(druecke(&mut s, "plus")["fahrt"]["stellwert"], json!({ "was": "intensitaet", "wert": 110 }));
    assert_eq!(druecke(&mut s, "rechts")["fahrt"]["block"], 1);
    assert_eq!(druecke(&mut s, "links")["fahrt"]["block"], 0);
}

#[test]
fn echter_click() {
    let mut s = Stand::neu();
    let schreibt = |s: &Stand| -> Vec<Value> { s.wirkungen.iter().filter(|w| w["art"] == "schreibe" && w["id"] == "C").cloned().collect() };
    let daten = |s: &mut Stand, m: u16, b: &[u8]| s.ok(json!({ "art": "daten", "id": "C", "merkmal": m, "daten": b }));
    // Älterer Click aus einem Teil
    s.ok(json!({ "art": "verbunden", "id": "C", "name": "Zwift Click", "dienste": [0xE041, 0x180F] }));
    s.warte(1.0);
    assert_eq!((schreibt(&s)[0]["merkmal"].as_u64(), &schreibt(&s)[0]["daten"]), (Some(0xE043), &json!(b"RideOn")));
    daten(&mut s, 0xE044, b"RideOn");
    s.tu("frei_fahren");
    s.ok(json!({ "art": "modus", "modus": "ohne" }));
    let a = daten(&mut s, 0xE042, &[0x37, 8, 0, 16, 1]);
    assert_eq!(a["ansicht"]["click"]["gedrueckt"], json!(["plus"]), "sofort sichtbar");
    assert_eq!(daten(&mut s, 0xE042, &[0x37, 8, 0, 16, 1])["ansicht"], Value::Null, "Wiederholung ist kein Druck");
    daten(&mut s, 0xE042, &[0x37, 8, 1, 16, 1]);
    // Eingeschlafen: Während der Fahrt versucht es die App jede Sekunde wieder.
    for _ in 0..30 {
        s.ok(json!({ "art": "getrennt", "id": "C" }));
        s.warte(1.25);
        s.ok(json!({ "art": "fehlgeschlagen", "id": "C" }));
    }
    s.wirkungen.clear();
    let a = s.warte(1.5);
    assert!(a["fahrt"]["hinweise"].to_string().contains("Tastendruck weckt"));
    assert!(s.wirkungen.iter().any(|w| w["art"] == "verbinde" && w["id"] == "C"));
    // Zweiteiliger Click: Die Seite aus Werbung oder Seriennummer bleibt gespeichert.
    s.tu("beenden");
    s.ok(json!({ "art": "suche", "an": true }));
    let a = s.ok(json!({ "art": "gefunden", "id": "R", "name": "Zwift Click", "dienste": [0xFC82], "zwift": [10, 1, 2] }));
    assert_eq!(a["ansicht"]["gefunden"][0]["name"], "Zwift Click rechts");
    s.ok(json!({ "art": "geraet_verbinden", "id": "R" }));
    s.ok(json!({ "art": "verbunden", "id": "R", "name": "Zwift Click", "dienste": [0xFC82] }));
    s.tu("click_erklaert");
    s.starte();
    let a = s.tu("takt")["ansicht"].clone();
    assert!(a["geraete"].as_array().unwrap().iter().any(|g| g["name"] == "Zwift Click rechts"));
    assert_eq!(a["profil"]["click_erklaert"], true);
    // Ein Trainer mit Zwifts Dienst bleibt ein Trainer.
    let a = s.ok(json!({ "art": "verbunden", "id": "T", "name": "Trainer", "dienste": [0x1826] }));
    assert_eq!(a["ansicht"]["click"], Value::Null);
    assert_eq!(kern::protokoll::zu_oeffnen(&[0x180F, 0xFC82, 0x1826]).iter().map(|d| d.nr).collect::<Vec<_>>(), [0x1826]);
    assert_eq!(kern::protokoll::zu_oeffnen(&[0x180A, 0x180F, 0xFC82, 0xE041]).iter().map(|d| d.nr).collect::<Vec<_>>(), [0xFC82, 0x180F, 0x180A]);
}

#[test]
fn eigene_gruppen_und_leere_bibliothek() {
    let mut s = Stand::neu();
    let a = s.tu("takt")["ansicht"].clone();
    assert_eq!((&a["vorschlag"], &a["gruppen"]), (&Value::Null, &json!([])), "am Anfang ist alles leer");
    assert_eq!(s.ok(json!({ "art": "bibliothek" }))["antwort"], json!([]));
    s.tu("frei_fahren");
    s.tu("beenden");

    let mut s = mit_workouts();
    let gruppe = |s: &mut Stand, alt: Value, name: &str, w: &[&str]| s.roh(json!({ "art": "gruppe_speichern", "alt": alt, "name": name, "workouts": w }));
    let drin = |s: &mut Stand, g: &str| s.ok(json!({ "art": "bibliothek", "gruppe": g }))["antwort"].as_array().unwrap().len();
    assert_eq!(gruppe(&mut s, Value::Null, "  Winter ", &["huegelland", "schwelle-3x10", "gibt-es-nicht"])["antwort"]["name"], "Winter");
    gruppe(&mut s, Value::Null, "Kurz", &["schwelle-3x10"]);
    assert_ne!(gruppe(&mut s, Value::Null, "winter", &[])["fehler"], Value::Null, "Namen sind eindeutig");
    assert_ne!(gruppe(&mut s, json!("Kurz"), "WINTER", &[])["fehler"], Value::Null);
    assert_ne!(gruppe(&mut s, Value::Null, "  ", &[])["fehler"], Value::Null);
    assert_eq!((drin(&mut s, "Winter"), drin(&mut s, "Kurz")), (2, 1), "ein Workout darf in mehreren Gruppen sein");
    // Umbenennen, auch nur Groß- und Kleinschreibung, behält den Platz
    assert_eq!(gruppe(&mut s, json!("Winter"), "WINTER", &["huegelland", "schwelle-3x10"])["fehler"], Value::Null);
    s.ok(json!({ "art": "workout_loeschen", "id": "schwelle-3x10" }));
    s.starte();
    assert_eq!(s.tu("takt")["ansicht"]["gruppen"], json!([{ "name": "WINTER", "workouts": ["huegelland"] }, { "name": "Kurz", "workouts": [] }]));
    s.ok(json!({ "art": "gruppe_loeschen", "name": "WINTER" }));
    s.starte();
    assert_eq!(s.tu("takt")["ansicht"]["gruppen"].as_array().unwrap().len(), 1);
    assert_eq!(s.ok(json!({ "art": "bibliothek", "suche": "hügelland" }))["antwort"].as_array().unwrap().len(), 1, "das Workout bleibt");
}

/// Echter FTMS-Trainer und Pedale, deren Werte der Test vorgibt.
struct Rad {
    s: Stand,
    rpm: f64,
    /// Anteil der Trainerleistung, den die Pedale zeigen; 0 heißt nicht treten.
    pedal: f64,
    kurbel: f64,
    ziel: Option<i16>,
    antworten: bool,
    /// Tempo der Rolle je Kurbelumdrehung pro Minute, wie in einem festen Gang.
    rolle: f64,
}
impl Rad {
    fn neu(bloecke: Value) -> Self {
        let mut s = Stand::default();
        s.speicher.insert(("einstellungen".into(), "profil".into()), json!({ "eingerichtet": true, "ftp": 250.0 }).to_string());
        s.speicher.insert(("workouts".into(), "w".into()), json!({ "id": "w", "name": "w", "beschreibung": "", "importiert": false, "eigen": true, "bloecke": bloecke }).to_string());
        s.starte();
        s.ok(json!({ "art": "verbunden", "id": "T", "name": "T", "dienste": [0x1826] }));
        s.ok(json!({ "art": "daten", "id": "T", "merkmal": 0x2ACC, "daten": [2, 0x40, 0, 0, 0x0C, 0x20, 0, 0] }));
        s.ok(json!({ "art": "daten", "id": "T", "merkmal": 0x2AD8, "daten": [50, 0, 0xE8, 3, 1, 0] }));
        s.ok(json!({ "art": "verbunden", "id": "P", "name": "P", "dienste": [0x1818] }));
        let mut r = Rad { s, rpm: 0.0, pedal: 1.0, kurbel: 0.0, ziel: None, antworten: true, rolle: 0.0 };
        r.fahre(5.0, 0.0);
        r
    }
    fn fahre(&mut self, s: f64, rpm: f64) -> Value {
        self.rpm = rpm;
        let mut a = Value::Null;
        for i in 0..(s * 4.0) as u32 {
            a = self.s.warte(0.25);
            for w in std::mem::take(&mut self.s.wirkungen) {
                if w["art"] != "schreibe" {
                    continue;
                }
                let d: Vec<u8> = serde_json::from_value(w["daten"].clone()).unwrap();
                match d[0] {
                    5 => self.ziel = Some(i16::from_le_bytes([d[1], d[2]])),
                    1 => self.ziel = None,
                    _ => {}
                }
                if self.antworten {
                    self.s.ok(json!({ "art": "daten", "id": "T", "merkmal": 0x2AD9, "daten": [0x80, d[0], 1] }));
                }
            }
            if i % 4 == 0 {
                let watt = if self.rpm > 0.0 { self.ziel.unwrap_or(90) } else { 0 };
                let mut b = vec![0x40, 0];
                b.extend(((self.rpm * self.rolle * 100.0) as u16).to_le_bytes());
                b.extend(watt.to_le_bytes());
                self.s.ok(json!({ "art": "daten", "id": "T", "merkmal": 0x2AD2, "daten": b }));
                self.kurbel += self.rpm / 60.0;
                let zeit = self.s.ms / 1000.0 - self.kurbel.fract() * 60.0 / self.rpm.max(10.0);
                let mut b = vec![0x20, 0];
                b.extend(((watt as f64 * self.pedal).round() as i16).to_le_bytes());
                b.extend((self.kurbel as u16).to_le_bytes());
                // Steht die Kurbel, bleibt auch ihr letzter Zeitpunkt stehen.
                b.extend(if self.rpm > 0.0 { (zeit * 1024.0) as u64 as u16 } else { 0 }.to_le_bytes());
                self.s.ok(json!({ "art": "daten", "id": "P", "merkmal": 0x2A63, "daten": b }));
            }
        }
        a
    }
}
fn block(dauer: u32, anteil: f64, tf: Option<u16>) -> Value {
    json!({ "dauer": dauer, "art": "fahren", "leistung": [anteil, anteil], "steigung": null, "trittfrequenz": tf, "texte": [] })
}

#[test]
fn langsamer_tritt_behaelt_die_last() {
    // Laut Plan 48 Umdrehungen: keine Senkung
    let mut r = Rad::neu(json!([block(120, 0.6, None), block(900, 0.9, Some(48))]));
    los(&mut r.s, "w");
    r.fahre(122.0, 90.0);
    let a = r.fahre(60.0, 48.0);
    assert_eq!((r.ziel, a["fahrt"]["ziel_w"].as_f64()), (Some(225), Some(225.0)), "{}", a["fahrt"]["hinweise"]);
    // Ohne Plan: Ein Einbruch senkt das Ziel. Wer danach gleichmäßig weitertritt, bekommt es zurück.
    for danach in [57.0, 48.0] {
        let mut r = Rad::neu(json!([block(1200, 0.9, None)]));
        los(&mut r.s, "w");
        r.fahre(60.0, 85.0);
        r.fahre(8.0, 40.0);
        assert_eq!(r.ziel, Some(135));
        r.fahre(45.0, danach);
        assert_eq!(r.ziel, Some(225), "{danach} rpm");
    }
}

#[test]
fn uhr_und_last_warten_auf_den_tritt() {
    let mut r = Rad::neu(json!([block(1200, 1.2, None)]));
    los(&mut r.s, "w");
    let a = r.fahre(20.0, 0.0);
    assert_eq!((&a["fahrt"]["pausiert"], a["fahrt"]["zeit_s"].as_f64(), r.ziel), (&json!("stillstand"), Some(0.0), None));
    // Antreten: Die Last beginnt bei 60 % und steht wenige Sekunden später ganz.
    let mut erste = None;
    for _ in 0..16 {
        r.fahre(0.25, 80.0);
        erste = erste.or(r.ziel);
    }
    assert!((180..=230).contains(&erste.unwrap()), "{erste:?}");
    let a = r.fahre(56.0, 80.0);
    assert_eq!((r.ziel, &a["fahrt"]["pausiert"]), (Some(300), &Value::Null));
    // Absteigen hält Uhr und Schnitt an und löst die Last.
    let a = r.fahre(300.0, 0.0);
    assert_eq!((&a["fahrt"]["pausiert"], r.ziel), (&json!("stillstand"), None));
    assert!(a["fahrt"]["zeit_s"].as_f64().unwrap() < 68.0, "{}", a["fahrt"]["zeit_s"]);
    let a = r.fahre(20.0, 80.0);
    assert_eq!((r.ziel, &a["fahrt"]["pausiert"]), (Some(300), &Value::Null));
    // Eigene Pause: Treten allein setzt nicht fort. „Weiter“ im Stand wartet auf den Tritt.
    r.s.tu("pause");
    assert_eq!(r.fahre(10.0, 80.0)["fahrt"]["pausiert"], "nutzer");
    r.fahre(10.0, 0.0);
    r.s.tu("weiter");
    assert_eq!((r.fahre(10.0, 0.0)["fahrt"]["pausiert"].clone(), r.ziel), (json!("stillstand"), None));
    // Noch einmal „Weiter“ fährt trotzdem, aber mit verminderter Last.
    r.s.tu("weiter");
    assert_eq!((r.fahre(10.0, 0.0)["fahrt"]["pausiert"].clone(), r.ziel), (Value::Null, Some(180)));
    // Fällt im Stillstand der Trainer aus, geht es nicht mehr von selbst weiter.
    r.fahre(20.0, 80.0);
    r.fahre(10.0, 0.0);
    r.s.ok(json!({ "art": "getrennt", "id": "T" }));
    assert_eq!(r.fahre(10.0, 80.0)["fahrt"]["pausiert"], "trainer_getrennt");
}

#[test]
fn kurzer_stillstand_verliert_die_steuerung_nicht() {
    // Zu jedem Zeitpunkt der Entlastung wieder antreten
    for n in 12..40 {
        let mut r = Rad::neu(json!([block(1200, 1.0, None)]));
        los(&mut r.s, "w");
        r.fahre(30.0, 80.0);
        r.fahre(n as f64 / 4.0, 0.0);
        let a = r.fahre(25.0, 80.0);
        assert_eq!((r.ziel, &a["fahrt"]["pausiert"], &a["fahrt"]["steuert"]), (Some(250), &Value::Null, &json!(true)), "nach {n} Takten");
    }
}

#[test]
fn trainer_folgt_den_pedalen() {
    let mut r = Rad::neu(json!([block(1200, 0.8, None)]));
    r.pedal = 0.93;
    los(&mut r.s, "w");
    let a = r.fahre(90.0, 85.0);
    let ziel = r.ziel.unwrap() as f64;
    assert!((ziel * 0.93 - 200.0).abs() < 5.0, "{ziel}");
    assert_eq!((&a["fahrt"]["ziel_w"], &a["fahrt"]["abweichung"]), (&json!(200.0), &json!("im_ziel")));
    // Grob falsche Pedale verschieben die Last höchstens um 15 %.
    r.pedal = 0.5;
    r.fahre(200.0, 85.0);
    assert!(r.ziel.unwrap() <= 230, "{:?}", r.ziel);
    // Misst der Trainer selbst, gilt das Ziel unverändert.
    r.s.ok(json!({ "art": "quelle", "groesse": "leistung", "geraet": "T" }));
    r.fahre(20.0, 85.0);
    assert_eq!(r.ziel, Some(200));
}

#[test]
fn warnung_nach_dem_beenden_bleibt_stehen() {
    let mut r = Rad::neu(json!([block(1200, 0.8, None)]));
    los(&mut r.s, "w");
    r.fahre(30.0, 80.0);
    r.antworten = false;
    r.s.tu("beenden");
    let a = r.fahre(20.0, 0.0);
    assert!(a["fahrt"].is_null() && a["meldung"].as_str().unwrap().contains("nicht bestätigt"));
    assert!(r.s.tu("meldung_gelesen")["ansicht"]["meldung"].is_null());
}

#[test]
fn offene_fahrt_verwerfen_und_suche() {
    let mut s = demo();
    los(&mut s, "lockere-beine-20");
    s.warte(130.0);
    s.starte();
    let id = s.tu("takt")["ansicht"]["offen"]["id"].as_str().unwrap().to_string();
    let a = s.ok(json!({ "art": "verwerfen", "id": id }))["ansicht"].clone();
    assert!(a["offen"].is_null());
    assert!(!s.speicher.keys().any(|(t, k)| t != "workouts" && k.starts_with(&id)), "nichts bleibt liegen");
    for t in ["vo2max", "VO₂", "5x4", "5 × 4"] {
        let n = s.ok(json!({ "art": "bibliothek", "suche": t }))["antwort"].as_array().unwrap().len();
        assert!(n > 0, "{t}");
    }
}

#[test]
fn zurueck_nach_dem_ueberspringen() {
    let mut s = demo();
    for id in ["demo:click-links", "demo:click-rechts"] {
        s.ok(json!({ "art": "geraet_verbinden", "id": id }));
    }
    s.warte(2.0);
    let druecke = |s: &mut Stand, k: &str| s.ok(json!({ "art": "demo_click", "knopf": k }));
    los(&mut s, "schwelle-3x10");
    assert_ne!(s.roh(json!({ "art": "zurueckspringen" }))["fehler"], Value::Null, "noch nichts übersprungen");
    let vorher = s.warte(100.0)["fahrt"].clone();
    assert_eq!(vorher["zurueck"], false);
    druecke(&mut s, "rechts");
    druecke(&mut s, "rechts");
    let a = s.warte(40.0);
    assert_eq!((&a["fahrt"]["block"], &a["fahrt"]["zurueck"]), (&json!(2), &json!(true)));
    let punkte = a["fahrt"]["zeit_s"].as_f64().unwrap();
    // Zweimal übersprungen, zweimal zurück: Es geht genau dort weiter, wo es aufgehört hat.
    druecke(&mut s, "links");
    assert_eq!(s.warte(1.0)["fahrt"]["block"], 1);
    druecke(&mut s, "links");
    let a = s.warte(2.0);
    let ort = |a: &Value| a["position_s"].as_f64().unwrap();
    assert_eq!((&a["fahrt"]["block"], &a["fahrt"]["zurueck"]), (&json!(0), &json!(false)));
    assert!((ort(&a["fahrt"]) - ort(&vorher)).abs() < 4.0, "{} statt {}", ort(&a["fahrt"]), ort(&vorher));
    assert!(a["fahrt"]["zeit_s"].as_f64().unwrap() > punkte, "die Fahrzeit läuft weiter");
    // Im Plan steht nur, was zählt: Die Linie endet dort, wo man wieder ist.
    let spur = a["fahrt"]["spur"].as_array().unwrap().clone();
    assert!(spur.iter().all(|p| p[0].as_f64().unwrap() <= ort(&a["fahrt"]) + 6.0) && spur.windows(2).all(|p| p[0][0].as_u64() <= p[1][0].as_u64()), "{spur:?}");
    // Auch nach einem Absturz geht es noch zurück.
    druecke(&mut s, "rechts");
    s.warte(3.0);
    s.starte();
    s.tu("fortsetzen");
    assert_eq!(s.tu("zurueckspringen")["ansicht"]["fahrt"]["block"], 0);
    // Nach dem letzten Abschnitt geht es frei weiter, und selbst von dort noch zurück ins Workout.
    s.tu("weiter");
    let n = s.tu("takt")["ansicht"]["fahrt"]["workout"]["bloecke"].as_array().unwrap().len();
    for _ in 0..n {
        s.tu("ueberspringen");
    }
    let a = s.warte(2.0);
    assert_eq!((a["fahrt"]["titel"].as_str(), &a["fahrt"]["zurueck"]), (Some("Workout geschafft"), &json!(true)));
    s.ok(json!({ "art": "modus", "modus": "steigung" }));
    let a = s.tu("zurueckspringen")["ansicht"].clone();
    assert_eq!((&a["fahrt"]["block"], a["fahrt"]["modus"].as_str()), (&json!(n - 1), Some("erg")));
    s.tu("beenden");
}

#[test]
fn auswahl_mit_dem_click() {
    let mut s = demo();
    for id in ["demo:click-links", "demo:click-rechts"] {
        s.ok(json!({ "art": "geraet_verbinden", "id": id }));
    }
    s.warte(2.0);
    let druecke = |s: &mut Stand, k: &str| {
        s.ok(json!({ "art": "demo_click", "knopf": k }));
        s.warte(1.0)
    };
    let gang = |a: &Value| a["fahrt"]["schaltung"]["gang"].as_u64().unwrap();
    s.ok(json!({ "art": "click_auswahl", "an": true }));
    assert_eq!(s.warte(1.0)["click"]["auswahl"], false, "nur während einer Fahrt");
    s.tu("frei_fahren");
    s.ok(json!({ "art": "modus", "modus": "steigung" }));
    // Solange ein Menü offen ist, wirkt keine Taste aufs Rad.
    s.ok(json!({ "art": "click_auswahl", "an": true }));
    for k in ["plus", "minus", "a", "b", "y", "z", "links", "rechts"] {
        let a = druecke(&mut s, k);
        assert_eq!((gang(&a), &a["fahrt"]["pausiert"], &a["fahrt"]["runde"]["nr"]), (11, &Value::Null, &json!(1)), "{k}");
        assert_eq!(a["click"]["zaehler"][k], 1);
    }
    s.ok(json!({ "art": "click_auswahl", "an": false }));
    assert_eq!(gang(&druecke(&mut s, "plus")), 12);
    // Eine neue Fahrt beginnt immer mit den Fahrtasten.
    s.ok(json!({ "art": "click_auswahl", "an": true }));
    s.tu("beenden");
    s.tu("frei_fahren");
    assert_eq!(gang(&druecke(&mut s, "plus")), 12);
}

#[test]
fn musik_mit_dem_click() {
    let mut s = demo();
    for id in ["demo:click-links", "demo:click-rechts"] {
        s.ok(json!({ "art": "geraet_verbinden", "id": id }));
    }
    s.ok(json!({ "art": "musik_verbinden", "an": true }));
    s.warte(2.0);
    s.tu("frei_fahren");
    s.ok(json!({ "art": "modus", "modus": "steigung" }));
    let druecke = |s: &mut Stand, k: &str| {
        s.ok(json!({ "art": "demo_click", "knopf": k }));
        s.warte(1.0)
    };
    let gang = |a: &Value| a["fahrt"]["schaltung"]["gang"].as_u64().unwrap();
    let a = druecke(&mut s, "y");
    assert_eq!((&a["musik"]["lage"], &a["fahrt"]["pausiert"]), (&json!("pause"), &Value::Null), "Y pausiert die Musik, nicht die Fahrt");
    // Y schaltet nichts um: Danach tut jede Taste, was sie immer tut.
    let a = druecke(&mut s, "plus");
    assert_eq!((gang(&a), &a["musik"]["lautstaerke"]), (12, &json!(60)));
    // Lauter und Leiser haben eigene Tasten, der Gang bleibt dabei stehen.
    let b = &a["click"]["belegung"];
    assert_eq!((&b["lauter"], &b["leiser"], &b["schwerer"], &b["leichter"], &b["modus"]), (&json!("hoch"), &json!("runter"), &json!("plus"), &json!("minus"), &Value::Null));
    let a = druecke(&mut s, "hoch");
    assert_eq!((gang(&a), &a["musik"]["lautstaerke"]), (12, &json!(70)));
    druecke(&mut s, "runter");
    let a = druecke(&mut s, "runter");
    assert_eq!((gang(&a), &a["musik"]["lautstaerke"]), (12, &json!(50)));
    let a = druecke(&mut s, "minus");
    assert_eq!((gang(&a), &a["musik"]["lautstaerke"]), (11, &json!(50)));
    druecke(&mut s, "plus");
    assert_eq!(druecke(&mut s, "a")["fahrt"]["pausiert"], "nutzer");
    assert_eq!(druecke(&mut s, "y")["musik"]["lage"], "laeuft", "auch in der Pause");
    let a = druecke(&mut s, "z");
    assert_eq!((&a["musik"]["titel"]["name"], &a["fahrt"]["runde"]["nr"]), (&json!("Rückenwind"), &json!(1)));
    // Zweimal schnell: zurück, ohne vorher vorzuspringen.
    let zweimal = |s: &mut Stand, abstand_s: f64| {
        s.ok(json!({ "art": "demo_click", "knopf": "z" }));
        let dazwischen = s.warte(abstand_s)["musik"]["titel"]["name"].clone();
        s.ok(json!({ "art": "demo_click", "knopf": "z" }));
        (dazwischen, s.warte(1.0)["musik"]["titel"]["name"].clone())
    };
    assert_eq!(zweimal(&mut s, 0.25), (json!("Rückenwind"), json!("Kehre um Kehre")));
    assert_eq!(s.warte(2.0)["musik"]["titel"]["name"], "Kehre um Kehre", "danach kommt nichts mehr nach");
    // Langsam sind es zwei einzelne Drücke.
    assert_eq!(zweimal(&mut s, 1.0), (json!("Rückenwind"), json!("Letzter Kilometer vor dem Gipfel")));
}

#[test]
fn volle_last_gleich_nach_der_pause() {
    let mut r = Rad::neu(json!([block(1200, 0.8, None)]));
    los(&mut r.s, "w");
    r.fahre(30.0, 85.0);
    let ziel = |r: &Rad| r.ziel;
    assert_eq!(ziel(&r), Some(200));
    // Eigene Pause, die Beine drehen schon wieder
    r.s.tu("pause");
    r.fahre(20.0, 85.0);
    assert_eq!(ziel(&r), None);
    r.s.tu("weiter");
    r.fahre(3.5, 85.0);
    assert_eq!(ziel(&r), Some(200));
    // Angehalten und wieder angetreten
    r.fahre(20.0, 0.0);
    assert_eq!(ziel(&r), None);
    r.fahre(5.0, 85.0);
    assert_eq!(ziel(&r), Some(200));
}

#[test]
fn nach_dem_workout_frei_weiter() {
    // Harter Schluss: Die Last fällt auf die halbe FTP, dann stellt der Fahrer sie selbst.
    let mut r = Rad::neu(json!([block(30, 1.2, None)]));
    los(&mut r.s, "w");
    let a = r.fahre(36.0, 85.0);
    let ftp = a["fahrt"]["ftp"].as_f64().unwrap();
    assert_eq!((a["fahrt"]["titel"].as_str(), r.ziel), (Some("Workout geschafft"), Some((ftp / 10.0).round() as i16 * 5)));
    assert_eq!(a["fahrt"]["stellwert"]["was"], "leistung");
    r.s.ok(json!({ "art": "stelle", "stufen": 2 }));
    r.fahre(3.0, 85.0);
    assert_eq!(r.ziel, Some((ftp / 10.0).round() as i16 * 5 + 10));
    // Wer absteigt, wird entlastet wie immer; nach einem Absturz geht es frei weiter.
    assert_eq!(r.fahre(20.0, 0.0)["fahrt"]["pausiert"], "stillstand");
    assert_eq!(r.ziel, None);
    r.s.starte();
    let a = r.s.tu("fortsetzen")["ansicht"].clone();
    assert_eq!((a["fahrt"]["titel"].as_str(), a["fahrt"]["workout"].is_null()), (Some("Workout geschafft"), true));
    let id = r.s.tu("beenden")["ansicht"]["zuletzt"].as_str().unwrap().to_string();
    let w = r.s.mit_id("auswertung", &id);
    assert_eq!(w["runden"].as_array().unwrap().len(), 2, "Workout und freies Weiterfahren getrennt");
}

#[test]
fn leistung_wird_auf_wunsch_geglaettet() {
    let mut r = Rad::neu(json!([block(60, 0.8, None), block(600, 0.8, None)]));
    let profil = r.s.tu("takt")["ansicht"]["profil"].clone();
    assert_eq!(profil["mittel_s"], 3);
    let schwanken = |r: &mut Rad, s: u32| -> Vec<f64> {
        (0..s).map(|i| {
            r.pedal = if i % 2 == 0 { 0.8 } else { 1.2 };
            r.fahre(1.0, 85.0)["werte"]["leistung"].as_f64().unwrap()
        }).collect()
    };
    let spanne = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min);
    los(&mut r.s, "w");
    schwanken(&mut r, 15);
    let kurz = spanne(&schwanken(&mut r, 14));
    let mut p = profil.clone();
    p["mittel_s"] = json!(10);
    r.s.ok(json!({ "art": "profil", "profil": p.clone() }));
    let lang = spanne(&schwanken(&mut r, 14));
    assert!(kurz > 20.0 && lang < kurz / 2.0, "3 s: {kurz}, 10 s: {lang}");
    // Ein neuer Abschnitt beginnt mit eigener Leistung statt mit dem Rest des alten.
    r.pedal = 0.5;
    r.fahre(20.0, 85.0);
    r.pedal = 1.0;
    r.s.tu("ueberspringen");
    let a = r.fahre(4.0, 85.0);
    let (ist, ziel) = (a["werte"]["leistung"].as_f64().unwrap(), r.ziel.unwrap() as f64);
    assert!((ist - ziel).abs() < 12.0, "{ist} statt {ziel}");
    for falsch in [0, 31] {
        p["mittel_s"] = json!(falsch);
        assert_ne!(r.s.roh(json!({ "art": "profil", "profil": p.clone() }))["fehler"], Value::Null);
    }
    // Aufgezeichnet wird unverändert jede Sekunde.
    let id = r.s.tu("beenden")["ansicht"]["zuletzt"].as_str().unwrap().to_string();
    let w = r.s.mit_id("auswertung", &id);
    assert!(w["werte"]["leistung_max"].as_f64().unwrap() > 235.0, "{}", w["werte"]);
}

#[test]
fn musik_in_der_app() {
    let befehle = |s: &mut Stand| -> Vec<Value> { std::mem::take(&mut s.wirkungen).into_iter().filter(|w| w["art"] == "musik").map(|w| w["befehl"].clone()).collect() };
    let mut s = Stand::neu();
    assert!(s.tu("takt")["ansicht"]["musik"].is_null(), "im Browser gibt es keine Musik");
    let start = |s: &mut Stand| {
        let e: Vec<_> = s.speicher.iter().map(|((t, k), w)| json!([t, k, w])).collect();
        s.ok(json!({ "art": "start", "bluetooth": true, "musik": true, "zone_min": 60, "eintraege": e }));
    };
    start(&mut s);
    assert_eq!(s.warte(5.0)["musik"]["verbunden"], false);
    assert!(befehle(&mut s).is_empty(), "ungefragt sieht die App nie nach, was läuft");
    s.ok(json!({ "art": "musik_verbinden", "an": true }));
    s.warte(5.0);
    assert_eq!(befehle(&mut s), [json!({ "was": "stand" })], "wartet auf die Antwort");
    let titel = json!({ "name": "T", "interpret": "I", "bild": "https://example.com/x.jpg", "dauer_s": 200.0 });
    let r = s.ok(json!({ "art": "musik_stand", "stand": { "lage": "laeuft", "titel": titel, "position_s": 3.0, "lautstaerke": 40, "vor": true } }));
    assert_eq!((&r["ansicht"]["musik"]["titel"]["name"], &r["ansicht"]["musik"]["titel"]["bild"]), (&json!("T"), &Value::Null));
    s.ok(json!({ "art": "musik", "wunsch": "lauter" }));
    s.ok(json!({ "art": "musik", "wunsch": "naechster" }));
    assert_eq!(befehle(&mut s), [json!({ "was": "lautstaerke", "prozent": 50 }), json!({ "was": "naechster" })]);
    // Bleibt nach einem Neustart verbunden
    start(&mut s);
    assert_eq!((&s.warte(1.0)["musik"]["verbunden"], &s.warte(1.0)["musik"]["sichtbar"]), (&json!(true), &json!(false)), "verbunden, aber es läuft nichts");
    assert_eq!(befehle(&mut s).len(), 1);
}
#[test]
fn sprache_folgt_dem_system_und_der_wahl() {
    let mut s = Stand::neu();
    let start = |sprache: &str| json!({ "art": "start", "sprache": sprache, "bluetooth": true, "zone_min": 60, "eintraege": [] });
    assert_eq!(s.ok(start("de-AT"))["ansicht"]["sprache"], "de");
    // Was es nicht gibt, wird Englisch.
    assert_eq!(s.ok(start("nl"))["ansicht"]["sprache"], "en");
    assert_eq!(s.ok(start("it-IT"))["ansicht"]["sprache"], "it");
    let a = s.ok(json!({ "art": "demo", "an": true }))["ansicht"].clone();
    assert_eq!(a["geraete"][0]["name"], "Rullo demo");
    let fahrt = s.tu("frei_fahren")["ansicht"]["fahrt"].clone();
    assert_eq!(fahrt["titel"], "Uscita libera");

    // Die Wahl im Profil geht vor und wirkt sofort, auch mitten in der Fahrt.
    let mut p = a["profil"].clone();
    p["sprache"] = json!("fr");
    let a = s.ok(json!({ "art": "profil", "profil": p }))["ansicht"].clone();
    assert_eq!((&a["sprache"], &a["geraete"][0]["name"], &a["fahrt"]["titel"]), (&json!("fr"), &json!("Home-trainer démo"), &json!("Sortie libre")));
    assert_eq!(s.roh(json!({ "art": "frei_fahren" }))["fehler"], "Une sortie est déjà en cours.");
    p["sprache"] = json!("tlh");
    assert_eq!(s.roh(json!({ "art": "profil", "profil": p }))["fehler"], "Langue inconnue.");
    // Nach dem Neustart gilt sie weiter.
    s.starte();
    assert_eq!(s.tu("takt")["ansicht"]["sprache"], "fr");
}

/// Am Fernseher meldet sich Bluetooth erst nach dem Start; bekannte Geräte dürfen dann nicht in einer Frist hängen.
#[test]
fn bekannte_geraete_verbinden_sobald_bluetooth_angeht() {
    let mut s = Stand::default();
    let geraet = json!({ "id": "t1", "name": "Trainer", "dienste": [0x1826] }).to_string();
    s.ok(json!({ "art": "start", "bluetooth": false, "zone_min": 60, "eintraege": [["geraete", "t1", geraet]] }));
    s.warte(1.0);
    assert!(s.wirkungen.iter().all(|w| w["art"] != "verbinde"));
    s.ok(json!({ "art": "bluetooth", "an": true }));
    s.warte(1.0);
    assert!(s.wirkungen.contains(&json!({ "art": "verbinde", "id": "t1" })));
}

#[test]
fn trittfrequenz_ziel_und_tempo_aus_der_leistung() {
    let mut r = Rad::neu(json!([block(300, 0.8, Some(90)), block(60, 0.8, Some(105)), block(60, 0.8, None)]));
    los(&mut r.s, "w");
    let a = r.fahre(200.0, 92.0);
    let f = &a["fahrt"];
    assert_eq!((&f["ziel_tf"], &f["abweichung_tf"], &f["danach"]["tf"]), (&json!(90), &json!("im_ziel"), &json!(105)));
    let a = r.fahre(5.0, 80.0);
    assert_eq!(a["fahrt"]["abweichung_tf"], "zu_niedrig");
    let a = r.fahre(5.0, 99.0);
    assert_eq!(a["fahrt"]["abweichung_tf"], "zu_hoch");
    // 200 W und 75 kg sind in der Ebene gut 34 km/h, egal wie schnell die Rolle dreht.
    let v = a["werte"]["tempo"].as_f64().unwrap();
    assert!((32.0..37.0).contains(&v), "{v} km/h bei {}", a["werte"]["leistung"]);
    r.s.tu("pause");
    let a = r.s.warte(1.0);
    assert_eq!((&a["fahrt"]["abweichung_tf"], &a["werte"]["tempo"]), (&Value::Null, &json!(0.0)));
    r.s.tu("weiter");
    r.s.tu("ueberspringen");
    r.s.tu("ueberspringen");
    let a = r.fahre(5.0, 90.0);
    assert_eq!((&a["fahrt"]["ziel_tf"], &a["fahrt"]["abweichung_tf"]), (&Value::Null, &Value::Null));
}

#[test]
fn trittfrequenz_aendert_das_tempo_nicht() {
    // Im festen Gang dreht die Rolle bei 125 rpm mit 62 km/h, bei 80 rpm mit 40. Die Leistung bleibt gleich.
    let mut r = Rad::neu(json!([block(1800, 0.8, None)]));
    r.rolle = 0.5;
    los(&mut r.s, "w");
    r.fahre(240.0, 80.0);
    for rpm in [80.0, 100.0, 125.0] {
        let a = r.fahre(60.0, rpm);
        let v = a["werte"]["tempo"].as_f64().unwrap();
        assert_eq!(a["werte"]["leistung"], 200.0, "{rpm} rpm");
        assert!((34.0..35.0).contains(&v), "{v} km/h bei {rpm} rpm");
    }
}
