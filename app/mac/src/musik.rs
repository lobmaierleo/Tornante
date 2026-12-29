//! Zeigt und steuert, was auf diesem Mac gerade spielt, egal in welcher App. Das weiß macOS selbst; gefragt wird es
//! über `musik.js`. Nur das Titelbild kennt das System hier nicht: Von Spotify kommt es über ein Apple-Event,
//! sonst zeigt der Player das Symbol der App.

use crate::bild;
use objc2::rc::{autoreleasepool, Retained};
use objc2::AnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSAppleEventDescriptor as Wert, NSAppleEventSendOptions, NSDictionary, NSPoint, NSRect, NSSize, NSString};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const SPOTIFY: &str = "com.spotify.client";
const FRIST_S: f64 = 5.0;
const FRIST: Duration = Duration::from_secs(5);
/// Kantenlänge des App-Symbols in Bildpunkten
const SYMBOL: f64 = 128.0;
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

/// Adresse des Titelbilds aus Spotify. macOS fragt beim ersten Mal, ob die App das darf; so lange wartet nur dieser Faden.
fn spotify_bild() -> Result<Option<String>, isize> {
    // Über die laufende App adressiert, damit die Frage Spotify nie von selbst startet.
    let laufend = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(SPOTIFY));
    let Some(app) = laufend.iter().next() else { return Ok(None) };
    let ziel = Wert::descriptorWithProcessIdentifier(app.processIdentifier());
    let titel = eigenschaft(b"pTrk", None)?;
    Ok(lies(&ziel, &*eigenschaft(b"aUrl", Some(&titel))?)?.stringValue().map(|t| t.to_string()))
}
/// Das Symbol einer App als PNG.
fn symbol(kennung: &str) -> Option<Vec<u8>> {
    let platz = NSWorkspace::sharedWorkspace();
    let ort = platz.URLForApplicationWithBundleIdentifier(&NSString::from_str(kennung))?.path()?;
    let bild = platz.iconForFile(&ort);
    let mut flaeche = NSRect::new(NSPoint::ZERO, NSSize::new(SYMBOL, SYMBOL));
    // SAFETY: `flaeche` lebt länger als der Aufruf; ohne Zeichenumgebung und Hinweise sind Nullwerte erlaubt.
    let punkte = unsafe { bild.CGImageForProposedRect_context_hints(&mut flaeche, None, None) }?;
    let punkte = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &punkte);
    // SAFETY: ein leeres Verzeichnis hat keine Werte mit falschem Typ.
    unsafe { punkte.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }.map(|d| d.to_vec())
}

/// `musik.js` in einem eigenen Prozess. Er endet, wenn seine Eingabe schließt, also auch mit der App.
struct Helfer {
    prozess: Child,
    ein: ChildStdin,
    zeilen: Receiver<String>,
}
impl Helfer {
    fn neu() -> std::io::Result<Self> {
        let mut prozess = Command::new("/usr/bin/osascript").args(["-l", "JavaScript", "-e", include_str!("musik.js")]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let (Some(ein), Some(aus)) = (prozess.stdin.take(), prozess.stdout.take()) else { return Err(std::io::ErrorKind::BrokenPipe.into()) };
        let (s, zeilen) = channel();
        std::thread::spawn(move || BufReader::new(aus).lines().map_while(Result::ok).try_for_each(|z| s.send(z)));
        Ok(Helfer { prozess, ein, zeilen })
    }
    fn frage(&mut self, befehl: &Value) -> Option<Value> {
        writeln!(self.ein, "{befehl}").ok()?;
        serde_json::from_str(&self.zeilen.recv_timeout(FRIST).ok()?).ok()
    }
}
impl Drop for Helfer {
    fn drop(&mut self) {
        let _ = self.prozess.kill();
        let _ = self.prozess.wait();
    }
}

#[derive(Default)]
struct Spieler {
    helfer: Option<Helfer>,
    /// App und Titel, zu denen das Bild gehört, und seine Adresse.
    bild: Option<(String, Option<String>)>,
    /// Der Nutzer erlaubt den Zugriff auf Spotify nicht; dann bleibt es beim Symbol.
    verboten: bool,
}
impl Spieler {
    fn wirke(&mut self, befehl: &Value) -> Value {
        if self.helfer.is_none() {
            self.helfer = Helfer::neu().ok();
        }
        let Some(mut stand) = self.helfer.as_mut().and_then(|h| h.frage(befehl)) else {
            // Beim nächsten Mal mit einem frischen Prozess
            self.helfer = None;
            return json!({ "lage": "fehlt" });
        };
        if stand["titel"].is_object() {
            let kennung = stand["kennung"].as_str().unwrap_or_default().to_string();
            let titel = if kennung == SPOTIFY { format!("{kennung} {} {}", stand["titel"]["name"], stand["titel"]["interpret"]) } else { kennung.clone() };
            if self.bild.as_ref().is_none_or(|b| b.0 != titel) {
                self.bild = Some((titel, self.finde_bild(&kennung)));
            }
            stand["titel"]["bild"] = json!(self.bild.as_ref().and_then(|b| b.1.as_ref()));
        }
        stand
    }
    fn finde_bild(&mut self, kennung: &str) -> Option<String> {
        if kennung == SPOTIFY && !self.verboten {
            match spotify_bild() {
                Ok(Some(b)) if !b.is_empty() => return Some(b),
                Err(f) if VERBOTEN.contains(&f) => self.verboten = true,
                _ => {}
            }
        }
        bild::setze(symbol(kennung).unwrap_or_default());
        bild::adresse()
    }
}

/// Nimmt Befehle an und meldet nach jedem genau einen Stand.
pub fn starte(melde: impl Fn(Value) + Send + 'static) -> std::io::Result<Sender<Value>> {
    let (s, r) = channel::<Value>();
    std::thread::Builder::new().name("musik".into()).spawn(move || {
        let mut spieler = Spieler::default();
        for befehl in r {
            let stand = autoreleasepool(|_| spieler.wirke(&befehl));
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
    #[test]
    fn helfer_antwortet_auf_jede_frage() {
        // Nur nachsehen: Der Test verstellt nichts, was gerade läuft.
        let mut h = Helfer::neu().unwrap();
        for _ in 0..3 {
            let s = h.frage(&json!({ "was": "stand" })).unwrap();
            assert!(matches!(s["lage"].as_str(), Some("leer" | "pause" | "laeuft")), "{}", s["grund"]);
        }
    }
    #[test]
    fn symbol_ist_ein_kleines_png() {
        let b = symbol("com.apple.finder").unwrap();
        assert!(b.starts_with(b"\x89PNG") && b.len() < 200_000, "{} Bytes", b.len());
        assert!(symbol("local.gibt-es-nicht").is_none());
        bild::setze(b.clone());
        let ort = bild::adresse().unwrap();
        assert_eq!(bild::lies(&ort["huelle://localhost".len()..]), b);
        assert!(bild::lies("/99999").is_empty());
    }
}
