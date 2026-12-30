import AVFoundation
import SwiftUI
import UIKit

/// Hält die letzte Ansicht des Kerns und führt seine Wirkungen aus.
@MainActor final class Zustand: ObservableObject {
    static let eins = Zustand()
    @Published private(set) var a: Ansicht?
    @Published var startfehler: String?
    @Published var hinweis: String?
    /// Zusammenfassung, die gerade offen ist
    @Published var einheit: String?
    private var speicher: Speicher?, funk: Funk?, takt: Timer?, profil: [String: Any] = [:]
    private var ausblenden: Task<Void, Never>?
    private let toene = Toene()

    func starte() {
        guard speicher == nil else { return }
        do {
            let s = try Speicher()
            speicher = s
            guard let arten = lies(Funk.Arten.self, Kern.rufe(["art": "geraetearten"])["antwort"]) else { throw CocoaError(.coderInvalidValue) }
            funk = Funk(arten: arten) { [weak self] e in _ = self?.rufe(e) }
            var e = ["einstellungen", "geraete", "workouts", "einheiten", "stand"].flatMap { s.lade($0) }
            for z in e where z[0] == "stand" { e += s.lade("punkte", z[1] + "/") }
            rufe(["art": "start", "sprache": Locale.preferredLanguages.first ?? "en", "bluetooth": true, "zone_min": TimeZone.current.secondsFromGMT() / 60, "eintraege": e])
            takt = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { _ in Task { @MainActor in Zustand.eins.rufe(["art": "takt"]) } }
        } catch { startfehler = String(describing: error) }
    }

    @discardableResult func rufe(_ eingabe: [String: Any]) -> [String: Any] {
        let r = Kern.rufe(eingabe)
        if let roh = r["ansicht"] as? [String: Any], let neu = lies(Ansicht.self, roh) {
            profil = roh["profil"] as? [String: Any] ?? [:]
            let vorher = a
            Texte.sprache = neu.sprache
            a = neu
            if vorher?.fahrt != nil, neu.fahrt == nil {
                if let z = neu.zuletzt { einheit = z } else { melde(t("Die Fahrt war zu kurz zum Speichern.")) }
            }
        }
        for w in r["wirkungen"] as? [[String: Any]] ?? [] { wirke(w) }
        return r
    }
    /// Eingabe des Nutzers: Fehler werden gezeigt.
    @discardableResult func tu(_ art: String, _ daten: [String: Any] = [:]) -> [String: Any] {
        let r = rufe(daten.merging(["art": art]) { $1 })
        if let f = r["fehler"] as? String { melde(f) }
        return r
    }
    func melde(_ text: String) {
        hinweis = text
        ausblenden?.cancel()
        ausblenden = Task { try? await Task.sleep(for: .seconds(6)); if !Task.isCancelled { hinweis = nil } }
    }
    func aendere(_ was: String, _ wert: Any) { tu("profil", ["profil": profil.merging([was: wert, "eingerichtet": true]) { $1 }]) }
    func stuecke(_ id: String) -> [String] { speicher?.lade("punkte", id + "/").map { $0[2] } ?? [] }

    private func wirke(_ w: [String: Any]) {
        let id = w["id"] as? String ?? "", an = w["an"] as? Bool ?? false
        switch w["art"] as? String {
        case "verbinde": funk?.verbinde(id)
        case "trenne": funk?.trenne(id)
        case "schreibe": funk?.schreibe(id, (w["merkmal"] as? NSNumber)?.uint16Value ?? 0, (w["daten"] as? [NSNumber] ?? []).map(\.uint8Value))
        case "suche": funk?.suche(an)
        case "ton": toene.spiele(w["ton"] as? String ?? "")
        case "wach_bleiben": UIApplication.shared.isIdleTimerDisabled = an
        case "speichere":
            let z = (w["eintraege"] as? [[Any]] ?? []).compactMap { e -> Speicher.Zeile? in
                guard e.count == 3, let t = e[0] as? String, let s = e[1] as? String else { return nil }
                return (t, s, e[2] as? String)
            }
            if speicher?.speichere(z) != true { melde(t("Speichern fehlgeschlagen. Der Speicher des Apple TV ist voll.")) }
        default: break
        }
    }

    /// tvOS hält Apps im Hintergrund an. Vorher muss der Widerstand weg, dafür gibt es ein paar Sekunden Aufschub.
    func verlassen() {
        guard let f = a?.fahrt, f.pausiert == nil || f.pausiert == "stillstand" else { return }
        var aufschub = UIBackgroundTaskIdentifier.invalid
        aufschub = UIApplication.shared.beginBackgroundTask { UIApplication.shared.endBackgroundTask(aufschub) }
        rufe(["art": "pause"])
        Task {
            for _ in 0..<16 {
                try? await Task.sleep(for: .milliseconds(250))
                if (Kern.rufeStand()["steuerung_offen"] as? Bool) != true { break }
            }
            try? await Task.sleep(for: .milliseconds(300))
            UIApplication.shared.endBackgroundTask(aufschub)
        }
    }
}

extension Kern {
    /// Über den Zustand, damit keine Wirkung verloren geht.
    static func rufeStand() -> [String: Any] { Zustand.eins.rufe(["art": "takt"])["ansicht"] as? [String: Any] ?? [:] }
}

/// Dieselben Töne wie `ui/src/toene.ts`
@MainActor private final class Toene {
    private let maschine = AVAudioEngine(), spieler = AVAudioPlayerNode()
    private let form = AVAudioFormat(standardFormatWithSampleRate: 44_100, channels: 1)!
    private var laeuft = false

    func spiele(_ ton: String) {
        let folge: [(Double, Double, Double)] = switch ton {
        case "vorwarnung": [(740, 0, 0.14)]
        case "wechsel": [(1110, 0, 0.45)]
        default: [(740, 0, 0.16), (930, 0.18, 0.16), (1110, 0.36, 0.5)]
        }
        if !laeuft {
            // Musik aus anderen Apps läuft weiter.
            try? AVAudioSession.sharedInstance().setCategory(.ambient)
            maschine.attach(spieler)
            maschine.connect(spieler, to: maschine.mainMixerNode, format: form)
            laeuft = (try? maschine.start()) != nil
        }
        guard laeuft, maschine.isRunning, let l = folge.last, let b = AVAudioPCMBuffer(pcmFormat: form, frameCapacity: AVAudioFrameCount((l.1 + l.2) * 44_100)) else { laeuft = maschine.isRunning; return }
        b.frameLength = b.frameCapacity
        let d = b.floatChannelData![0]
        for i in 0..<Int(b.frameLength) {
            let s = Double(i) / 44_100
            var summe = 0.0
            for (hoehe, beginn, dauer) in folge {
                let r = s - beginn
                guard r >= 0, r < dauer else { continue }
                let huelle: Double = min(1.0, r / 0.01, (dauer - r) / 0.04)
                let welle: Double = sin(2.0 * Double.pi * hoehe * r)
                summe += welle * 0.35 * huelle
            }
            d[i] = Float(summe)
        }
        spieler.scheduleBuffer(b)
        spieler.play()
    }
}
