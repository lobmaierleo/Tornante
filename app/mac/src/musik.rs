//! Steuert die Spotify-App auf diesem Mac über Apple-Events, wie sie Spotifys Skript-Wörterbuch beschreibt.
//! Ohne Konto und ohne Netz. macOS fragt beim ersten Mal, ob die App das darf; so lange wartet nur dieser Faden.

use objc2::rc::{autoreleasepool, Retained};
use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSAppleEventDescriptor as Wert, NSAppleEventSendOptions, NSString};
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Sender};

const SPOTIFY: &str = "com.spotify.client";
const FRIST_S: f64 = 5.0;
/// errAEEventNotPermitted und errAEEventWouldRequireUserConsent
const VERBOTEN: [isize; 2] = [-1743, -1744];

/// Die Antwort hatte nicht die erwartete Form.
const UNKLAR: isize = 0;

type Ergebnis = Result<Retained<Wert>, isize>;

const fn code(c: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*c)
}
/// „Eigenschaft x von y“; ohne Behälter gehört sie der App selbst.
fn eigenschaft(name: &[u8; 4], von: Option<&Wert>) -> Ergebnis {
    let r = Wert::recordDescriptor();
    let app = Wert::nullDescriptor();
    r.setDescriptor_forKeyword(&Wert::descriptorWithTypeCode(code(b"prop")), code(b"want"));
    r.setDescriptor_forKeyword(&Wert::descriptorWithEnumCode(code(b"prop")), code(b"form"));
    r.setDescriptor_forKeyword(&Wert::descriptorWithTypeCode(code(name)), code(b"seld"));
    r.setDescriptor_forKeyword(von.unwrap_or(&app), code(b"from"));
    r.coerceToDescriptorType(code(b"obj ")).ok_or(UNKLAR)
}
fn ereignis(ziel: &Wert, klasse: &[u8; 4], art: &[u8; 4]) -> Retained<Wert> {
    Wert::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(code(klasse), code(art), Some(ziel), -1, 0)
}
fn sende(e: &Wert) -> Ergebnis {
    let antwort = e.sendEventWithOptions_timeout_error(NSAppleEventSendOptions::DefaultOptions, FRIST_S).map_err(|f| f.code())?;
    match antwort.paramDescriptorForKeyword(code(b"errn")).map_or(0, |f| f.int32Value()) {
        0 => Ok(antwort),
        f => Err(f as isize),
    }
}
fn lies(ziel: &Wert, was: &Wert) -> Ergebnis {
    let e = ereignis(ziel, b"core", b"getd");
    e.setParamDescriptor_forKeyword(was, code(b"----"));
    sende(&e)?.paramDescriptorForKeyword(code(b"----")).ok_or(UNKLAR)
}

#[derive(Default)]
struct Spotify {
    /// Kennung und Angaben des letzten Titels; nur bei einem neuen wird alles gelesen.
    titel: Option<(String, Value)>,
}
impl Spotify {
    fn ziel() -> Option<Retained<Wert>> {
        // Über die laufende App adressiert, damit eine Abfrage Spotify nie von selbst startet.
        let laufend = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(SPOTIFY));
        laufend.iter().next().map(|a| Wert::descriptorWithProcessIdentifier(a.processIdentifier()))
    }
    fn wirke(&mut self, befehl: &Value) -> Value {
        let was = befehl["was"].as_str().unwrap_or_default();
        if was == "oeffnen" {
            // -g: im Hintergrund, das Training bleibt vorn.
            let _ = std::process::Command::new("/usr/bin/open").args(["-g", "-b", SPOTIFY]).status();
        }
        let Some(ziel) = Self::ziel() else {
            let da = NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(SPOTIFY)).is_some();
            return json!({ "lage": if da { "aus" } else { "fehlt" } });
        };
        let r = match was {
            "umschalten" => sende(&ereignis(&ziel, b"spfy", b"PlPs")).map(drop),
            "naechster" => sende(&ereignis(&ziel, b"spfy", b"Next")).map(drop),
            "voriger" => sende(&ereignis(&ziel, b"spfy", b"Prev")).map(drop),
            "lautstaerke" => Self::stelle_lautstaerke(&ziel, befehl["prozent"].as_i64().unwrap_or(50).clamp(0, 100) as i32),
            _ => Ok(()),
        };
        match r.and_then(|_| self.stand(&ziel)) {
            Ok(s) => s,
            Err(f) if VERBOTEN.contains(&f) => json!({ "lage": "verweigert" }),
            // Spotify startet oder beendet sich gerade.
            Err(_) => json!({ "lage": "aus" }),
        }
    }
    fn stelle_lautstaerke(ziel: &Wert, prozent: i32) -> Result<(), isize> {
        let e = ereignis(ziel, b"core", b"setd");
        e.setParamDescriptor_forKeyword(&*eigenschaft(b"pVol", None)?, code(b"----"));
        e.setParamDescriptor_forKeyword(&Wert::descriptorWithInt32(prozent), code(b"data"));
        sende(&e).map(drop)
    }
    fn stand(&mut self, ziel: &Wert) -> Result<Value, isize> {
        let app = |n: &[u8; 4]| lies(ziel, &*eigenschaft(n, None)?);
        let lautstaerke = app(b"pVol")?.int32Value().clamp(0, 100);
        let zustand = app(b"pPlS")?.enumCodeValue();
        let titel = eigenschaft(b"pTrk", None)?;
        let text = |n: &[u8; 4]| -> Option<String> { Some(lies(ziel, &*eigenschaft(n, Some(&titel)).ok()?).ok()?.stringValue()?.to_string()) };
        // Ohne geladenen Titel antwortet Spotify hier mit einem Fehler.
        let Some(id) = text(b"ID  ").filter(|id| !id.is_empty() && zustand != code(b"kPSS")) else {
            return Ok(json!({ "lage": "leer", "lautstaerke": lautstaerke }));
        };
        if self.titel.as_ref().is_none_or(|t| t.0 != id) {
            // Entgegen dem Wörterbuch in Millisekunden.
            let dauer = eigenschaft(b"pDur", Some(&titel)).and_then(|d| lies(ziel, &d)).map_or(0.0, |d| d.doubleValue() / 1000.0);
            let angaben = json!({ "name": text(b"pnam").unwrap_or_default(), "interpret": text(b"pArt").unwrap_or_default(), "bild": text(b"aUrl"), "dauer_s": dauer });
            self.titel = Some((id, angaben));
        }
        Ok(json!({
            "lage": if zustand == code(b"kPSP") { "laeuft" } else { "pause" },
            "titel": self.titel.as_ref().map(|t| &t.1),
            "position_s": app(b"pPos")?.doubleValue().max(0.0),
            "lautstaerke": lautstaerke,
        }))
    }
}

/// Nimmt Befehle an und meldet nach jedem genau einen Stand.
pub fn starte(melde: impl Fn(Value) + Send + 'static) -> std::io::Result<Sender<Value>> {
    let (s, r) = channel::<Value>();
    std::thread::Builder::new().name("musik".into()).spawn(move || {
        let mut spotify = Spotify::default();
        for befehl in r {
            let stand = autoreleasepool(|_| spotify.wirke(&befehl));
            melde(json!({ "art": "musik_stand", "stand": stand }));
        }
    })?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ereignis_wie_von_applescript() {
        let ziel = Wert::currentProcessDescriptor();
        let titel = eigenschaft(b"pTrk", None).unwrap();
        let e = ereignis(&ziel, b"core", b"getd");
        e.setParamDescriptor_forKeyword(&eigenschaft(b"pnam", Some(&titel)).unwrap(), code(b"----"));
        // „name of current track“
        let o = e.paramDescriptorForKeyword(code(b"----")).unwrap();
        assert_eq!((e.eventClass(), e.eventID(), o.descriptorType()), (code(b"core"), code(b"getd"), code(b"obj ")));
        let teil = |o: &Wert, k: &[u8; 4]| o.descriptorForKeyword(code(k)).unwrap();
        assert_eq!((teil(&o, b"want").typeCodeValue(), teil(&o, b"form").enumCodeValue(), teil(&o, b"seld").typeCodeValue()), (code(b"prop"), code(b"prop"), code(b"pnam")));
        let von = teil(&o, b"from");
        assert_eq!((von.descriptorType(), teil(&von, b"seld").typeCodeValue(), teil(&von, b"from").descriptorType()), (code(b"obj "), code(b"pTrk"), code(b"null")));
    }
}
