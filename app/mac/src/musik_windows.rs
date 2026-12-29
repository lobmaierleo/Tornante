//! Zeigt und steuert, was auf diesem Windows-Rechner gerade spielt, egal in welcher App: Titel und Tasten über die
//! Mediensteuerung von Windows, dazu die Lautstärke des Geräts. Ohne Konto und ohne Netz.

use crate::bild;
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use windows::core::{Result, HSTRING};
use windows::ApplicationModel::AppInfo;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Sitzung, GlobalSystemMediaTransportControlsSessionManager as Verwaltung, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Media::Audio::{eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

const FRIST: Duration = Duration::from_secs(5);
const BILD_HOECHSTENS: u64 = 4_000_000;
/// Windows meldet einen neuen Titel oft vor seinem Bild. So oft wird danach noch einmal nachgesehen.
const BILDVERSUCHE: u8 = 4;

fn warte<T>(auftrag: impl std::future::IntoFuture<Output = Result<T>>) -> Result<T> {
    let f = auftrag.into_future();
    tauri::async_runtime::block_on(async { tokio::time::timeout(FRIST, f).await }).unwrap_or_else(|_| Err(E_FAIL.into()))
}

/// Der Lautstärkeregler des Geräts, über das gerade Ton läuft.
fn regler() -> Result<IAudioEndpointVolume> {
    // SAFETY: COM ist in diesem Faden eingerichtet, siehe `starte`.
    unsafe {
        let geraete: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        geraete.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)
    }
}
/// Lesbarer Name zur Kennung einer App. Programme ohne Eintrag heißen dort wie ihre Datei.
fn appname(kennung: &HSTRING) -> String {
    let name = AppInfo::GetFromAppUserModelId(kennung).and_then(|a| a.DisplayInfo()?.DisplayName()).map(|n| n.to_string()).unwrap_or_default();
    if name.is_empty() { kennung.to_string().trim_end_matches(".exe").to_string() } else { name }
}
fn lies_bild(quelle: &IRandomAccessStreamReference) -> Result<Vec<u8>> {
    let strom = warte(quelle.OpenReadAsync()?)?;
    let n = strom.Size()?;
    if n == 0 || n > BILD_HOECHSTENS {
        return Err(E_FAIL.into());
    }
    let leser = DataReader::CreateDataReader(&strom)?;
    let n = warte(leser.LoadAsync(n as u32)?)?;
    let mut daten = vec![0; n as usize];
    leser.ReadBytes(&mut daten)?;
    Ok(daten)
}
/// Zeitangaben kommen in Schritten von 100 ns, `gemeldet` und `jetzt` seit 1601.
fn position(position: i64, gemeldet: i64, jetzt: i64, dauer: i64, laeuft: bool) -> f64 {
    // Die meisten Apps melden die Position nur ab und zu. Ohne Zeitstempel zählt sie, wie sie ist.
    let seitdem = if laeuft && gemeldet > 0 { (jetzt - gemeldet).max(0) } else { 0 };
    position.saturating_add(seitdem).clamp(0, dauer.max(0)) as f64 / 1e7
}
fn jetzt() -> i64 {
    // SAFETY: ohne Voraussetzungen
    let t = unsafe { GetSystemTimeAsFileTime() };
    ((t.dwHighDateTime as i64) << 32) | t.dwLowDateTime as i64
}

#[derive(Default)]
struct Spieler {
    verwaltung: Option<Verwaltung>,
    /// Titel und Interpret, zu denen das Bild gesucht wurde, und die noch offenen Versuche.
    titel: (String, String, u8),
}
impl Spieler {
    /// Die Sitzung, die auch die Medientasten der Tastatur steuern.
    fn sitzung(&mut self) -> Result<Option<Sitzung>> {
        if self.verwaltung.is_none() {
            self.verwaltung = Some(warte(Verwaltung::RequestAsync()?)?);
        }
        // Ohne laufenden Spieler meldet Windows hier einen Fehler mit dem Wert „in Ordnung“.
        Ok(self.verwaltung.as_ref().and_then(|v| v.GetCurrentSession().ok()))
    }
    fn wirke(&mut self, befehl: &Value) -> Value {
        let was = befehl["was"].as_str().unwrap_or_default();
        let regler = regler().ok();
        if let Some(r) = regler.as_ref().filter(|_| was == "lautstaerke") {
            let prozent = befehl["prozent"].as_i64().unwrap_or(50).clamp(0, 100);
            // SAFETY: gültiger Regler; ohne Ereigniskennung ist ein Nullzeiger erlaubt.
            let _ = unsafe { r.SetMasterVolumeLevelScalar(prozent as f32 / 100.0, std::ptr::null()) };
        }
        // SAFETY: gültiger Regler
        let lautstaerke = regler.and_then(|r| unsafe { r.GetMasterVolumeLevelScalar() }.ok()).map(|l| (l * 100.0).round() as i32);
        let leer = json!({ "lage": "leer", "lautstaerke": lautstaerke });
        let sitzung = match self.sitzung() {
            Ok(Some(s)) => s,
            Ok(None) => return leer,
            Err(_) => return json!({ "lage": "fehlt" }),
        };
        let _ = match was {
            "umschalten" => sitzung.TryTogglePlayPauseAsync().and_then(warte),
            "naechster" => sitzung.TrySkipNextAsync().and_then(warte),
            "voriger" => sitzung.TrySkipPreviousAsync().and_then(warte),
            _ => Ok(true),
        };
        self.stand(&sitzung, lautstaerke).ok().flatten().unwrap_or(leer)
    }
    fn stand(&mut self, s: &Sitzung, lautstaerke: Option<i32>) -> Result<Option<Value>> {
        let wiedergabe = s.GetPlaybackInfo()?;
        let laeuft = match wiedergabe.PlaybackStatus()? {
            Status::Playing => true,
            Status::Closed | Status::Stopped => return Ok(None),
            _ => false,
        };
        let angaben = warte(s.TryGetMediaPropertiesAsync()?)?;
        let text = |t: Result<HSTRING>| t.map(|t| t.to_string()).unwrap_or_default();
        let (name, interpret) = (text(angaben.Title()), text(angaben.Artist()));
        if (&self.titel.0, &self.titel.1) != (&name, &interpret) {
            self.titel = (name.clone(), interpret.clone(), BILDVERSUCHE);
        }
        if self.titel.2 > 0 {
            self.titel.2 -= 1;
            // Noch ohne Bild oder mit dem des vorigen Titels? Der nächste Versuch berichtigt das.
            let neu = angaben.Thumbnail().and_then(|q| lies_bild(&q)).unwrap_or_default();
            bild::setze(neu);
        }
        let tasten = wiedergabe.Controls()?;
        let z = s.GetTimelineProperties()?;
        let dauer = z.EndTime()?.Duration - z.StartTime()?.Duration;
        Ok(Some(json!({
            "lage": if laeuft { "laeuft" } else { "pause" },
            "titel": { "name": name, "interpret": interpret, "bild": bild::adresse(), "dauer_s": dauer.max(0) as f64 / 1e7 },
            "position_s": position(z.Position()?.Duration, z.LastUpdatedTime()?.UniversalTime, jetzt(), dauer, laeuft),
            "lautstaerke": lautstaerke,
            "app": appname(&s.SourceAppUserModelId()?),
            "vor": tasten.IsNextEnabled()?,
            "zurueck": tasten.IsPreviousEnabled()?,
        })))
    }
}

/// Nimmt Befehle an und meldet nach jedem genau einen Stand.
pub fn starte(melde: impl Fn(Value) + Send + 'static) -> std::io::Result<Sender<Value>> {
    let (s, r) = channel::<Value>();
    std::thread::Builder::new().name("musik".into()).spawn(move || {
        // SAFETY: einmal zu Beginn des Fadens; er behält COM bis zum Ende der App.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut spieler = Spieler::default();
        for befehl in r {
            melde(json!({ "art": "musik_stand", "stand": spieler.wirke(&befehl) }));
        }
    })?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn position_laeuft_weiter() {
        let s = |x: i64| x * 10_000_000;
        assert_eq!(position(s(10), s(1000), s(1004), s(200), true), 14.0);
        assert_eq!(position(s(10), s(1000), s(1004), s(200), false), 10.0);
        assert_eq!((position(s(10), 0, s(1004), s(200), true), position(s(10), s(1), s(9999), s(200), true)), (10.0, 200.0));
    }
    #[test]
    fn jeder_befehl_bekommt_eine_antwort() {
        // Nur nachsehen: Der Test verstellt nichts, was gerade läuft. Geht auch ohne Spieler und ohne Tonausgabe.
        let (a, antworten) = channel();
        let m = starte(move |e| drop(a.send(e))).unwrap();
        for _ in 0..3 {
            m.send(json!({ "was": "stand" })).unwrap();
            let e = antworten.recv_timeout(Duration::from_secs(30)).unwrap();
            assert!(e["art"] == "musik_stand" && e["stand"]["lage"].is_string(), "{e}");
        }
    }
}
