//! Bluetooth über btleplug. Verbindet, abonniert und reicht Bytes durch; ihre Bedeutung kennt nur der Kern.
//! Der Zugriff beginnt erst mit der ersten Suche oder Verbindung, vorher fragt macOS nicht nach Erlaubnis.

use btleplug::api::{bleuuid::uuid_from_u16, Central, CentralEvent, CentralState, CharPropFlags, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures::StreamExt;
use kern::protokoll::{uuid as nr, zu_oeffnen, DIENSTE, LANG, OHNE_ANTWORT};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::time::{timeout, Instant};
use uuid::Uuid;

const SUCHFRIST: Duration = Duration::from_secs(20);
const VERBINDUNGSFRIST: Duration = Duration::from_secs(20);

pub enum Auftrag {
    Verbinde(String),
    Trenne(String),
    Schreibe { id: String, merkmal: u16, daten: Vec<u8> },
    Suche(bool),
}
enum Geraeteauftrag {
    Schreibe(u16, Vec<u8>),
    Trenne,
}
pub type Melde = std::sync::Arc<dyn Fn(Value) + Send + Sync>;

/// Nummer, unter der der Kern einen Dienst oder ein Merkmal kennt.
pub fn kurz(u: &Uuid) -> Option<u16> {
    if let Some((n, _)) = LANG.iter().find(|(_, l)| Uuid::parse_str(l).is_ok_and(|l| l == *u)) {
        return Some(*n);
    }
    let k = (u.as_u128() >> 96) as u32;
    (k <= 0xFFFF && uuid_from_u16(k as u16) == *u).then_some(k as u16)
}

fn lang(n: u16) -> Uuid {
    LANG.iter().find(|l| l.0 == n).and_then(|l| Uuid::parse_str(l.1).ok()).unwrap_or_else(|| uuid_from_u16(n))
}
fn ist_dienst(n: &u16) -> bool {
    DIENSTE.iter().any(|d| d.nr == *n && d.nur_mit.is_empty())
}

struct Bt {
    adapter: Adapter,
    melde: Melde,
    /// Vom Nutzer gestartete Suche.
    suche: bool,
    /// Bekannte Geräte, die noch auftauchen müssen.
    warten: HashMap<String, Instant>,
    scannt: bool,
    /// Der Funk ist an. Eine Suche bei ausgeschaltetem Funk gilt unter Windows als gestartet, findet aber nie etwas.
    funkt: bool,
    verbunden: HashMap<String, UnboundedSender<Geraeteauftrag>>,
    fertig: UnboundedSender<(String, Option<UnboundedSender<Geraeteauftrag>>)>,
}

pub async fn laufe(mut auftraege: UnboundedReceiver<Auftrag>, melde: Melde) {
    let Some(mut erster) = naechster_echter(&mut auftraege).await else { return };
    // Ohne Bluetooth-Zugriff bleibt die App benutzbar; jeder neue Auftrag versucht es wieder.
    let (adapter, mut ereignisse) = loop {
        match oeffne().await {
            Ok(x) => break x,
            Err(_) => {
                melde(json!({ "art": "bluetooth", "an": false }));
                if let Auftrag::Verbinde(id) = erster {
                    melde(json!({ "art": "fehlgeschlagen", "id": id }));
                }
            }
        }
        match naechster_echter(&mut auftraege).await {
            Some(a) => erster = a,
            None => return,
        }
    };
    let (fertig, mut fertige) = unbounded_channel();
    let mut bt = Bt { adapter, melde, suche: false, warten: HashMap::new(), scannt: false, funkt: true, verbunden: HashMap::new(), fertig };
    // Direkt nach dem Start ist der Zustand oft noch unbekannt; ein Ereignis folgt.
    #[cfg(not(target_os = "android"))]
    let zustand = bt.adapter.adapter_state().await;
    // btleplug kennt den Zustand auf Android nicht.
    #[cfg(target_os = "android")]
    let zustand = Ok::<_, btleplug::Error>(crate::android::funk());
    bt.funkt = !matches!(zustand, Ok(CentralState::PoweredOff));
    if !bt.funkt || matches!(zustand, Ok(CentralState::PoweredOn)) {
        (bt.melde)(json!({ "art": "bluetooth", "an": bt.funkt }));
    }
    bt.auftrag(erster).await;
    let mut takt = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            a = auftraege.recv() => match a { Some(a) => bt.auftrag(a).await, None => return },
            e = ereignisse.next() => match e { Some(e) => bt.ereignis(e).await, None => return },
            Some((id, sender)) = fertige.recv() => match sender {
                Some(s) => {
                    // Während des Einrichtens schon wieder abgebrochen? Dann kam das Ereignis zu früh.
                    let steht = match bt.finde(&id).await { Some(p) => p.is_connected().await.unwrap_or(false), None => false };
                    if steht { bt.verbunden.insert(id, s); } else { (bt.melde)(json!({ "art": "getrennt", "id": id })); }
                }
                None => (bt.melde)(json!({ "art": "fehlgeschlagen", "id": id })),
            },
            _ = takt.tick() => bt.aufraeumen().await,
        }
    }
}
/// Nur Suchen und Verbinden brauchen Bluetooth. „Suche aus“ darf es nicht erst einschalten.
async fn naechster_echter(auftraege: &mut UnboundedReceiver<Auftrag>) -> Option<Auftrag> {
    loop {
        match auftraege.recv().await? {
            a @ (Auftrag::Verbinde(_) | Auftrag::Suche(true)) => return Some(a),
            _ => {}
        }
    }
}
type Ereignisse = std::pin::Pin<Box<dyn futures::Stream<Item = CentralEvent> + Send>>;
async fn oeffne() -> Result<(Adapter, Ereignisse), String> {
    #[cfg(target_os = "android")]
    crate::android::erlaubnis().await?;
    let m = Manager::new().await.map_err(|e| e.to_string())?;
    let a = m.adapters().await.map_err(|e| e.to_string())?.into_iter().next().ok_or("kein Adapter")?;
    let e = a.events().await.map_err(|e| e.to_string())?;
    #[cfg(target_os = "android")]
    let e = Box::pin(futures::stream::select(e, crate::android::funkwechsel()));
    Ok((a, e))
}

impl Bt {
    async fn auftrag(&mut self, a: Auftrag) {
        match a {
            Auftrag::Suche(an) => {
                self.suche = an;
                self.scan().await;
                if an {
                    // Schon gesehene Geräte sofort zeigen
                    for p in self.adapter.peripherals().await.unwrap_or_default() {
                        self.gesehen(&p).await;
                    }
                }
            }
            Auftrag::Verbinde(id) => match self.finde(&id).await {
                Some(p) => self.verbinde(id, p),
                None => {
                    self.warten.insert(id, Instant::now() + SUCHFRIST);
                    self.scan().await;
                }
            },
            Auftrag::Trenne(id) => {
                self.warten.remove(&id);
                if let Some(s) = self.verbunden.get(&id) {
                    let _ = s.send(Geraeteauftrag::Trenne);
                } else if let Some(p) = self.finde(&id).await {
                    tauri::async_runtime::spawn(async move { p.disconnect().await });
                }
            }
            Auftrag::Schreibe { id, merkmal, daten } => {
                if let Some(s) = self.verbunden.get(&id) {
                    let _ = s.send(Geraeteauftrag::Schreibe(merkmal, daten));
                }
            }
        }
    }
    async fn finde(&self, id: &str) -> Option<Peripheral> {
        self.adapter.peripherals().await.ok()?.into_iter().find(|p| p.id().to_string() == id)
    }
    async fn scan(&mut self) {
        let soll = self.funkt && (self.suche || !self.warten.is_empty());
        if soll && !self.scannt {
            let filter = ScanFilter { services: DIENSTE.iter().filter(|d| d.nur_mit.is_empty()).map(|d| lang(d.nr)).collect() };
            self.scannt = self.adapter.start_scan(filter).await.is_ok();
        } else if !soll && self.scannt {
            let _ = self.adapter.stop_scan().await;
            self.scannt = false;
        }
    }
    async fn aufraeumen(&mut self) {
        let jetzt = Instant::now();
        let abgelaufen: Vec<String> = self.warten.iter().filter(|(_, bis)| **bis < jetzt).map(|(id, _)| id.clone()).collect();
        for id in abgelaufen {
            self.warten.remove(&id);
            (self.melde)(json!({ "art": "fehlgeschlagen", "id": id }));
        }
        self.scan().await;
    }
    async fn gesehen(&mut self, p: &Peripheral) {
        let id = p.id().to_string();
        if self.warten.remove(&id).is_some() {
            self.scan().await;
            self.verbinde(id, p.clone());
        } else if self.suche {
            if let Ok(Some(e)) = p.properties().await {
                let dienste: Vec<u16> = e.services.iter().filter_map(kurz).filter(ist_dienst).collect();
                let zwift = e.manufacturer_data.get(&kern::click::HERSTELLER).cloned().unwrap_or_default();
                (self.melde)(json!({ "art": "gefunden", "id": id, "name": e.local_name.unwrap_or_default(), "dienste": dienste, "zwift": zwift }));
            }
        }
    }
    async fn ereignis(&mut self, e: CentralEvent) {
        match e {
            CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) => {
                if self.suche || self.warten.contains_key(&id.to_string()) {
                    if let Ok(p) = self.adapter.peripheral(&id).await {
                        self.gesehen(&p).await;
                    }
                }
            }
            CentralEvent::DeviceDisconnected(id) => {
                let id = id.to_string();
                if self.verbunden.remove(&id).is_some() {
                    (self.melde)(json!({ "art": "getrennt", "id": id }));
                }
            }
            CentralEvent::StateUpdate(z) => {
                let an = z != CentralState::PoweredOff;
                self.funkt = an;
                // Jeder Wechsel bricht eine laufende Suche ab.
                self.scannt = false;
                if !an {
                    for id in std::mem::take(&mut self.verbunden).into_keys() {
                        (self.melde)(json!({ "art": "getrennt", "id": id }));
                    }
                }
                (self.melde)(json!({ "art": "bluetooth", "an": an }));
                self.scan().await;
            }
            _ => {}
        }
    }
    /// Läuft nebenher, damit ein träges Gerät die anderen nicht aufhält.
    fn verbinde(&self, id: String, p: Peripheral) {
        let (melde, fertig) = (self.melde.clone(), self.fertig.clone());
        tauri::async_runtime::spawn(async move {
            let ergebnis = timeout(VERBINDUNGSFRIST, richte_ein(&id, &p, &melde, &fertig)).await;
            if !matches!(ergebnis, Ok(Ok(()))) {
                let _ = timeout(Duration::from_secs(5), p.disconnect()).await;
                let _ = fertig.send((id, None));
            }
        });
    }
}

async fn richte_ein(id: &str, p: &Peripheral, melde: &Melde, fertig: &UnboundedSender<(String, Option<UnboundedSender<Geraeteauftrag>>)>) -> btleplug::Result<()> {
    if !p.is_connected().await? {
        p.connect().await?;
    }
    p.discover_services().await?;
    let da: Vec<u16> = p.services().iter().filter_map(|s| kurz(&s.uuid)).collect();
    let offen = zu_oeffnen(&da);
    let mut dienste: Vec<u16> = offen.iter().map(|d| d.nr).collect();
    let merkmale: HashMap<u16, _> = p.characteristics().into_iter().filter_map(|c| kurz(&c.uuid).map(|k| (k, c))).collect();
    // Ältere Wahoo-Trainer verraten sich nur durch ein Merkmal in einem gewöhnlichen Dienst.
    if merkmale.contains_key(&nr::WAHOO_STEUERUNG) {
        dienste.push(nr::WAHOO_STEUERUNG);
    }
    let mut start = vec![];
    for m in offen.iter().flat_map(|d| d.lesen) {
        if let Some(c) = merkmale.get(m) {
            // Fehlt ein Bereich, bietet der Kern die Betriebsart nicht an.
            if let Ok(daten) = p.read(c).await {
                start.push((*m, daten));
            }
        }
    }
    let mut strom = p.notifications().await?;
    for m in offen.iter().flat_map(|d| d.hoeren) {
        if let Some(c) = merkmale.get(m).filter(|c| c.properties.intersects(CharPropFlags::NOTIFY | CharPropFlags::INDICATE)) {
            p.subscribe(c).await?;
        }
    }
    let name = p.properties().await?.and_then(|e| e.local_name).unwrap_or_default();
    let (sender, mut auftraege) = unbounded_channel();
    melde(json!({ "art": "verbunden", "id": id, "name": name, "dienste": dienste }));
    let _ = fertig.send((id.to_string(), Some(sender)));
    for (m, daten) in start {
        melde(json!({ "art": "daten", "id": id, "merkmal": m, "daten": daten }));
    }
    let (kennung, melde2) = (id.to_string(), melde.clone());
    let empfang = tauri::async_runtime::spawn(async move {
        while let Some(n) = strom.next().await {
            if let Some(m) = kurz(&n.uuid) {
                melde2(json!({ "art": "daten", "id": kennung, "merkmal": m, "daten": n.value }));
            }
        }
    });
    // Befehle streng nacheinander. Scheitert einer, erfährt es der Kern und reagiert darauf.
    let (kennung, melde, p) = (id.to_string(), melde.clone(), p.clone());
    tauri::async_runtime::spawn(async move {
        while let Some(a) = auftraege.recv().await {
            match a {
                Geraeteauftrag::Schreibe(m, d) => {
                    let gut = match merkmale.get(&m) {
                        Some(c) => {
                            let ohne = OHNE_ANTWORT.contains(&m) && c.properties.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE);
                            let art = if c.properties.contains(CharPropFlags::WRITE) && !ohne { WriteType::WithResponse } else { WriteType::WithoutResponse };
                            matches!(timeout(Duration::from_secs(3), p.write(c, &d, art)).await, Ok(Ok(())))
                        }
                        None => false,
                    };
                    if !gut {
                        melde(json!({ "art": "schreibfehler", "id": kennung }));
                    }
                }
                Geraeteauftrag::Trenne => {
                    let _ = p.disconnect().await;
                }
            }
        }
        // Verbindung vorbei: Beim nächsten Mal wird neu abonniert.
        empfang.abort();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn suche_aus_oeffnet_kein_bluetooth() {
        let (s, mut r) = unbounded_channel();
        let _ = (s.send(Auftrag::Suche(false)), s.send(Auftrag::Trenne("x".into())), s.send(Auftrag::Suche(true)));
        assert!(matches!(naechster_echter(&mut r).await, Some(Auftrag::Suche(true))));
        drop(s);
        assert!(naechster_echter(&mut r).await.is_none());
    }
    #[test]
    fn kurze_nummern() {
        assert_eq!(kurz(&uuid_from_u16(0x1826)), Some(0x1826));
        assert_eq!(kurz(&Uuid::from_u128(0x00001826_0000_1000_8000_000000000000)), None);
        for (n, l) in LANG {
            assert_eq!((kurz(&lang(n)), lang(n).to_string().as_str()), (Some(n), l));
        }
    }
}
