//! App für Mac, Windows, Linux, Android und iOS. Der Kern lebt in einem eigenen Faden mit Uhr und SQLite; er läuft weiter, wenn das Fenster
//! verdeckt ist. Die Oberfläche ruft ihn über `aufruf` und bekommt jede neue Ansicht als Ereignis.

#[cfg(target_os = "android")]
mod android;
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
mod bild;
mod bluetooth;
#[cfg(any(target_os = "macos", windows))]
#[cfg_attr(windows, path = "musik_windows.rs")]
mod musik;
mod speicher;

use bluetooth::Auftrag;
use kern::{app::App, sprache::{self, t}};
use serde_json::{json, Value};
use speicher::Speicher;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::{mpsc::UnboundedSender, oneshot};

const TAKT: Duration = Duration::from_millis(250);

enum Nachricht {
    Aufruf(String, Option<oneshot::Sender<String>>),
    /// Zeitzone in Minuten und Sprache des Systems
    Starte(i32, String, oneshot::Sender<Result<(), String>>),
    Stuecke(String, oneshot::Sender<Result<Vec<String>, String>>),
    /// Widerstand zurücknehmen; antwortet, sobald der Trainer frei ist.
    Ende(Sender<()>),
}
struct Kern(Sender<Nachricht>);

#[tauri::command]
async fn aufruf(kern: State<'_, Kern>, eingabe: String) -> Result<String, String> {
    let (s, r) = oneshot::channel();
    kern.0.send(Nachricht::Aufruf(eingabe, Some(s))).map_err(|e| e.to_string())?;
    r.await.map_err(|e| e.to_string())
}
#[tauri::command]
async fn starte(kern: State<'_, Kern>, zone_min: i32, sprache: String) -> Result<(), String> {
    let (s, r) = oneshot::channel();
    kern.0.send(Nachricht::Starte(zone_min, sprache, s)).map_err(|e| e.to_string())?;
    r.await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn stuecke(kern: State<'_, Kern>, id: String) -> Result<Vec<String>, String> {
    let (s, r) = oneshot::channel();
    kern.0.send(Nachricht::Stuecke(id, s)).map_err(|e| e.to_string())?;
    r.await.map_err(|e| e.to_string())?
}
/// Platz für Kamera und Gestenbalken: oben, rechts, unten, links. Nur auf iPhone und iPad, sonst `None`.
/// Das WebView meldet der Seite nach dem Drehen ins Querformat oft weiter die Ränder vom Hochformat, das Fenster kennt die richtigen.
#[tauri::command]
async fn raender(app: AppHandle) -> Option<[f64; 4]> {
    #[cfg(target_os = "ios")]
    {
        let (s, r) = oneshot::channel();
        app.get_webview_window("main")?
            .with_webview(move |w| {
                use objc2::{
                    msg_send,
                    runtime::{AnyClass, AnyObject},
                    sel,
                };
                // SAFETY: läuft im Hauptfaden, `inner` ist das lebende WKWebView. Selektoren und Typen wie in UIKit.
                let raender = unsafe {
                    let web = w.inner() as *mut AnyObject;
                    let rolle: *mut AnyObject = msg_send![web, scrollView];
                    // 2 = never: Das WebView zieht die Ränder sonst zeitweise von der Höhe der Seite ab, die Seite hält sie aber selbst frei.
                    let _: () = msg_send![rolle, setContentInsetAdjustmentBehavior: 2isize];
                    // Auf dem iPad ließ es unten trotzdem einen Streifen frei. Darum meldet das WebView gar keine Ränder mehr, und die Seite füllt alles.
                    unsafe extern "C-unwind" fn keine(_: *mut AnyObject, _: objc2::runtime::Sel) -> objc2_ui_kit::UIEdgeInsets {
                        objc2_ui_kit::UIEdgeInsets { top: 0.0, left: 0.0, bottom: 0.0, right: 0.0 }
                    }
                    let klasse: *mut AnyClass = msg_send![web, class];
                    let f: unsafe extern "C-unwind" fn(*mut AnyObject, objc2::runtime::Sel) -> objc2_ui_kit::UIEdgeInsets = keine;
                    if objc2::ffi::class_addMethod(klasse, sel!(safeAreaInsets), std::mem::transmute::<_, objc2::runtime::Imp>(f), c"{UIEdgeInsets=dddd}@:".as_ptr()).as_bool() {
                        let _: () = msg_send![web, safeAreaInsetsDidChange];
                        let _: () = msg_send![web, setNeedsLayout];
                    }
                    let fenster: *mut AnyObject = msg_send![web, window];
                    if fenster.is_null() {
                        Some([0.0; 4]) // noch nicht angezeigt, die Seite fragt wieder
                    } else {
                        let e: objc2_ui_kit::UIEdgeInsets = msg_send![fenster, safeAreaInsets];
                        Some([e.top, e.right, e.bottom, e.left])
                    }
                };
                let _ = s.send(raender);
            })
            .ok()?;
        r.await.ok()?
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = app;
        None
    }
}
#[tauri::command]
async fn speichere_datei(app: AppHandle, name: String, daten: Vec<u8>) -> Result<bool, String> {
    #[cfg(feature = "selbsttest")]
    if let Ok(ordner) = std::env::var("INDOOR_FIT") {
        return std::fs::write(std::path::Path::new(&ordner).join(name), daten).map(|_| true).map_err(|e| e.to_string());
    }
    let (s, r) = oneshot::channel();
    let (titel, endung) = if name.ends_with(".zwo") { ("ZWO", "zwo") } else { ("FIT", "fit") };
    app.dialog().file().set_file_name(name).add_filter(titel, &[endung]).save_file(move |p| {
        let _ = s.send(p);
    });
    let Some(ziel) = r.await.map_err(|e| e.to_string())? else { return Ok(false) };
    // Auf dem Handy ist das Ziel keine Datei mit Pfad, sondern eine Freigabe des Systems.
    #[cfg(mobile)]
    {
        use std::io::Write;
        use tauri_plugin_fs::{FsExt, OpenOptions};
        let mut wie = OpenOptions::new();
        wie.write(true).truncate(true).create(true);
        app.fs().open(ziel, wie).and_then(|mut d| d.write_all(&daten)).map(|_| true).map_err(|e| e.to_string())
    }
    #[cfg(desktop)]
    std::fs::write(ziel.into_path().map_err(|e| e.to_string())?, daten).map(|_| true).map_err(|e| e.to_string())
}

struct Laeufer {
    app: App,
    griff: AppHandle,
    speicher: Option<Speicher>,
    bt: UnboundedSender<Auftrag>,
    /// Fehlt, wo es keine Musiksteuerung gibt.
    musik: Option<Sender<Value>>,
    beginn: Instant,
    /// Hält Bildschirm und App während der Fahrt wach.
    #[cfg(target_os = "macos")]
    wach: Option<objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2::runtime::NSObjectProtocol>>>,
    /// Solange diese Verbindung steht, bleibt der Bildschirm an.
    #[cfg(target_os = "linux")]
    wach: Option<dbus::blocking::Connection>,
    /// Hält andere Tornante-Fenster vom selben Speicher fern.
    #[cfg(target_os = "linux")]
    sperre: Option<std::fs::File>,
    #[cfg(feature = "selbsttest")]
    uhr: (Instant, f64, bool),
}

impl Laeufer {
    fn neu(griff: AppHandle, bt: UnboundedSender<Auftrag>, musik: Option<Sender<Value>>) -> Self {
        Laeufer {
            app: App::default(),
            griff,
            speicher: None,
            bt,
            musik,
            beginn: Instant::now(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            wach: None,
            #[cfg(target_os = "linux")]
            sperre: None,
            #[cfg(feature = "selbsttest")]
            uhr: (Instant::now(), 0.0, false),
        }
    }
    #[cfg(not(feature = "selbsttest"))]
    fn jetzt(&mut self) -> f64 {
        self.beginn.elapsed().as_secs_f64() * 1000.0
    }
    /// Im Selbsttest läuft die Demo mit INDOOR_TEMPO schneller.
    #[cfg(feature = "selbsttest")]
    fn jetzt(&mut self) -> f64 {
        let _ = self.beginn;
        let tempo = std::env::var("INDOOR_TEMPO").ok().and_then(|t| t.parse().ok()).filter(|_| self.uhr.2).unwrap_or(1.0);
        self.uhr.1 += self.uhr.0.elapsed().as_secs_f64() * 1000.0 * tempo;
        self.uhr.0 = Instant::now();
        self.uhr.1
    }
    /// Ruft den Kern, führt die Wirkungen aus und liefert Ansicht, Antwort und Fehler für die Oberfläche.
    fn rufe(&mut self, eingabe: &str) -> Value {
        let unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        let jetzt = self.jetzt();
        let mut r: Value = serde_json::from_str(&self.app.aufruf(eingabe, jetzt, unix)).unwrap_or_default();
        #[cfg(feature = "selbsttest")]
        if let Some(d) = r["ansicht"]["demo"].as_bool() {
            self.uhr.2 = d;
        }
        if let Value::Array(w) = r["wirkungen"].take() {
            w.into_iter().for_each(|w| self.wirke(w));
        }
        r
    }
    fn wirke(&mut self, w: Value) {
        let id = || w["id"].as_str().unwrap_or_default().to_string();
        let an = w["an"].as_bool().unwrap_or_default();
        // Die Prüffassung fasst nie echtes Bluetooth oder echte Musik an, auch nicht für bekannte Geräte aus alten Daten.
        #[cfg(feature = "selbsttest")]
        if matches!(w["art"].as_str(), Some("verbinde" | "trenne" | "schreibe" | "suche" | "musik")) {
            return;
        }
        match w["art"].as_str().unwrap_or_default() {
            "verbinde" => drop(self.bt.send(Auftrag::Verbinde(id()))),
            "trenne" => drop(self.bt.send(Auftrag::Trenne(id()))),
            "schreibe" => drop(self.bt.send(Auftrag::Schreibe { id: id(), merkmal: w["merkmal"].as_u64().unwrap_or_default() as u16, daten: serde_json::from_value(w["daten"].clone()).unwrap_or_default() })),
            "musik" => drop(self.musik.as_ref().map(|m| m.send(w["befehl"].clone()))),
            "suche" => drop(self.bt.send(Auftrag::Suche(an))),
            "ton" => drop(self.griff.emit("ton", &w["ton"])),
            "wach_bleiben" => self.bleibe_wach(an),
            "speichere" => {
                let e = serde_json::from_value::<Vec<_>>(w["eintraege"].clone()).unwrap_or_default();
                if !self.speicher.as_mut().is_some_and(|s| s.speichere(&e).is_ok()) {
                    let _ = self.griff.emit("fehler", t("Speichern fehlgeschlagen. Ist noch Platz auf der Festplatte?"));
                }
            }
            _ => {}
        }
    }
    #[cfg(target_os = "macos")]
    fn bleibe_wach(&mut self, an: bool) {
        use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
        let p = NSProcessInfo::processInfo();
        if let Some(w) = self.wach.take() {
            // SAFETY: Das Objekt stammt aus dem passenden beginActivity und wird genau einmal beendet.
            unsafe { p.endActivity(&w) };
        }
        if an {
            let o = NSActivityOptions::UserInitiated | NSActivityOptions::IdleDisplaySleepDisabled | NSActivityOptions::LatencyCritical;
            self.wach = Some(p.beginActivityWithOptions_reason(o, &NSString::from_str("Tornante")));
        }
    }
    /// Gilt für den aufrufenden Faden, also bis zum Aufheben oder bis der Kern endet.
    #[cfg(windows)]
    fn bleibe_wach(&mut self, an: bool) {
        use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
        let was = if an { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS };
        // SAFETY: ohne Voraussetzungen
        unsafe { SetThreadExecutionState(was) };
    }
    /// Dieselbe Schnittstelle bei GNOME, KDE, Xfce und anderen. Fehlt sie, gelten die Energieeinstellungen des Systems.
    #[cfg(target_os = "linux")]
    fn bleibe_wach(&mut self, an: bool) {
        self.wach = None;
        if !an {
            return;
        }
        let Ok(c) = dbus::blocking::Connection::new_session() else { return };
        let p = c.with_proxy("org.freedesktop.ScreenSaver", "/org/freedesktop/ScreenSaver", Duration::from_millis(500));
        let r: Result<(u32,), _> = p.method_call("org.freedesktop.ScreenSaver", "Inhibit", ("Tornante", "Training"));
        if r.is_ok() {
            self.wach = Some(c);
        }
    }
    /// Bildschirm an, und ein Dienst im Vordergrund, damit Android die Fahrt nicht einfriert.
    #[cfg(target_os = "android")]
    fn bleibe_wach(&mut self, an: bool) {
        android::bleibe_wach(an);
    }
    /// Im Hintergrund hält der Trainer die App über Bluetooth am Leben (`bluetooth-central` in Info.ios.plist).
    #[cfg(target_os = "ios")]
    fn bleibe_wach(&mut self, an: bool) {
        let _ = self.griff.run_on_main_thread(move || {
            if let Some(m) = objc2::MainThreadMarker::new() {
                objc2_ui_kit::UIApplication::sharedApplication(m).setIdleTimerDisabled(an);
            }
        });
    }

    fn starte(&mut self, zone_min: i32, sprache: &str) -> Result<(), String> {
        // Die Prüfung sucht deutsche Texte, auch auf einem englischen Windows.
        #[cfg(feature = "selbsttest")]
        let sprache = &std::env::var("INDOOR_SPRACHE").unwrap_or(sprache.into());
        // Bis der Kern das Profil kennt, zählt das System.
        sprache::stelle(sprache::nummer(sprache));
        #[cfg(feature = "selbsttest")]
        let ordner = std::env::var("INDOOR_DATEN").map(std::path::PathBuf::from).map_err(|e| e.to_string())?;
        #[cfg(not(feature = "selbsttest"))]
        let ordner = self.griff.path().app_data_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
        #[cfg(target_os = "linux")]
        {
            let d = std::fs::File::create(ordner.join("offen.lock")).map_err(|e| e.to_string())?;
            if let Err(std::fs::TryLockError::WouldBlock) = d.try_lock() {
                return Err(t("Die App ist schon in einem anderen Fenster offen.").into());
            }
            self.sperre = Some(d);
        }
        let s = Speicher::oeffne(&ordner.join("indoor-cycling.sqlite")).map_err(|_| t("Der Datenspeicher lässt sich nicht öffnen."))?;
        let mut e = vec![];
        for t in ["einstellungen", "geraete", "workouts", "einheiten", "stand"] {
            e.extend(s.lade(t, "").map_err(|e| e.to_string())?);
        }
        let offen: Vec<_> = e.iter().filter(|z| z.0 == "stand").map(|z| format!("{}/", z.1)).collect();
        for id in offen {
            e.extend(s.lade("punkte", &id).map_err(|e| e.to_string())?);
        }
        self.speicher = Some(s);
        let r = self.rufe(&json!({ "art": "start", "sprache": sprache, "bluetooth": true, "musik": self.musik.is_some(), "zone_min": zone_min, "eintraege": e }).to_string());
        self.zeige(&r);
        Ok(())
    }
    fn zeige(&self, r: &Value) {
        if !r["ansicht"].is_null() {
            let _ = self.griff.emit("ansicht", r["ansicht"].to_string());
        }
    }
    fn laufe(mut self, nachrichten: Receiver<Nachricht>) {
        let mut naechster = Instant::now() + TAKT;
        let mut ende: Option<(Sender<()>, Instant)> = None;
        loop {
            match nachrichten.recv_timeout(naechster.saturating_duration_since(Instant::now())) {
                Ok(Nachricht::Aufruf(e, antwort)) => {
                    let r = self.rufe(&e);
                    match antwort {
                        Some(a) => drop(a.send(r.to_string())),
                        // Vom Gerät, etwa eine Verbindung oder ein Druck auf eine Lenkertaste: gleich zeigen
                        None => self.zeige(&r),
                    }
                }
                Ok(Nachricht::Starte(z, sprache, antwort)) => {
                    // Neu geladene Oberfläche: Der Kern läuft weiter, nur die Ansicht wird neu gebraucht.
                    let _ = antwort.send(if self.speicher.is_some() { Ok(()) } else { self.starte(z, &sprache) });
                }
                Ok(Nachricht::Stuecke(id, antwort)) => {
                    let r = self.speicher.as_ref().map(|s| s.lade("punkte", &format!("{id}/"))).transpose();
                    let _ = antwort.send(r.map(|z| z.unwrap_or_default().into_iter().map(|z| z.2).collect()).map_err(|e| e.to_string()));
                }
                Ok(Nachricht::Ende(fertig)) => {
                    self.rufe(r#"{"art":"pause"}"#);
                    ende = Some((fertig, Instant::now() + Duration::from_secs(3)));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if Instant::now() >= naechster {
                naechster = Instant::now() + TAKT;
                if self.speicher.is_some() {
                    let r = self.rufe(r#"{"art":"takt"}"#);
                    self.zeige(&r);
                    if let Some((f, bis)) = &ende {
                        if r["ansicht"]["steuerung_offen"] != true || Instant::now() > *bis {
                            #[cfg(feature = "selbsttest")]
                            selbsttest_zeile(&format!("BEENDET Steuerung offen: {}", r["ansicht"]["steuerung_offen"]));
                            let _ = f.send(());
                            return;
                        }
                    }
                } else if let Some((f, _)) = &ende {
                    let _ = f.send(());
                    return;
                }
            }
        }
    }
}

/// Auf iOS leitet Tauri die Ausgabe ins Systemprotokoll um, dort liest die Prüfung aus der Datei INDOOR_PROTOKOLL.
#[cfg(feature = "selbsttest")]
fn selbsttest_zeile(text: &str) {
    use std::io::Write;
    println!("{text}");
    if let Some(mut d) = std::env::var_os("INDOOR_PROTOKOLL").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()) {
        let _ = writeln!(d, "{text}");
    }
}

#[cfg(feature = "selbsttest")]
#[tauri::command]
fn selbsttest_melde(app: AppHandle, text: String) {
    selbsttest_zeile(&text);
    if text == "ENDE" {
        app.exit(0);
    }
}

/// macOS öffnet eine App nur einmal, Windows nicht. Zwei würden um Trainer und Speicher streiten.
/// Läuft sie schon, kommt ihr Fenster nach vorn.
#[cfg(windows)]
fn laeuft_schon() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};
    // SAFETY: feste, mit Null beendete Texte. Der Griff bleibt absichtlich bis zum Prozessende offen.
    unsafe {
        if CreateMutexW(None, false, w!("local.indoor-cycling")).is_err() || GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        // Die Klasse steht in tauri.windows.conf.json.
        if let Ok(f) = FindWindowW(w!("TornanteFenster"), None) {
            if IsIconic(f).as_bool() {
                let _ = ShowWindow(f, SW_RESTORE);
            }
            let _ = SetForegroundWindow(f);
        }
        true
    }
}

/// Nimmt den Widerstand zurück und wartet kurz, bis der Trainer frei ist. Danach ist der Kern beendet.
fn beende(kern: &Sender<Nachricht>) {
    let (s, r) = channel();
    if kern.send(Nachricht::Ende(s)).is_ok() {
        let _ = r.recv_timeout(Duration::from_secs(4));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn starte_app() {
    #[cfg(windows)]
    if laeuft_schon() {
        return;
    }
    let app = tauri::Builder::default();
    // Die Prüfung sieht nach, ob das Fenster Bilder aus der App laden darf.
    #[cfg(feature = "selbsttest")]
    bild::setze(include_bytes!("../icons/32x32.png").to_vec());
    let app = app.register_uri_scheme_protocol(bild::SCHEMA, |_, frage| {
        let bild = bild::lies(frage.uri().path());
        tauri::http::Response::builder().status(if bild.is_empty() { 404 } else { 200 }).body(bild).unwrap_or_default()
    });
    let app = app
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let (kern, nachrichten) = channel();
            let (bt, auftraege) = tokio::sync::mpsc::unbounded_channel();
            let an_kern = kern.clone();
            tauri::async_runtime::spawn(bluetooth::laufe(auftraege, Arc::new(move |e: Value| drop(an_kern.send(Nachricht::Aufruf(e.to_string(), None))))));
            let griff = app.handle().clone();
            #[cfg(any(target_os = "macos", windows))]
            let musik = {
                let an_kern = kern.clone();
                Some(musik::starte(move |e| drop(an_kern.send(Nachricht::Aufruf(e.to_string(), None))))?)
            };
            #[cfg(not(any(target_os = "macos", windows)))]
            let musik = None;
            std::thread::Builder::new().name("kern".into()).spawn(move || Laeufer::neu(griff, bt, musik).laufe(nachrichten))?;
            #[cfg(target_os = "android")]
            android::merke_kern(kern.clone());
            app.manage(Kern(kern));
            #[cfg(feature = "selbsttest")]
            if let Ok(skript) = std::env::var("INDOOR_SELBSTTEST").and_then(|p| std::fs::read_to_string(p).map_err(|_| std::env::VarError::NotPresent)) {
                let fenster = app.get_webview_window("main").ok_or("Fenster fehlt")?;
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    let _ = fenster.eval(skript);
                });
            }
            Ok(())
        });
    #[cfg(feature = "selbsttest")]
    let app = app.invoke_handler(tauri::generate_handler![aufruf, starte, stuecke, raender, speichere_datei, selbsttest_melde]);
    #[cfg(not(feature = "selbsttest"))]
    let app = app.invoke_handler(tauri::generate_handler![aufruf, starte, stuecke, raender, speichere_datei]);
    app.build(tauri::generate_context!()).expect("Start der App fehlgeschlagen").run(|griff, e| {
        if let RunEvent::Exit = e {
            beende(&griff.state::<Kern>().0);
        }
    });
}
