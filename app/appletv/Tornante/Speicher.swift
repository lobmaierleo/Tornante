import Foundation
import SQLite3

/// Dieselbe Schlüssel-Wert-Tabelle wie in den anderen Hüllen (`mac/src/speicher.rs`).
/// Apps auf dem Apple TV haben keinen dauerhaften Ordner, nur einen Zwischenspeicher, den tvOS bei Platzmangel leeren darf.
/// Einstellungen, Geräte und Workouts liegen deshalb zusätzlich in den Voreinstellungen, die bleiben; Fahrten holt man aufs Handy.
final class Speicher {
    typealias Zeile = (tabelle: String, schluessel: String, wert: String?)
    private var db: OpaquePointer?
    private let klein: Set<String> = ["einstellungen", "geraete", "workouts"]
    private let KOPIE = "eintraege"
    private static let BLEIBT = unsafeBitCast(-1, to: sqlite3_destructor_type.self)

    init() throws {
        let ordner = try FileManager.default.url(for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        guard sqlite3_open(ordner.appending(path: "indoor-cycling.sqlite").path, &db) == SQLITE_OK,
              fuehre("PRAGMA journal_mode=WAL"),
              fuehre("CREATE TABLE IF NOT EXISTS eintraege (tabelle TEXT NOT NULL, schluessel TEXT NOT NULL, wert TEXT NOT NULL, PRIMARY KEY (tabelle, schluessel)) WITHOUT ROWID")
        else { throw CocoaError(.fileReadUnknown) }
        // Zwischenspeicher geleert: aus der Kopie wiederherstellen
        if lade("einstellungen").isEmpty && lade("workouts").isEmpty, let k = UserDefaults.standard.dictionary(forKey: KOPIE) as? [String: String] {
            _ = schreibe(k.compactMap { s, w in
                let t = s.split(separator: "/", maxSplits: 1)
                return t.count == 2 ? (String(t[0]), String(t[1]), w) : nil
            })
        }
    }
    @discardableResult private func fuehre(_ sql: String) -> Bool { sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK }

    /// Alles oder nichts.
    func speichere(_ zeilen: [Zeile]) -> Bool {
        guard schreibe(zeilen) else { return false }
        let kleine = zeilen.filter { klein.contains($0.tabelle) }
        if !kleine.isEmpty {
            var k = UserDefaults.standard.dictionary(forKey: KOPIE) as? [String: String] ?? [:]
            for z in kleine { k["\(z.tabelle)/\(z.schluessel)"] = z.wert }
            // Ab 1 MB beendet tvOS die App. Darüber bleibt nur der Zwischenspeicher.
            if k.reduce(0, { $0 + $1.key.utf8.count + $1.value.utf8.count }) < 450_000 { UserDefaults.standard.set(k, forKey: KOPIE) }
        }
        return true
    }
    private func schreibe(_ zeilen: [Zeile]) -> Bool {
        guard fuehre("BEGIN") else { return false }
        for z in zeilen {
            let sql = z.wert == nil ? "DELETE FROM eintraege WHERE tabelle = ? AND schluessel = ?" : "INSERT OR REPLACE INTO eintraege VALUES (?, ?, ?)"
            guard binde(sql, [z.tabelle, z.schluessel] + (z.wert.map { [$0] } ?? []), { _ in }) else { fuehre("ROLLBACK"); return false }
        }
        if fuehre("COMMIT") { return true }
        fuehre("ROLLBACK")
        return false
    }
    func lade(_ tabelle: String, _ praefix: String = "") -> [[String]] {
        var r: [[String]] = []
        _ = binde("SELECT tabelle, schluessel, wert FROM eintraege WHERE tabelle = ?1 AND substr(schluessel, 1, length(?2)) = ?2 ORDER BY schluessel", [tabelle, praefix]) { s in
            r.append((0..<3).map { String(cString: sqlite3_column_text(s, $0)) })
        }
        return r
    }
    private func binde(_ sql: String, _ werte: [String], _ zeile: (OpaquePointer?) -> Void) -> Bool {
        var s: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &s, nil) == SQLITE_OK else { return false }
        defer { sqlite3_finalize(s) }
        for (i, w) in werte.enumerated() { sqlite3_bind_text(s, Int32(i + 1), w, -1, Self.BLEIBT) }
        while true {
            switch sqlite3_step(s) {
            case SQLITE_ROW: zeile(s)
            case SQLITE_DONE: return true
            default: return false
            }
        }
    }
}
