//! Brücke zu Android: Erlaubnis, Zustand des Funks, Wachhalten und geordnetes Ende. Die andere Seite ist `Huelle.kt`.

use crate::Nachricht;
use btleplug::api::{CentralEvent, CentralState};
use futures::Stream;
use jni::errors::LogErrorAndDefault;
use jni::objects::{Global, JClass, JValue};
use jni::{jni_sig, jni_str, sys::jboolean, Env, EnvUnowned, JavaVM};
use std::sync::{mpsc::Sender, Mutex, OnceLock};
use tokio::sync::{broadcast, oneshot};

struct Bruecke {
    vm: JavaVM,
    klasse: Global<JClass<'static>>,
    funk: broadcast::Sender<bool>,
    /// Ohne vorbereitetes btleplug bleibt die App ohne Bluetooth benutzbar.
    bluetooth: bool,
}
static BRUECKE: OnceLock<Bruecke> = OnceLock::new();
static KERN: Mutex<Option<Sender<Nachricht>>> = Mutex::new(None);
/// Wer gerade auf die Antwort zur Bluetooth-Erlaubnis wartet.
static FRAGE: Mutex<Option<oneshot::Sender<bool>>> = Mutex::new(None);

pub fn merke_kern(kern: Sender<Nachricht>) {
    *KERN.lock().unwrap_or_else(|e| e.into_inner()) = Some(kern);
}

fn rufe<T>(f: impl FnOnce(&mut Env, &JClass<'static>) -> jni::errors::Result<T>) -> Option<T> {
    let b = BRUECKE.get()?;
    b.vm.attach_current_thread(|env| f(env, &b.klasse)).ok()
}
pub fn bleibe_wach(an: bool) {
    rufe(|env, k| env.call_static_method(k, jni_str!("wach"), jni_sig!("(Z)V"), &[JValue::Bool(an)]).map(drop));
}
pub fn funk() -> CentralState {
    match rufe(|env, k| env.call_static_method(k, jni_str!("funkt"), jni_sig!("()Z"), &[])?.z()) {
        Some(true) => CentralState::PoweredOn,
        _ => CentralState::PoweredOff,
    }
}
/// Fragt beim ersten Mal den Nutzer. Ist schon alles erlaubt, antwortet Android sofort.
pub async fn erlaubnis() -> Result<(), String> {
    if !BRUECKE.get().is_some_and(|b| b.bluetooth) {
        return Err("Bluetooth ist nicht vorbereitet".into());
    }
    let (s, r) = oneshot::channel();
    *FRAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    rufe(|env, k| env.call_static_method(k, jni_str!("frage"), jni_sig!("()V"), &[]).map(drop)).ok_or("keine Verbindung zu Android")?;
    match r.await {
        Ok(true) => Ok(()),
        _ => Err("nicht erlaubt".into()),
    }
}
pub fn funkwechsel() -> impl Stream<Item = CentralEvent> + Send {
    let r = BRUECKE.get().map(|b| b.funk.subscribe());
    futures::stream::unfold(r, |r| async move {
        let mut r = r?;
        loop {
            match r.recv().await {
                Ok(an) => return Some((CentralEvent::StateUpdate(if an { CentralState::PoweredOn } else { CentralState::PoweredOff }), Some(r))),
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
}

/// Aus `MainActivity.onCreate`: Nur dort sieht btleplug seine Java-Klassen.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_lobmaierleo_tornante_Huelle_bereite<'l>(mut env: EnvUnowned<'l>, klasse: JClass<'l>) {
    env.with_env(|env| -> jni::errors::Result<()> {
        if BRUECKE.get().is_none() {
            let bluetooth = btleplug::platform::init(env).is_ok();
            let b = Bruecke { vm: env.get_java_vm()?, klasse: env.new_global_ref(&klasse)?, funk: broadcast::channel(8).0, bluetooth };
            let _ = BRUECKE.set(b);
        }
        Ok(())
    })
    .resolve::<LogErrorAndDefault>()
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_lobmaierleo_tornante_Huelle_erlaubt<'l>(_: EnvUnowned<'l>, _: JClass<'l>, ja: jboolean) {
    if let Some(s) = FRAGE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = s.send(ja);
    }
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_lobmaierleo_tornante_Huelle_funkwechsel<'l>(_: EnvUnowned<'l>, _: JClass<'l>, an: jboolean) {
    if let Some(b) = BRUECKE.get() {
        let _ = b.funk.send(an);
    }
}
/// Kehrt zurück, sobald der Widerstand zurückgenommen ist, spätestens nach 4 Sekunden.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_lobmaierleo_tornante_Huelle_ende<'l>(_: EnvUnowned<'l>, _: JClass<'l>) {
    let kern = KERN.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(k) = kern {
        crate::beende(&k);
    }
}
