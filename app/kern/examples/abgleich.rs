//! `eingaben` schreibt ein Drehbuch (jetzt, Uhrzeit, Eingabe), ohne Argument spielt es das Drehbuch
//! von der Standardeingabe ab und gibt jede Antwort aus. `pruefung/abgleich.mjs` macht dasselbe mit WebAssembly.
use kern::{app::App, workout::Workout};
use std::io::{BufRead, Write};

fn drehbuch(aus: &mut impl Write) {
    let mut ms = 0.0f64;
    let mut z = |ms: f64, e: &str| writeln!(aus, "{ms}\t{}\t{e}", 1_798_300_000_123.0 + ms).unwrap();
    let beispiele: Vec<Workout> = serde_json::from_str(include_str!("../tests/daten/workouts.json")).unwrap();
    let eintraege: Vec<_> = beispiele.iter().map(|w| ("workouts", &w.id, serde_json::to_string(w).unwrap())).collect();
    z(ms, &serde_json::json!({ "art": "start", "bluetooth": true, "zone_min": 60, "eintraege": eintraege }).to_string());
    z(ms, r#"{"art":"gruppe_speichern","alt":null,"name":" Härte ","workouts":["vo2max-5x4","vo2max-6x3","fehlt"]}"#);
    z(ms, r#"{"art":"bibliothek","gruppe":"Härte"}"#);
    z(ms, r#"{"art":"importiere","dateiname":"ä.zwo","text":"<workout_file><name>Größe</name><workout><Warmup Duration='61' PowerLow='0.333' PowerHigh='0.777'/><FreeRide Duration='30'/><IntervalsT Repeat='3' OnDuration='17' OffDuration='11' OnPower='1.234' OffPower='0.456'/></workout></workout_file>"}"#);
    z(ms, r#"{"art":"demo","an":true}"#);
    let mut ids: Vec<String> = beispiele.into_iter().map(|w| w.id).collect();
    ids.push("import-1798300000123".into());
    for (n, id) in ids.iter().enumerate() {
        z(ms, r#"{"art":"bibliothek","suche":"e"}"#);
        z(ms, &format!(r#"{{"art":"losfahren","workout":"{id}"}}"#));
        for i in 0..1400u32 {
            // Unregelmäßige Schritte, wie sie echte Zeitgeber liefern
            ms += 250.0 + ((i * 37 + n as u32 * 11) % 97) as f64 * 1.37;
            z(ms, r#"{"art":"takt"}"#);
            match i {
                100 => z(ms, r#"{"art":"pause"}"#),
                140 => z(ms, r#"{"art":"weiter"}"#),
                200 | 700 => z(ms, r#"{"art":"ueberspringen"}"#),
                300 => z(ms, r#"{"art":"demo_schwach","sekunden":7}"#),
                400 => z(ms, r#"{"art":"stelle","stufen":-1}"#),
                500 => z(ms, r#"{"art":"demo_ausfall","geraet":"demo:puls","sekunden":9}"#),
                600 => z(ms, r#"{"art":"modus","modus":"steigung"}"#),
                650 => z(ms, r#"{"art":"stelle","stufen":3}"#),
                800 => z(ms, r#"{"art":"demo_ausfall","geraet":"demo:trainer","sekunden":3}"#),
                850 => z(ms, r#"{"art":"weiter"}"#),
                _ => {}
            }
        }
        z(ms, r#"{"art":"beenden"}"#);
        z(ms, r#"{"art":"verlauf"}"#);
    }
    // Version 1.1: Steigung, Gänge, Lenkertasten, Trainer ohne FTMS, Editor
    z(ms, r#"{"art":"geraetearten"}"#);
    z(ms, r#"{"art":"workout_entwurf","id":null}"#);
    for id in &ids {
        z(ms, &format!(r#"{{"art":"workout_entwurf","id":"{id}"}}"#));
        z(ms, &format!(r#"{{"art":"workout_export","id":"{id}"}}"#));
    }
    let entwurf = r#"{"id":null,"name":"Über Berg","beschreibung":"","gruppen":[{"mal":3,"bloecke":[{"dauer":41,"art":"fahren","leistung":null,"steigung":[1.3,7.7]},{"dauer":23,"art":"fahren","leistung":[0.613,0.877]}]},{"mal":1,"bloecke":[{"dauer":37,"art":"frei","leistung":null}]}]}"#;
    z(ms, &format!(r#"{{"art":"workout_pruefen","entwurf":{entwurf}}}"#));
    z(ms, &format!(r#"{{"art":"workout_speichern","entwurf":{entwurf}}}"#));
    let in_watt = entwurf.replacen(r#""beschreibung":"""#, r#""beschreibung":"","watt":true"#, 1);
    z(ms, &format!(r#"{{"art":"workout_pruefen","entwurf":{in_watt}}}"#));
    let id = format!("eigen-{:.0}", 1_798_300_000_123.0 + ms);
    for (n, trainer) in ["ftms", "tacx", "wahoo"].iter().enumerate() {
        z(ms, &format!(r#"{{"art":"demo","an":true,"trainer":"{trainer}"}}"#));
        z(ms, r#"{"art":"geraet_verbinden","id":"demo:click-links"}"#);
        z(ms, r#"{"art":"geraet_verbinden","id":"demo:click-rechts"}"#);
        for (runde, start) in [format!(r#"{{"art":"losfahren","workout":"{id}"}}"#), r#"{"art":"frei_fahren"}"#.to_string()].iter().enumerate() {
            z(ms, start);
            for i in 0..900u32 {
                ms += 250.0 + ((i * 41 + (n * 7 + runde) as u32 * 13) % 89) as f64 * 1.61;
                z(ms, r#"{"art":"takt"}"#);
                match i % 90 {
                    13 => z(ms, r#"{"art":"schalte","stufen":2}"#),
                    37 => z(ms, r#"{"art":"demo_tasten","tasten":[1,48]}"#),
                    61 => z(ms, r#"{"art":"schalte","stufen":-5}"#),
                    29 => z(ms, r#"{"art":"demo_click","knopf":"plus"}"#),
                    47 => z(ms, r#"{"art":"demo_click","knopf":"y"}"#),
                    77 if runde == 1 => z(ms, r#"{"art":"stelle","stufen":3}"#),
                    _ => {}
                }
                match i {
                    300 => z(ms, r#"{"art":"schreibfehler","id":"demo:trainer"}"#),
                    320 => z(ms, r#"{"art":"weiter"}"#),
                    500 if runde == 1 => z(ms, r#"{"art":"modus","modus":"widerstand"}"#),
                    _ => {}
                }
            }
            z(ms, r#"{"art":"beenden"}"#);
        }
    }
    z(ms, r#"{"art":"verlauf"}"#);
}

fn main() {
    let mut aus = std::io::BufWriter::new(std::io::stdout().lock());
    if std::env::args().nth(1).as_deref() == Some("eingaben") {
        return drehbuch(&mut aus);
    }
    let mut app = App::default();
    for zeile in std::io::stdin().lock().lines() {
        let zeile = zeile.unwrap();
        let mut t = zeile.splitn(3, '\t');
        let (jetzt, unix) = (t.next().unwrap().parse().unwrap(), t.next().unwrap().parse().unwrap());
        let antwort = app.aufruf(t.next().unwrap(), jetzt, unix);
        writeln!(aus, "{antwort}").unwrap();
    }
}
