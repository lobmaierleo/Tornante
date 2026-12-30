import Foundation

/// Übersetzt wie `ui/src/sprache.svelte.ts`; der deutsche Text ist der Schlüssel. `Texte.json` baut `texte.mjs` aus den Texten der Oberfläche
/// und aus `texte.json`. Fehlt dort einer, bricht der Bau ab.
enum Texte {
    static var sprache = "en"
    private static let alle: [String: [String: String]] = {
        guard let u = Bundle.main.url(forResource: "Texte", withExtension: "json"), let d = try? Data(contentsOf: u) else { return [:] }
        return (try? JSONDecoder().decode([String: [String: String]].self, from: d)) ?? [:]
    }()
    static func hole(_ s: String, _ werte: [String: Any]) -> String {
        // „Pause#Abschnitt“: Der Zusatz trennt nur Bedeutungen.
        var r = sprache == "de" ? String(s.split(separator: "#")[0]) : alle[s]?[sprache] ?? s
        for (k, w) in werte { r = r.replacingOccurrences(of: "{\(k)}", with: "\(w)") }
        return r
    }
}
func t(_ s: String, _ werte: [String: Any] = [:]) -> String { Texte.hole(s, werte) }

let ARTEN = ["einfahren": "Einfahren", "intervall": "Intervall", "pause": "Pause#Abschnitt", "fahren": "Gleichmäßig", "ausfahren": "Ausfahren", "frei": "Frei fahren"]
let MODI = ["erg": "ERG", "steigung": "Steigung", "widerstand": "Widerstand", "ohne": "Ohne"]
let GRUENDE = ["nutzer": "Pausiert", "trainer_getrennt": "Pausiert: Trainer getrennt", "steuerfehler": "Pausiert: Trainer reagiert nicht", "unterbrochen": "Pausiert", "wiederhergestellt": "Bereit zum Weiterfahren", "stillstand": "Tritt los"]

func uhr(_ s: Double) -> String {
    let s = max(0, Int(s)), h = s / 3600, m = s / 60 % 60
    return h > 0 ? String(format: "%d:%02d:%02d", h, m, s % 60) : String(format: "%d:%02d", m, s % 60)
}
func ganz(_ x: Double?) -> String { x.map { String(Int($0.rounded())) } ?? "–" }
func minuten(_ s: Double) -> Int { max(1, Int((s / 60).rounded())) }
func prozent(_ x: Double) -> String { x.formatted(.number.precision(.fractionLength(0...1)).locale(Locale(identifier: Texte.sprache))).replacingOccurrences(of: "-", with: "−") + " %" }
func stellwert(_ s: Stellwert) -> String {
    switch s.was {
    case "leistung": ganz(s.wert) + " W"
    case "gang": t("Gang {nr}", ["nr": Int(s.wert)])
    default: prozent(s.wert)
    }
}
func datum(_ e: Einheit) -> String {
    var f = Date.FormatStyle(date: .abbreviated, time: .shortened, locale: Locale(identifier: Texte.sprache))
    f.timeZone = TimeZone(secondsFromGMT: Int(e.zone_min) * 60) ?? .current
    return Date(timeIntervalSince1970: e.start).formatted(f)
}
func dateiname(_ e: Einheit) -> String {
    let f = DateFormatter()
    f.locale = Locale(identifier: "en_US_POSIX")
    f.timeZone = TimeZone(secondsFromGMT: Int(e.zone_min) * 60)
    f.dateFormat = "yyyy-MM-dd HH-mm"
    return "\(f.string(from: Date(timeIntervalSince1970: e.start))) \(e.name.components(separatedBy: CharacterSet(charactersIn: "/\\:*?\"<>|").union(.controlCharacters)).joined(separator: " ")).fit"
}
