//! Steuert die Spotify-App auf diesem Windows-Rechner: Titel und Tasten über die Mediensteuerung von Windows,
//! die Lautstärke über den Lautstärkemixer. Ohne Konto und ohne Netz.

use serde_json::{json, Value};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{h, w, Interface, Result, HSTRING};
use windows::Foundation::Uri;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Sitzung, GlobalSystemMediaTransportControlsSessionManager as Verwaltung, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::System::{LaunchQuerySupportStatus, LaunchQuerySupportType, Launcher};
use windows::Win32::Foundation::{CloseHandle, E_FAIL};
use windows::Win32::Media::Audio::{eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWMINNOACTIVE;

const FRIST: Duration = Duration::from_secs(5);
/// Eigene Adresse, unter der das Fenster das Titelbild lädt. Muss zu `kern::musik` und zur `csp` passen.
pub const SCHEMA: &str = "huelle";
const BILD_HOECHSTENS: u64 = 4_000_000;
/// Windows meldet einen neuen Titel oft vor seinem Bild. So oft wird danach noch einmal nachgesehen.
const BILDVERSUCHE: u8 = 4;

/// Nummer und Inhalt des aktuellen Titelbilds.
static BILD: Mutex<(u32, Vec<u8>)> = Mutex::new((0, vec![]));

/// Antwort auf eine Bildanfrage des Fensters; leer, wenn es das Bild nicht mehr gibt.
pub fn bild(pfad: &str) -> Vec<u8> {
    let b = BILD.lock().unwrap_or_else(|e| e.into_inner());
    if pfad.trim_start_matches('/').parse() == Ok(b.0) { b.1.clone() } else { vec![] }
}

fn warte<T>(auftrag: impl std::future::IntoFuture<Output = Result<T>>) -> Result<T> {
    let f = auftrag.into_future();
    tauri::async_runtime::block_on(async { tokio::time::timeout(FRIST, f).await }).unwrap_or_else(|_| Err(E_FAIL.into()))
}

/// Prozesse der Spotify-App; sie besteht aus mehreren.
fn prozesse() -> Vec<u32> {
    let mut v = vec![];
    // SAFETY: `dwSize` ist gesetzt, der Griff wird genau einmal geschlossen.
    unsafe {
        let Ok(bild) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return v };
        let mut p = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut da = Process32FirstW(bild, &mut p).is_ok();
        while da {
            let ende = p.szExeFile.iter().position(|c| *c == 0).unwrap_or(p.szExeFile.len());
            if String::from_utf16_lossy(&p.szExeFile[..ende]).eq_ignore_ascii_case("spotify.exe") {
                v.push(p.th32ProcessID);
            }
            da = Process32NextW(bild, &mut p).is_ok();
        }
        let _ = CloseHandle(bild);
    }
    v
}
/// Spotifys Regler im Lautstärkemixer, auf allen Ausgabegeräten.
fn regler(prozesse: &[u32]) -> Result<Vec<ISimpleAudioVolume>> {
    let mut v = vec![];
    // SAFETY: COM ist in diesem Faden eingerichtet, siehe `starte`.
    unsafe {
        let geraete: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let geraete = geraete.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for g in 0..geraete.GetCount()? {
            let Ok(verwaltung) = geraete.Item(g).and_then(|g| g.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)) else { continue };
            let sitzungen = verwaltung.GetSessionEnumerator()?;
            for s in 0..sitzungen.GetCount()? {
                let Ok(s) = sitzungen.GetSession(s).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                // Bei gemeinsamen Sitzungen ist auch der Fehlerfall ein gültiger; dann gehört sie nicht zu Spotify.
                if s.GetProcessId().is_ok_and(|p| prozesse.contains(&p)) {
                    v.push(s.cast()?);
                }
            }
        }
    }
    Ok(v)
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
    // Spotify meldet die Position nur ab und zu. Ohne Zeitstempel zählt sie, wie sie ist.
    let seitdem = if laeuft && gemeldet > 0 { (jetzt - gemeldet).max(0) } else { 0 };
    position.saturating_add(seitdem).clamp(0, dauer.max(0)) as f64 / 1e7
}
fn jetzt() -> i64 {
    // SAFETY: ohne Voraussetzungen
    let t = unsafe { GetSystemTimeAsFileTime() };
    ((t.dwHighDateTime as i64) << 32) | t.dwLowDateTime as i64
}

#[derive(Default)]
struct Spotify {
    verwaltung: Option<Verwaltung>,
    /// Titel und Interpret, zu denen das Bild gesucht wurde, und die noch offenen Versuche.
    titel: (String, String, u8),
    lautstaerke: Option<i32>,
}
impl Spotify {
    fn sitzung(&mut self) -> Result<Option<Sitzung>> {
        if self.verwaltung.is_none() {
            self.verwaltung = Some(warte(Verwaltung::RequestAsync()?)?);
        }
        let Some(v) = &self.verwaltung else { return Ok(None) };
        // Als Programm heißt die App „Spotify.exe“, aus dem Microsoft Store „SpotifyAB.SpotifyMusic_…“.
        Ok(v.GetSessions()?.into_iter().find(|s| s.SourceAppUserModelId().is_ok_and(|n| n.to_string().to_lowercase().starts_with("spotify"))))
    }
    fn installiert() -> bool {
        Uri::CreateUri(h!("spotify:")).and_then(|u| warte(Launcher::QueryUriSupportAsync(&u, LaunchQuerySupportType::Uri)?)).is_ok_and(|s| s == LaunchQuerySupportStatus::Available)
    }
    fn wirke(&mut self, befehl: &Value) -> Value {
        let was = befehl["was"].as_str().unwrap_or_default();
        if was == "oeffnen" {
            // SAFETY: feste, mit Null beendete Texte. Ohne Fokus, das Training bleibt vorn.
            unsafe { ShellExecuteW(None, w!("open"), w!("spotify:"), None, None, SW_SHOWMINNOACTIVE) };
        }
        let prozesse = prozesse();
        if prozesse.is_empty() {
            self.lautstaerke = None;
            return json!({ "lage": if Self::installiert() { "aus" } else { "fehlt" } });
        }
        let regler = regler(&prozesse).unwrap_or_default();
        if was == "lautstaerke" {
            let prozent = befehl["prozent"].as_i64().unwrap_or(50).clamp(0, 100) as i32;
            for r in &regler {
                // SAFETY: gültiger Regler; ohne Ereigniskennung ist ein Nullzeiger erlaubt.
                let _ = unsafe { r.SetMasterVolume(prozent as f32 / 100.0, std::ptr::null()) };
            }
        }
        // SAFETY: gültiger Regler
        if let Some(l) = regler.iter().find_map(|r| unsafe { r.GetMasterVolume() }.ok()) {
            self.lautstaerke = Some((l * 100.0).round() as i32);
        }
        // Bevor zum ersten Mal Ton läuft, gibt es keinen Regler; Windows beginnt dann mit voller Lautstärke.
        let lautstaerke = self.lautstaerke.unwrap_or(100);
        let leer = json!({ "lage": "leer", "lautstaerke": lautstaerke });
        let sitzung = match self.sitzung() {
            Ok(Some(s)) => s,
            Ok(None) => return leer,
            Err(_) => {
                self.verwaltung = None;
                return leer;
            }
        };
        let _ = match was {
            "umschalten" => sitzung.TryTogglePlayPauseAsync().and_then(warte),
            "naechster" => sitzung.TrySkipNextAsync().and_then(warte),
            "voriger" => sitzung.TrySkipPreviousAsync().and_then(warte),
            _ => Ok(true),
        };
        self.stand(&sitzung, lautstaerke).ok().flatten().unwrap_or(leer)
    }
    fn stand(&mut self, s: &Sitzung, lautstaerke: i32) -> Result<Option<Value>> {
        let laeuft = match s.GetPlaybackInfo()?.PlaybackStatus()? {
            Status::Playing => true,
            Status::Closed | Status::Stopped => return Ok(None),
            _ => false,
        };
        let angaben = warte(s.TryGetMediaPropertiesAsync()?)?;
        let text = |t: Result<HSTRING>| t.map(|t| t.to_string()).unwrap_or_default();
        let (name, interpret) = (text(angaben.Title()), text(angaben.Artist()));
        if name.is_empty() {
            return Ok(None);
        }
        if (&self.titel.0, &self.titel.1) != (&name, &interpret) {
            self.titel = (name.clone(), interpret.clone(), BILDVERSUCHE);
        }
        if self.titel.2 > 0 {
            self.titel.2 -= 1;
            // Noch ohne Bild oder mit dem des vorigen Titels? Der nächste Versuch berichtigt das.
            let neu = angaben.Thumbnail().and_then(|q| lies_bild(&q)).unwrap_or_default();
            let mut b = BILD.lock().unwrap_or_else(|e| e.into_inner());
            if b.1 != neu {
                *b = (b.0.wrapping_add(1), neu);
            }
        }
        let bild = {
            let b = BILD.lock().unwrap_or_else(|e| e.into_inner());
            (!b.1.is_empty()).then(|| format!("http://{SCHEMA}.localhost/{}", b.0))
        };
        let z = s.GetTimelineProperties()?;
        let dauer = z.EndTime()?.Duration - z.StartTime()?.Duration;
        Ok(Some(json!({
            "lage": if laeuft { "laeuft" } else { "pause" },
            "titel": { "name": name, "interpret": interpret, "bild": bild, "dauer_s": dauer.max(0) as f64 / 1e7 },
            "position_s": position(z.Position()?.Duration, z.LastUpdatedTime()?.UniversalTime, jetzt(), dauer, laeuft),
            "lautstaerke": lautstaerke,
        })))
    }
}

/// Nimmt Befehle an und meldet nach jedem genau einen Stand.
pub fn starte(melde: impl Fn(Value) + Send + 'static) -> std::io::Result<Sender<Value>> {
    let (s, r) = channel::<Value>();
    std::thread::Builder::new().name("musik".into()).spawn(move || {
        // SAFETY: einmal zu Beginn des Fadens; er behält COM bis zum Ende der App.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut spotify = Spotify::default();
        for befehl in r {
            melde(json!({ "art": "musik_stand", "stand": spotify.wirke(&befehl) }));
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
        // Auch auf einem Rechner ohne Spotify und ohne Tonausgabe.
        let (a, antworten) = channel();
        let m = starte(move |e| drop(a.send(e))).unwrap();
        for was in ["stand", "umschalten", "lautstaerke"] {
            // Läuft hier Spotify, soll der Test nichts verstellen.
            if was == "stand" || prozesse().is_empty() {
                m.send(json!({ "was": was, "prozent": 50 })).unwrap();
                let e = antworten.recv_timeout(Duration::from_secs(30)).unwrap();
                assert!(e["art"] == "musik_stand" && e["stand"]["lage"].is_string(), "{e}");
            }
        }
    }
}
