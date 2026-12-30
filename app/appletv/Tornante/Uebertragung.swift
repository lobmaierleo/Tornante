import CoreImage.CIFilterBuiltins
import Foundation
import Network
import UIKit

/// Kleine Seite im Heimnetz: Workouts vom Handy auf den Apple TV, Fahrten zurück. tvOS kennt weder Dateien noch Teilen.
/// Läuft nur, solange die Seite „Handy“ offen ist, und nur unter einer zufälligen Adresse.
@MainActor final class Uebertragung: ObservableObject {
    @Published private(set) var adresse: String?
    private var ohr: NWListener?, schluessel = ""
    private static let GRENZE = 4 << 20

    func starte() {
        guard ohr == nil, let l = try? NWListener(using: .tcp) else { return }
        ohr = l
        schluessel = String((0..<6).map { _ in "abcdefghjkmnpqrstuvwxyz23456789".randomElement()! })
        l.stateUpdateHandler = { [weak self] s in
            Task { @MainActor in
                guard let self, self.ohr === l else { return }
                if case .ready = s, let p = l.port, let ip = Self.ip() { self.adresse = "http://\(ip):\(p.rawValue)/\(self.schluessel)" } else if case .failed = s { self.halte() }
            }
        }
        l.newConnectionHandler = { [weak self] c in
            c.start(queue: .main)
            Task { @MainActor in self?.empfange(c, Data()) }
        }
        l.start(queue: .main)
    }
    func halte() { ohr?.cancel(); ohr = nil; adresse = nil }

    private func empfange(_ c: NWConnection, _ bisher: Data) {
        c.receive(minimumIncompleteLength: 1, maximumLength: 1 << 16) { [weak self] d, _, zu, f in
            Task { @MainActor in
                guard let self, self.ohr != nil, f == nil else { return c.cancel() }
                let alles = bisher + (d ?? Data())
                guard let ende = alles.range(of: Data("\r\n\r\n".utf8)) else {
                    return zu || alles.count > 1 << 16 ? c.cancel() : self.empfange(c, alles)
                }
                let kopf = String(decoding: alles[..<ende.lowerBound], as: UTF8.self), zeilen = kopf.components(separatedBy: "\r\n")
                let laenge = zeilen.first { $0.lowercased().hasPrefix("content-length:") }.flatMap { Int($0.dropFirst(15).trimmingCharacters(in: .whitespaces)) } ?? 0
                guard laenge >= 0, laenge <= Self.GRENZE else { return c.cancel() }
                let inhalt = alles[ende.upperBound...]
                if inhalt.count < laenge { return zu ? c.cancel() : self.empfange(c, alles) }
                let erste = zeilen[0].components(separatedBy: " ")
                let (art, antwort, name) = erste.count > 1 ? self.beantworte(erste[0], erste[1], Data(inhalt.prefix(laenge))) : ("404 Not Found", Data(), nil)
                self.sende(c, art, antwort, name)
            }
        }
    }
    private func sende(_ c: NWConnection, _ stand: String, _ d: Data, _ name: String?) {
        var kopf = "HTTP/1.1 \(stand)\r\nContent-Length: \(d.count)\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'\r\n"
        if let name {
            kopf += "Content-Type: application/octet-stream\r\nContent-Disposition: attachment; filename*=UTF-8''\(name.addingPercentEncoding(withAllowedCharacters: .alphanumerics.union(CharacterSet(charactersIn: "-_."))) ?? "fahrt.fit")\r\n"
        } else { kopf += "Content-Type: text/html; charset=utf-8\r\n" }
        c.send(content: Data((kopf + "\r\n").utf8) + d, completion: .contentProcessed { _ in c.cancel() })
    }
    private func beantworte(_ wie: String, _ pfad: String, _ inhalt: Data) -> (String, Data, String?) {
        let z = Zustand.eins, u = URLComponents(string: pfad), teile = (u?.path ?? "").split(separator: "/").map(String.init)
        guard teile.first == schluessel else { return ("404 Not Found", Data(), nil) }
        if wie == "GET", teile.count == 1 { return ("200 OK", Data(seite().utf8), nil) }
        if wie == "POST", teile.count == 2, teile[1] == "zwo" {
            let name = u?.queryItems?.first { $0.name == "name" }?.value ?? "workout.zwo"
            let r = z.rufe(["art": "importiere", "dateiname": name, "text": String(decoding: inhalt, as: UTF8.self)])
            if let f = r["fehler"] as? String { return ("400 Bad Request", Data(f.utf8), nil) }
            let w = (r["antwort"] as? [String: Any])?["name"] as? String ?? name
            z.melde(t("„{name}“ ist auf dem Apple TV.", ["name": w]))
            return ("200 OK", Data(w.utf8), nil)
        }
        if wie == "GET", teile.count == 3, teile[1] == "fit", let e = einheiten().first(where: { $0.id == teile[2] }),
           let b = (z.rufe(["art": "fit", "id": e.id, "stuecke": z.stuecke(e.id)])["antwort"] as? [String: Any])?["bytes"] as? [NSNumber] {
            return ("200 OK", Data(b.map(\.uint8Value)), dateiname(e))
        }
        return ("404 Not Found", Data(), nil)
    }
    private func einheiten() -> [Einheit] { lies([Einheit].self, Zustand.eins.rufe(["art": "verlauf"])["antwort"]) ?? [] }
    private func seite() -> String {
        func html(_ s: String) -> String { s.replacingOccurrences(of: "&", with: "&amp;").replacingOccurrences(of: "<", with: "&lt;").replacingOccurrences(of: "\"", with: "&quot;") }
        let fahrten = einheiten().map { "<li><a href=\"/\(schluessel)/fit/\(html($0.id))\">\(html($0.name))<small>\(html(datum($0))), \(uhr($0.werte.dauer_s))</small></a>" }.joined()
        return """
        <!doctype html><html lang="\(Texte.sprache)"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Tornante</title>
        <style>:root{color-scheme:light dark}body{font:18px system-ui;max-width:560px;margin:0 auto;padding:24px;background:Canvas;color:CanvasText}h2{margin-top:36px;font-size:22px}label{display:block;padding:20px;border:2px dashed;border-radius:12px;text-align:center;font-weight:600}input{display:none}ul{padding:0;list-style:none}li a{display:block;padding:14px 0;color:inherit;text-decoration:none;border-bottom:1px solid #8886}small{display:block;opacity:.7}p{white-space:pre-line}</style>
        <h1>Tornante</h1><h2>\(html(t("Workouts auf den Apple TV")))</h2><label>\(html(t("ZWO-Dateien auswählen")))<input type="file" multiple></label><p role="status"></p>
        <h2>\(html(t("Fahrten als FIT laden")))</h2><ul>\(fahrten.isEmpty ? "<li>\(html(t("Noch keine Fahrten.")))" : fahrten)</ul>
        <script>document.querySelector('input').onchange=async e=>{const p=document.querySelector('p');p.textContent='';for(const d of e.target.files){const r=await fetch('/\(schluessel)/zwo?name='+encodeURIComponent(d.name),{method:'POST',body:await d.text()}).catch(()=>null);p.textContent+=(r?.ok?'✓ ':'✗ ')+(r?await r.text():d.name)+'\\n'}e.target.value=''}</script></html>
        """
    }

    static func bild(_ s: String) -> UIImage? {
        let f = CIFilter.qrCodeGenerator()
        f.message = Data(s.utf8)
        guard let b = f.outputImage?.transformed(by: .init(scaleX: 12, y: 12)), let c = CIContext().createCGImage(b, from: b.extent) else { return nil }
        return UIImage(cgImage: c)
    }
    /// Die Adresse im Heimnetz, Kabel oder WLAN
    private static func ip() -> String? {
        var liste: UnsafeMutablePointer<ifaddrs>?
        guard getifaddrs(&liste) == 0 else { return nil }
        defer { freeifaddrs(liste) }
        for p in sequence(first: liste, next: { $0?.pointee.ifa_next }) {
            guard let i = p?.pointee, let a = i.ifa_addr, a.pointee.sa_family == UInt8(AF_INET), String(cString: i.ifa_name).hasPrefix("en") else { continue }
            var name = [CChar](repeating: 0, count: Int(NI_MAXHOST))
            if getnameinfo(a, socklen_t(a.pointee.sa_len), &name, socklen_t(name.count), nil, 0, NI_NUMERICHOST) == 0 { return String(cString: name) }
        }
        return nil
    }
}
