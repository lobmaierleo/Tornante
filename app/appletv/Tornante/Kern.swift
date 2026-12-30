import Foundation

/// Die drei Funktionen aus `wasm/src/lib.rs`, hier als Bibliothek eingebunden. Der Kern kennt nur einen Faden: immer den der Oberfläche.
@_silgen_name("platz") private func platz(_ n: Int) -> UnsafeMutablePointer<UInt8>
@_silgen_name("puffer") private func puffer() -> UnsafePointer<UInt8>
@_silgen_name("aufruf") private func aufruf(_ jetzt: Double, _ unix: Double) -> Int

@MainActor enum Kern {
    /// Nur für die Prüfung: So viel schneller läuft die Zeit in der Demo.
    static var tempo = 1.0
    private static var uhr = 0.0, zuletzt = ProcessInfo.processInfo.systemUptime

    static func rufe(_ eingabe: [String: Any]) -> [String: Any] {
        guard let e = try? JSONSerialization.data(withJSONObject: eingabe) else { return [:] }
        let jetzt = ProcessInfo.processInfo.systemUptime
        uhr += (jetzt - zuletzt) * 1000 * tempo
        zuletzt = jetzt
        e.copyBytes(to: platz(e.count), count: e.count)
        let n = aufruf(uhr, Date().timeIntervalSince1970 * 1000)
        let r = Data(bytes: puffer(), count: n)
        return (try? JSONSerialization.jsonObject(with: r)) as? [String: Any] ?? [:]
    }
}
