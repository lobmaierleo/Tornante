//! Das Bild zum aktuellen Titel, das das Fenster unter einer eigenen Adresse aus der App lädt.

use std::sync::Mutex;

/// Muss zu `kern::musik` und zur `csp` in beiden `tauri*.conf.json` passen.
pub const SCHEMA: &str = "huelle";

/// Nummer und Inhalt des aktuellen Bilds.
static BILD: Mutex<(u32, Vec<u8>)> = Mutex::new((0, vec![]));

/// Antwort auf eine Anfrage des Fensters; leer, wenn es das Bild nicht mehr gibt.
pub fn lies(pfad: &str) -> Vec<u8> {
    let b = BILD.lock().unwrap_or_else(|e| e.into_inner());
    if pfad.trim_start_matches('/').parse() == Ok(b.0) { b.1.clone() } else { vec![] }
}
/// Ein anderes Bild bekommt eine neue Nummer, damit das Fenster es neu lädt.
pub fn setze(daten: Vec<u8>) {
    let mut b = BILD.lock().unwrap_or_else(|e| e.into_inner());
    if b.1 != daten {
        *b = (b.0.wrapping_add(1), daten);
    }
}
pub fn adresse() -> Option<String> {
    let b = BILD.lock().unwrap_or_else(|e| e.into_inner());
    let anfang = if cfg!(windows) { format!("http://{SCHEMA}.localhost") } else { format!("{SCHEMA}://localhost") };
    (!b.1.is_empty()).then(|| format!("{anfang}/{}", b.0))
}
