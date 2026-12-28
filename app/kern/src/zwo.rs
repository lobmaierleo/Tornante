//! Import und Export von ZWO-Dateien (XML). Unbekannte Elemente werden übersprungen und gemeldet.
//!
//! Das Format kennt keine Steigung. Beim Import zählen die Attribute `Slope`, `Incline` und `Grade` (Prozent), mit
//! `Low` und `High` am Ende auch als Rampe. Exportiert wird eine Steigung als `FreeRide` mit `Slope`:
//! Apps, die das Attribut nicht kennen, machen daraus einen freien Abschnitt.

use crate::sprache::{t, tf};
use crate::workout::*;
use roxmltree::{Document, Node};

#[derive(Debug)]
pub struct Import {
    pub workout: Workout,
    pub uebersprungen: Vec<String>,
}

const HOECHSTGROESSE: usize = 5 * 1024 * 1024;

pub fn importiere(text: &str, id: String, dateiname: &str) -> Result<Import, String> {
    if text.len() > HOECHSTGROESSE {
        return Err(t("Die Datei ist zu groß für ein Workout.").into());
    }
    let dok = Document::parse(text.trim_start_matches('\u{feff}').trim_start()).map_err(|_| t("Das ist keine lesbare ZWO-Datei.").to_string())?;
    let wurzel = dok.root_element();
    if !wurzel.has_tag_name("workout_file") {
        return Err(t("Das ist keine ZWO-Datei: Das Element „workout_file“ fehlt.").into());
    }
    let kind = |n: &str| wurzel.children().find(|k| k.tag_name().name().eq_ignore_ascii_case(n));
    let inhalt = |n: &str| kind(n).and_then(|k| k.text()).map(str::trim).filter(|t| !t.is_empty());
    if inhalt("sportType").is_some_and(|s| !s.eq_ignore_ascii_case("bike")) {
        return Err(t("Das Workout ist nicht fürs Radfahren.").into());
    }
    let plan = kind("workout").ok_or(t("Die Datei enthält kein Workout."))?;

    let mut bloecke = vec![];
    let mut uebersprungen = vec![];
    for n in plan.children().filter(Node::is_element) {
        let ab = bloecke.len();
        abschnitt(n, &mut bloecke, &mut uebersprungen)?;
        if bloecke.len() > ab {
            verteile_texte(n, &mut bloecke[ab..]);
        }
    }
    benenne(&mut bloecke);
    let ohne_endung = dateiname.rsplit_once('.').map_or(dateiname, |(a, _)| a).trim();
    let name = inhalt("name").unwrap_or(if ohne_endung.is_empty() { t("Importiertes Workout") } else { ohne_endung });
    let workout = Workout {
        id,
        name: kuerze(name, 120),
        beschreibung: kuerze(inhalt("description").unwrap_or(t("Aus einer ZWO-Datei importiert.")), 1000),
        importiert: true,
        eigen: false, fest_ftp: None,
        bloecke,
    };
    workout.pruefe()?;
    Ok(Import { workout, uebersprungen })
}

fn kuerze(t: &str, n: usize) -> String {
    t.chars().take(n).collect()
}
fn zahl(n: Node, namen: &[&str]) -> Result<Option<f64>, String> {
    for a in n.attributes() {
        if namen.iter().any(|x| a.name().eq_ignore_ascii_case(x)) {
            return a.value().trim().parse::<f64>().ok().filter(|z| z.is_finite()).map(Some).ok_or_else(|| tf("Unlesbarer Wert „{}“ in {}.", &[&kuerze(a.value(), 30), &n.tag_name().name()]));
        }
    }
    Ok(None)
}
fn dauer(n: Node, namen: &[&str]) -> Result<u32, String> {
    match zahl(n, namen)? {
        Some(d) if (0.5..=86_400.0).contains(&d) => Ok(d.round() as u32),
        _ => Err(tf("Im Abschnitt {} fehlt eine gültige Dauer.", &[&n.tag_name().name()])),
    }
}
/// Einzelwert oder Mittel aus unterem und oberem Wert.
fn leistung(n: Node, einzeln: &[&str], unten: &str, oben: &str) -> Result<Option<f64>, String> {
    if let Some(p) = zahl(n, einzeln)? {
        return Ok(Some(p));
    }
    Ok(match (zahl(n, &[unten])?, zahl(n, &[oben])?) {
        (Some(a), Some(b)) => Some((a + b) / 2.0),
        (a, b) => a.or(b),
    })
}

/// Steigung in Prozent am Anfang und am Ende.
fn steigung(n: Node) -> Result<Option<[f64; 2]>, String> {
    if let Some(s) = zahl(n, &["Slope", "Incline", "Grade"])? {
        return Ok(Some([s, s]));
    }
    let (a, b) = (zahl(n, &["SlopeLow", "InclineLow", "GradeLow"])?, zahl(n, &["SlopeHigh", "InclineHigh", "GradeHigh"])?);
    Ok(a.or(b).map(|x| [a.unwrap_or(x), b.unwrap_or(x)]))
}

fn abschnitt(n: Node, aus: &mut Vec<Block>, uebersprungen: &mut Vec<String>) -> Result<(), String> {
    let name = n.tag_name().name();
    let fehlt = || tf("Im Abschnitt {} fehlt die Leistung.", &[&name]);
    let tf = zahl(n, &["Cadence"])?.filter(|c| (20.0..=200.0).contains(c)).map(|c| c.round() as u16);
    let block = |dauer, art, l: Option<[f64; 2]>, trittfrequenz| Block { dauer, art, leistung: l, steigung: None, trittfrequenz, texte: vec![] };
    let art = name.to_ascii_lowercase();
    if let Some(s) = steigung(n)?.filter(|_| ["steadystate", "solidstate", "warmup", "cooldown", "ramp", "freeride"].contains(&art.as_str())) {
        if zahl(n, &["Power", "PowerLow", "PowerHigh"])?.is_none() {
            let art = match art.as_str() {
                "warmup" => Blockart::Einfahren,
                "cooldown" => Blockart::Ausfahren,
                _ => Blockart::Fahren,
            };
            aus.push(Block { steigung: Some(s), ..block(dauer(n, &["Duration"])?, art, None, tf) });
            return Ok(());
        }
        // Beides zugleich kann kein Trainer halten; die Leistung geht vor.
        uebersprungen.push(t("Steigung neben einer Zielleistung").into());
    }
    match art.as_str() {
        "steadystate" | "solidstate" => {
            let p = leistung(n, &["Power"], "PowerLow", "PowerHigh")?.ok_or_else(fehlt)?;
            aus.push(block(dauer(n, &["Duration"])?, Blockart::Fahren, Some([p, p]), tf));
        }
        art @ ("warmup" | "cooldown" | "ramp") => {
            let einzeln = zahl(n, &["Power"])?;
            let a = zahl(n, &["PowerLow"])?.or(einzeln).ok_or_else(fehlt)?;
            let b = zahl(n, &["PowerHigh"])?.or(einzeln).unwrap_or(a);
            // Beim Ausfahren notieren Dateien Anfang und Ende uneinheitlich; es geht immer abwärts.
            let (art, l) = match art {
                "warmup" => (Blockart::Einfahren, [a, b]),
                "cooldown" => (Blockart::Ausfahren, [a.max(b), a.min(b)]),
                _ => (Blockart::Fahren, [a, b]),
            };
            aus.push(block(dauer(n, &["Duration"])?, art, Some(l), tf));
        }
        "intervalst" => {
            let mal = zahl(n, &["Repeat"])?.unwrap_or(1.0);
            if !(1.0..=500.0).contains(&mal) {
                return Err(t("Die Zahl der Wiederholungen ist ungültig.").into());
            }
            let an = leistung(n, &["OnPower", "PowerOn"], "PowerOnLow", "PowerOnHigh")?.ok_or_else(fehlt)?;
            let ab = leistung(n, &["OffPower", "PowerOff"], "PowerOffLow", "PowerOffHigh")?.ok_or_else(fehlt)?;
            let tf_ab = zahl(n, &["CadenceResting"])?.filter(|c| (20.0..=200.0).contains(c)).map(|c| c.round() as u16);
            let (d_an, d_ab) = (dauer(n, &["OnDuration"])?, dauer(n, &["OffDuration"])?);
            for _ in 0..mal as u32 {
                aus.push(block(d_an, Blockart::Intervall, Some([an, an]), tf));
                aus.push(block(d_ab, Blockart::Pause, Some([ab, ab]), tf_ab));
            }
        }
        "freeride" | "maxeffort" => aus.push(block(dauer(n, &["Duration"])?, Blockart::Frei, None, tf)),
        "textevent" => {}
        _ => uebersprungen.push(kuerze(name, 40)),
    }
    Ok(())
}

/// Hinweistexte zählen ab Beginn des Elements; bei Wiederholungen gehören sie in den passenden Teilblock.
fn verteile_texte(n: Node, bloecke: &mut [Block]) {
    for t in n.children().filter(|k| k.tag_name().name().eq_ignore_ascii_case("textevent")) {
        let Some(text) = t.attributes().find(|a| a.name().eq_ignore_ascii_case("message")).map(|a| a.value().trim()).filter(|t| !t.is_empty()) else { continue };
        let mut ab = zahl(t, &["timeoffset"]).ok().flatten().unwrap_or(0.0).max(0.0) as u32;
        for b in bloecke.iter_mut() {
            if ab < b.dauer {
                b.texte.push((ab, kuerze(text, 200)));
                break;
            }
            ab -= b.dauer;
        }
    }
}

/// Einzelne harte Abschnitte als Intervall kennzeichnen: mindestens 76 % und deutlich über einem Nachbarn.
fn benenne(b: &mut [Block]) {
    let ende = |x: &Block, i: usize| x.leistung.map_or(0.5, |l| l[i]);
    let harte: Vec<bool> = (0..b.len())
        .map(|i| {
            let Some([a, e]) = b[i].leistung else { return false };
            let m = (a + e) / 2.0;
            let davor = i.checked_sub(1).map_or(m, |j| ende(&b[j], 1));
            let danach = b.get(i + 1).map_or(m, |x| ende(x, 0));
            m >= 0.76 && (m - davor >= 0.1 || m - danach >= 0.1)
        })
        .collect();
    for (x, h) in b.iter_mut().zip(harte) {
        if x.art == Blockart::Fahren && h {
            x.art = Blockart::Intervall;
        }
    }
}

fn xml(t: &str) -> String {
    t.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            c => c.to_string(),
        })
        .collect()
}
pub fn exportiere(w: &Workout) -> String {
    let mut plan = String::new();
    let mut element = |kopf: String, texte: Vec<(u32, &str)>| {
        if texte.is_empty() {
            plan += &format!("    <{kopf}/>\n");
        } else {
            let name = kopf.split(' ').next().unwrap_or_default();
            plan += &format!("    <{kopf}>\n");
            for (ab, t) in texte {
                plan += &format!("      <textevent timeoffset=\"{ab}\" message=\"{}\"/>\n", xml(t));
            }
            plan += &format!("    </{name}>\n");
        }
    };
    let tritt = |name: &str, b: &Block| b.trittfrequenz.map_or(String::new(), |t| format!(" {name}=\"{t}\""));
    let fest = |b: &Block, art: Blockart| b.leistung.filter(|[a, e]| b.art == art && a == e).map(|l| l[0]);
    for g in crate::entwurf::gruppiere(&w.bloecke) {
        if let [an, ab] = &g.bloecke[..] {
            if let (Some(p), Some(q), true) = (fest(an, Blockart::Intervall), fest(ab, Blockart::Pause), g.mal > 1) {
                let kopf = format!("IntervalsT Repeat=\"{}\" OnDuration=\"{}\" OffDuration=\"{}\" OnPower=\"{p}\" OffPower=\"{q}\"{}{}", g.mal, an.dauer, ab.dauer, tritt("Cadence", an), tritt("CadenceResting", ab));
                let runde = an.dauer + ab.dauer;
                let texte = (0..g.mal).flat_map(|i| {
                    let ab_an = an.texte.iter().map(move |(s, t)| (i * runde + s, t.as_str()));
                    ab_an.chain(ab.texte.iter().map(move |(s, t)| (i * runde + an.dauer + s, t.as_str())))
                });
                element(kopf, texte.collect());
                continue;
            }
        }
        for b in (0..g.mal).flat_map(|_| &g.bloecke) {
            let d = b.dauer;
            let kopf = match (b.leistung, b.steigung) {
                (Some([a, e]), _) if a == e && !matches!(b.art, Blockart::Einfahren | Blockart::Ausfahren) => format!("SteadyState Duration=\"{d}\" Power=\"{a}\""),
                (Some([a, e]), _) => {
                    let name = match b.art {
                        Blockart::Einfahren => "Warmup",
                        // Ansteigend ausfahren kennt der Import nicht, dann ist es eine Rampe.
                        Blockart::Ausfahren if a >= e => "Cooldown",
                        _ => "Ramp",
                    };
                    format!("{name} Duration=\"{d}\" PowerLow=\"{a}\" PowerHigh=\"{e}\"")
                }
                (None, Some([a, e])) if a == e => format!("FreeRide Duration=\"{d}\" Slope=\"{a}\""),
                (None, Some([a, e])) => format!("FreeRide Duration=\"{d}\" SlopeLow=\"{a}\" SlopeHigh=\"{e}\""),
                (None, None) => format!("FreeRide Duration=\"{d}\""),
            };
            element(kopf + &tritt("Cadence", b), b.texte.iter().map(|(s, t)| (*s, t.as_str())).collect());
        }
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<workout_file>\n  <author>Tornante</author>\n  <name>{}</name>\n  <description>{}</description>\n  <sportType>bike</sportType>\n  <workout>\n{plan}  </workout>\n</workout_file>\n", xml(&w.name), xml(&w.beschreibung))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATEI: &str = r#"<?xml version="1.0"?>
<workout_file><author>Test</author><name>Ärger &amp; Spaß</name><description>Probe</description><sportType>bike</sportType>
<workout>
 <Warmup Duration="600" PowerLow="0.45" PowerHigh="0.75"/>
 <IntervalsT Repeat="3" OnDuration="240" OffDuration="180" OnPower="1.12" OffPower="0.5" Cadence="95" CadenceResting="80">
   <textevent timeoffset="430" message="Zweites Intervall"/>
 </IntervalsT>
 <SteadyState Duration="300.0" Power="0.65"/><SteadyState Duration="600" Power="0.95"/>
 <FreeRide Duration="120" FlatRoad="1"/><Tanzen Duration="5"/>
 <Cooldown Duration="300" PowerLow="0.35" PowerHigh="0.6"/>
</workout></workout_file>"#;

    #[test]
    fn vollstaendige_datei() {
        let i = importiere(DATEI, "x".into(), "a.zwo").unwrap();
        let w = i.workout;
        assert_eq!((w.name.as_str(), w.dauer(), w.bloecke.len()), ("Ärger & Spaß", 600 + 3 * 420 + 300 + 600 + 120 + 300, 11));
        assert_eq!(w.bloecke[1].trittfrequenz, Some(95));
        assert_eq!(w.bloecke[3].texte, [(10, "Zweites Intervall".to_string())]);
        assert_eq!((w.bloecke[7].art, w.bloecke[8].art), (Blockart::Fahren, Blockart::Intervall));
        assert_eq!(w.bloecke[9].leistung, None);
        assert_eq!(w.bloecke[10].leistung, Some([0.6, 0.35]), "Ausfahren geht abwärts");
        assert_eq!(i.uebersprungen, ["Tanzen"]);
    }
    #[test]
    fn steigung_und_export() {
        let datei = r#"<workout_file><name>Berg "A" &amp; B</name><workout><SteadyState Duration="60" Slope="4.5" Cadence="70"/><Ramp Duration="60" SlopeLow="0" SlopeHigh="6"/>
          <SteadyState Duration="60" Power="0.7" Incline="3"/><FreeRide Duration="30" FlatRoad="1"><textevent timeoffset="5" message="a &lt; b"/></FreeRide></workout></workout_file>"#;
        let i = importiere(datei, "x".into(), "").unwrap();
        let b = &i.workout.bloecke;
        assert_eq!((b[0].steigung, b[0].leistung, b[1].steigung), (Some([4.5, 4.5]), None, Some([0.0, 6.0])));
        assert_eq!((b[2].steigung, b[2].leistung, b[3].steigung), (None, Some([0.7, 0.7]), None));
        assert_eq!(i.uebersprungen.len(), 1);
        assert!(importiere(&datei.replace("4.5", "45"), "x".into(), "").is_err());
        let ohne_art = |b: &[Block]| b.iter().map(|b| (b.dauer, b.leistung, b.steigung, b.trittfrequenz, b.texte.clone())).collect::<Vec<_>>();
        let voll = importiere(DATEI, "x".into(), "").unwrap().workout;
        for w in crate::workout::beispiele().iter().chain([&i.workout, &voll]) {
            let zurueck = importiere(&exportiere(w), "y".into(), "").unwrap_or_else(|f| panic!("{}: {f}", w.name));
            assert_eq!((&zurueck.workout.name, ohne_art(&zurueck.workout.bloecke)), (&w.name, ohne_art(&w.bloecke)));
            assert!(zurueck.uebersprungen.is_empty());
        }
    }
    #[test]
    fn fehlerhafte_dateien() {
        let mit = |x: &str| importiere(&format!("<workout_file><workout>{x}</workout></workout_file>"), "x".into(), "a.zwo").map(|i| i.workout.name);
        assert_eq!(mit(r#"<SteadyState Duration="60" Power="0.5"/>"#).unwrap(), "a", "Name aus dem Dateinamen");
        for x in ["", r#"<SteadyState Power="0.5"/>"#, r#"<SteadyState Duration="60"/>"#, r#"<SteadyState Duration="60" Power="250"/>"#, r#"<SteadyState Duration="60" Power="abc"/>"#, r#"<SteadyState Duration="-3" Power="1"/>"#, r#"<IntervalsT Repeat="99999999" OnDuration="1" OffDuration="1" OnPower="1" OffPower="1"/>"#] {
            assert!(mit(x).is_err(), "{x}");
        }
        assert!(importiere("kein xml", "x".into(), "").is_err());
        assert!(importiere("<gpx/>", "x".into(), "").is_err());
        assert!(importiere("<workout_file><sportType>run</sportType><workout/></workout_file>", "x".into(), "").is_err());
    }
}
