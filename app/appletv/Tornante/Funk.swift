import CoreBluetooth
import Foundation

/// Bluetooth: verbindet, abonniert und reicht Bytes durch. Was sie bedeuten, weiß nur der Kern. Gleiches Verhalten wie `mac/src/bluetooth.rs`.
@MainActor final class Funk: NSObject {
    struct Dienst: Decodable { let nr: UInt16; let lesen: [UInt16]; let hoeren: [UInt16]; let schreiben: [UInt16]; let allein: Bool; let nur_mit: [UInt16] }
    struct Lang: Decodable {
        let nr: UInt16, lang: String
        init(from d: Decoder) throws { var c = try d.unkeyedContainer(); nr = try c.decode(UInt16.self); lang = try c.decode(String.self) }
    }
    struct Arten: Decodable { let dienste: [Dienst]; let lang: [Lang]; let kennzeichen: [UInt16]; let ohne_antwort: [UInt16] }
    private final class Verbindung {
        let p: CBPeripheral
        var dienste: [UInt16] = [], schreibt: [UInt16: CBCharacteristic] = [:], start: [(UInt16, [UInt8])] = []
        /// Worauf das Einrichten noch wartet
        var suchen = 0, lesen: Set<CBUUID> = [], hoeren: Set<CBUUID> = [], bereit = false
        var schlange: [(UInt16, [UInt8])] = [], schreibt_gerade = false, trennen = false, auftrag = 0
        var frist: Task<Void, Never>?
        init(_ p: CBPeripheral) { self.p = p }
    }
    private let arten: Arten, melde: ([String: Any]) -> Void
    private let kurz: [CBUUID: UInt16]
    private var zentrale: CBCentralManager?
    private var sucht = false, wartend: Set<String> = [], verbindungen: [String: Verbindung] = [:]

    init(arten: Arten, melde: @escaping ([String: Any]) -> Void) {
        self.arten = arten
        self.melde = melde
        kurz = Dictionary(uniqueKeysWithValues: arten.lang.map { (CBUUID(string: $0.lang), $0.nr) })
    }
    private func nummer(_ u: CBUUID) -> UInt16? { kurz[u] ?? (u.data.count == 2 ? UInt16(u.data[0]) << 8 | UInt16(u.data[1]) : nil) }
    private func uuid(_ n: UInt16) -> CBUUID { arten.lang.first { $0.nr == n }.map { CBUUID(string: $0.lang) } ?? CBUUID(string: String(format: "%04X", n)) }

    /// Erst jetzt fragt tvOS nach der Erlaubnis.
    private func oeffne() { if zentrale == nil { zentrale = CBCentralManager(delegate: self, queue: .main) } }
    private var an: Bool { zentrale?.state == .poweredOn }

    func suche(_ an: Bool) {
        sucht = an
        if an { oeffne() }
        stelleSuche()
    }
    private func stelleSuche() {
        guard an, let zentrale else { return }
        if sucht { zentrale.scanForPeripherals(withServices: arten.dienste.filter { $0.nur_mit.isEmpty }.map { uuid($0.nr) }) } else { zentrale.stopScan() }
    }
    func verbinde(_ id: String) {
        oeffne()
        guard an, let zentrale else { wartend.insert(id); return }
        guard let u = UUID(uuidString: id), let p = verbindungen[id]?.p ?? zentrale.retrievePeripherals(withIdentifiers: [u]).first else { return melde(["art": "fehlgeschlagen", "id": id]) }
        let v = Verbindung(p)
        verbindungen[id]?.frist?.cancel()
        verbindungen[id] = v
        p.delegate = self
        zentrale.connect(p)
        v.frist = Task { [weak self] in
            try? await Task.sleep(for: .seconds(20))
            if !Task.isCancelled, !v.bereit { self?.scheitere(v) }
        }
    }
    private func scheitere(_ v: Verbindung) {
        let id = v.p.identifier.uuidString
        guard verbindungen[id] === v else { return }
        v.frist?.cancel()
        verbindungen[id] = nil
        zentrale?.cancelPeripheralConnection(v.p)
        melde(["art": "fehlgeschlagen", "id": id])
    }
    func trenne(_ id: String) {
        wartend.remove(id)
        guard let v = verbindungen[id] else { return }
        // Erst ausstehende Befehle (Zurücksetzen) fertig senden
        v.trennen = true
        sendeWeiter(v)
    }
    func schreibe(_ id: String, _ merkmal: UInt16, _ daten: [UInt8]) {
        guard let v = verbindungen[id], v.bereit else { return }
        v.schlange.append((merkmal, daten))
        sendeWeiter(v)
    }
    /// Befehle streng nacheinander
    private func sendeWeiter(_ v: Verbindung) {
        while !v.schreibt_gerade, !v.schlange.isEmpty {
            let (m, d) = v.schlange.removeFirst()
            guard let c = v.schreibt[m] else { melde(["art": "schreibfehler", "id": v.p.identifier.uuidString]); continue }
            let ohne = arten.ohne_antwort.contains(m) && c.properties.contains(.writeWithoutResponse)
            if c.properties.contains(.write), !ohne {
                v.schreibt_gerade = true
                v.auftrag += 1
                let nr = v.auftrag
                v.p.writeValue(Data(d), for: c, type: .withResponse)
                // Bleibt die Bestätigung aus, darf das die nächsten Befehle nicht aufhalten.
                Task { [weak self] in
                    try? await Task.sleep(for: .seconds(3))
                    if v.schreibt_gerade, v.auftrag == nr { self?.fertig(v, gut: false) }
                }
            } else { v.p.writeValue(Data(d), for: c, type: .withoutResponse) }
        }
        if v.trennen, !v.schreibt_gerade { zentrale?.cancelPeripheralConnection(v.p) }
    }
    private func fertig(_ v: Verbindung, gut: Bool) {
        v.schreibt_gerade = false
        if !gut { melde(["art": "schreibfehler", "id": v.p.identifier.uuidString]) }
        sendeWeiter(v)
    }
    private func pruefeBereit(_ v: Verbindung) {
        guard !v.bereit, v.suchen == 0, v.lesen.isEmpty, v.hoeren.isEmpty else { return }
        v.bereit = true
        v.frist?.cancel()
        let id = v.p.identifier.uuidString
        melde(["art": "verbunden", "id": id, "name": v.p.name ?? "", "dienste": v.dienste])
        for (m, d) in v.start { melde(["art": "daten", "id": id, "merkmal": m, "daten": d]) }
    }
    private func ende(_ p: CBPeripheral) {
        let id = p.identifier.uuidString
        guard let v = verbindungen.removeValue(forKey: id) else { return }
        v.frist?.cancel()
        melde(["art": v.bereit ? "getrennt" : "fehlgeschlagen", "id": id])
    }
}

// CoreBluetooth ruft auf der Hauptschlange zurück, siehe `CBCentralManager(queue: .main)`.
extension Funk: @preconcurrency CBCentralManagerDelegate, @preconcurrency CBPeripheralDelegate {
    func centralManagerDidUpdateState(_ c: CBCentralManager) {
        if c.state == .unknown || c.state == .resetting { return }
        melde(["art": "bluetooth", "an": an])
        if an {
            stelleSuche()
            let w = wartend
            wartend = []
            w.forEach(verbinde)
        } else {
            for v in verbindungen.values { v.frist?.cancel() }
            let ids = verbindungen.keys
            verbindungen = [:]
            ids.forEach { melde(["art": "getrennt", "id": $0]) }
        }
    }
    func centralManager(_ c: CBCentralManager, didDiscover p: CBPeripheral, advertisementData w: [String: Any], rssi: NSNumber) {
        guard sucht else { return }
        let dienste = (w[CBAdvertisementDataServiceUUIDsKey] as? [CBUUID] ?? []).compactMap(nummer).filter { n in arten.dienste.contains { $0.nr == n && $0.nur_mit.isEmpty } }
        let hersteller = w[CBAdvertisementDataManufacturerDataKey] as? Data
        // Zwift trägt die Herstellernummer 0x094A, die Daten folgen danach.
        let zwift = hersteller.map { $0.count > 2 && $0[0] == 0x4A && $0[1] == 0x09 ? [UInt8]($0.dropFirst(2)) : [] } ?? []
        melde(["art": "gefunden", "id": p.identifier.uuidString, "name": w[CBAdvertisementDataLocalNameKey] as? String ?? p.name ?? "", "dienste": dienste, "zwift": zwift])
    }
    func centralManager(_ c: CBCentralManager, didConnect p: CBPeripheral) { p.discoverServices(nil) }
    func centralManager(_ c: CBCentralManager, didFailToConnect p: CBPeripheral, error: Error?) { ende(p) }
    func centralManager(_ c: CBCentralManager, didDisconnectPeripheral p: CBPeripheral, error: Error?) { ende(p) }

    func peripheral(_ p: CBPeripheral, didDiscoverServices error: Error?) {
        guard let v = verbindungen[p.identifier.uuidString] else { return }
        if error != nil { return scheitere(v) }
        let da = Dictionary((p.services ?? []).compactMap { s in nummer(s.uuid).map { ($0, s) } }, uniquingKeysWith: { a, _ in a })
        // Dieselbe Regel wie `zu_oeffnen` im Kern
        for d in arten.dienste where da[d.nr] != nil {
            if (d.allein && !v.dienste.isEmpty) || (!d.nur_mit.isEmpty && !d.nur_mit.contains(where: v.dienste.contains)) { continue }
            v.dienste.append(d.nr)
        }
        v.suchen = v.dienste.count
        for n in v.dienste { p.discoverCharacteristics(nil, for: da[n]!) }
        pruefeBereit(v)
    }
    func peripheral(_ p: CBPeripheral, didDiscoverCharacteristicsFor s: CBService, error: Error?) {
        guard let v = verbindungen[p.identifier.uuidString] else { return }
        v.suchen -= 1
        if let n = nummer(s.uuid), let d = arten.dienste.first(where: { $0.nr == n }) {
            for c in s.characteristics ?? [] {
                guard let m = nummer(c.uuid) else { continue }
                if arten.kennzeichen.contains(m), !v.dienste.contains(m) { v.dienste.append(m) }
                if d.schreiben.contains(m) { v.schreibt[m] = c }
                if d.lesen.contains(m), c.properties.contains(.read) { v.lesen.insert(c.uuid); p.readValue(for: c) }
                if d.hoeren.contains(m), !c.properties.isDisjoint(with: [.notify, .indicate]) { v.hoeren.insert(c.uuid); p.setNotifyValue(true, for: c) }
            }
        }
        pruefeBereit(v)
    }
    func peripheral(_ p: CBPeripheral, didUpdateNotificationStateFor c: CBCharacteristic, error: Error?) {
        guard let v = verbindungen[p.identifier.uuidString] else { return }
        if error != nil, !v.bereit { return scheitere(v) }
        v.hoeren.remove(c.uuid)
        pruefeBereit(v)
    }
    func peripheral(_ p: CBPeripheral, didUpdateValueFor c: CBCharacteristic, error: Error?) {
        guard let v = verbindungen[p.identifier.uuidString], let m = nummer(c.uuid) else { return }
        let daten = error == nil ? [UInt8](c.value ?? Data()) : nil
        if v.bereit {
            if let daten { melde(["art": "daten", "id": p.identifier.uuidString, "merkmal": m, "daten": daten]) }
        } else if v.lesen.remove(c.uuid) != nil {
            // Fehlt ein Bereich, bietet der Kern die Betriebsart nicht an.
            if let daten { v.start.append((m, daten)) }
            pruefeBereit(v)
        }
    }
    func peripheral(_ p: CBPeripheral, didWriteValueFor c: CBCharacteristic, error: Error?) {
        guard let v = verbindungen[p.identifier.uuidString], v.schreibt_gerade else { return }
        fertig(v, gut: error == nil)
    }
}
