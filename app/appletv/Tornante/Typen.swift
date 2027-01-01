import Foundation

// Der Teil der Strukturen aus kern/src/app.rs, den die Fernsehoberfläche zeigt; Namen wie dort, siehe auch ui/src/typen.ts.
struct Block: Decodable, Hashable { let dauer: Double; let art: String; let leistung: [Double]?; let steigung: [Double]? }
struct Workout: Decodable, Identifiable, Hashable { let id: String; let name: String; let beschreibung: String; let dauer_s: Double; let mittel_w: Double; let intervall_w: Double?; let bloecke: [Block] }
struct Geraet: Decodable, Identifiable { let id: String; let name: String; let zustand: String; let gewollt: Bool; let trainer: Bool; let click: Bool }
struct Gefunden: Decodable, Identifiable { let id: String; let name: String }
struct Werte: Decodable { let leistung: Double?; let trittfrequenz: Double?; let puls: Double?; let tempo: Double? }
struct Profil: Decodable { let ftp: Double; let zonen: [Double]; let toene: Bool; let sprache: String }
struct Stellwert: Decodable { let was: String; let wert: Double }
struct Danach: Decodable { let art: String; let dauer_s: Double; let watt: Double?; let steigung: Double?; let tf: Double? }
struct Schaltung: Decodable { let gang: Int; let gaenge: Int }
struct Offen: Decodable { let id: String; let name: String; let dauer_s: Double }
struct Fahrt: Decodable {
    let workout: Workout?; let ftp: Double; let pausiert: String?; let zeit_s: Double; let titel: String; let rest_s: Double?; let position_s: Double?
    let danach: Danach?; let text: String?; let ziel_w: Double?; let ziel_steigung: Double?; let schaltung: Schaltung?; let abweichung: String?; let ziel_tf: Double?; let abweichung_tf: String?
    let modus: String; let modi: [String]; let stellwert: Stellwert?; let hinweise: [String]
}
struct Ansicht: Decodable {
    let sprache: String; let bluetooth: Bool; let demo: Bool; let profil: Profil; let geraete: [Geraet]; let gefunden: [Gefunden]; let werte: Werte
    let vorschlag: Workout?; let offen: Offen?; let fahrt: Fahrt?; let zuletzt: String?; let meldung: String?
}
struct Kennzahlen: Decodable { let dauer_s: Double; let leistung: Double?; let puls: Double?; let trittfrequenz: Double?; let distanz_m: Double; let arbeit_kj: Double }
struct Einheit: Decodable, Identifiable { let id: String; let start: Double; let zone_min: Double; let name: String; let werte: Kennzahlen; let demo: Bool }

func lies<T: Decodable>(_ als: T.Type, _ json: Any?) -> T? {
    guard let json, !(json is NSNull), let d = try? JSONSerialization.data(withJSONObject: json, options: .fragmentsAllowed) else { return nil }
    do { return try JSONDecoder().decode(als, from: d) } catch { print("✗ \(als): \(error)"); return nil }
}
