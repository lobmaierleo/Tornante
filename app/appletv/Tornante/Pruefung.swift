#if DEBUG
import Foundation

/// Kurze simulierte Einheit im Simulator, gestartet von `pruefung/appletv.sh`. Jeder Halt wird dort fotografiert.
@MainActor enum Pruefung {
    static let seite = Notification.Name("pruefung.seite")
    private struct Fehler: Error { let text: String }

    static func laufe() async {
        setvbuf(stdout, nil, _IOLBF, 0)
        do {
            let z = Zustand.eins
            Kern.tempo = 20
            z.aendere("sprache", "de")
            func bis(_ was: String, _ s: Double = 20, _ gilt: () -> Bool) async throws {
                for _ in 0..<Int(s * 10) { if gilt() { return }; try await Task.sleep(for: .milliseconds(100)) }
                throw Fehler(text: "\(was) nicht erreicht")
            }
            func halt(_ name: String) async throws { try await Task.sleep(for: .milliseconds(900)); print("BILD \(name)"); try await Task.sleep(for: .seconds(4)) }
            if let o = z.a?.offen {
                try await halt("offen")
                guard o.dauer_s > 5 else { throw Fehler(text: "Offene Fahrt zu kurz") }
                z.tu("fortsetzen")
                z.tu("weiter")
                try await bis("Weiterfahrt") { z.a?.fahrt?.pausiert == nil && z.a?.fahrt?.abweichung == "im_ziel" }
                print("✓ Nach dem Absturz fortgesetzt, gesichert bis \(uhr(o.dauer_s))")
                z.verlassen()
                try await bis("Pause beim Verlassen") { z.a?.fahrt?.pausiert != nil && Kern.rufeStand()["steuerung_offen"] as? Bool == false }
                print("✓ Beim Verlassen der App ist der Widerstand weg")
                z.tu("beenden")
                try await bis("Zusammenfassung") { z.a?.fahrt == nil && z.einheit != nil }
                try await halt("einheit")
                guard let e = (lies([Einheit].self, z.rufe(["art": "verlauf"])["antwort"]) ?? []).first,
                      let b = (z.rufe(["art": "fit", "id": e.id, "stuecke": z.stuecke(e.id)])["antwort"] as? [String: Any])?["bytes"] as? [NSNumber], b.count > 500 else { throw Fehler(text: "FIT-Datei fehlt") }
                print("✓ Einheit gespeichert, FIT mit \(b.count) Bytes, \(dateiname(e))")
                z.einheit = nil
                for s in ["workouts", "verlauf", "geraete", "handy", "profil"] { NotificationCenter.default.post(name: seite, object: s); try await halt(s) }
                print("BESTANDEN")
                return
            }
            try await halt("leer")
            let zwo = "<workout_file><name>Schwelle 3 × 10</name><workout><Warmup Duration=\"300\" PowerLow=\"0.45\" PowerHigh=\"0.75\"/><IntervalsT Repeat=\"3\" OnDuration=\"600\" OffDuration=\"180\" OnPower=\"0.98\" OffPower=\"0.5\"/><Cooldown Duration=\"300\" PowerLow=\"0.6\" PowerHigh=\"0.4\"/></workout></workout_file>"
            let r = z.tu("importiere", ["dateiname": "schwelle.zwo", "text": zwo])
            guard let id = (r["antwort"] as? [String: Any])?["id"] as? String else { throw Fehler(text: "ZWO: \(r["fehler"] ?? "")") }
            z.tu("waehle", ["workout": id])
            z.tu("demo", ["an": true])
            try await bis("Demo-Geräte") { z.a?.geraete.contains { $0.trainer && $0.zustand == "verbunden" } == true }
            try await halt("start")
            z.tu("losfahren", ["workout": id])
            try await bis("Im Ziel") { z.a?.fahrt?.abweichung == "im_ziel" }
            z.tu("ueberspringen")
            try await bis("Im Ziel nach dem Überspringen") { z.a?.fahrt?.abweichung == "im_ziel" && (z.a?.werte.leistung ?? 0) > 150 }
            print("✓ Workout läuft, Überspringen, Leistung im Ziel")
            z.tu("pause")
            let vorher = z.a?.fahrt?.zeit_s
            try await Task.sleep(for: .seconds(1))
            guard z.a?.fahrt?.zeit_s == vorher else { throw Fehler(text: "Zeit läuft in der Pause") }
            z.tu("weiter")
            print("✓ Pause hält die Zeit an")
            try await bis("Wieder im Ziel") { z.a?.fahrt?.abweichung == "im_ziel" }
            try await halt("fahrt")
            print("TEIL1")
        } catch { print("✗ \((error as? Fehler)?.text ?? String(describing: error))"); print("FEHLGESCHLAGEN") }
    }
}
#endif
