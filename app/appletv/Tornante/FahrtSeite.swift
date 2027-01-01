import SwiftUI

/// Workout als Balken wie `ui/src/teile/Profil.svelte`: Breite = Dauer, Höhe = Leistung, Farbe = Zone.
struct Balken: View {
    let bloecke: [Block], zonen: [Double]
    var position: Double?
    private func hoehen(_ b: Block) -> (Double, Double) {
        if let l = b.leistung, l.count == 2 { return (l[0], l[1]) }
        if let s = b.steigung, s.count == 2 { return (max(0.12, 0.45 + s[0] * 0.06), max(0.12, 0.45 + s[1] * 0.06)) }
        return (0.45, 0.45)
    }
    private func farbe(_ anteil: Double) -> Color { Farbe.zonen[min(6, zonen.firstIndex { (anteil * 100).rounded() <= $0 } ?? 6)] }
    var body: some View {
        Canvas { g, platz in
            let gesamt = max(1, bloecke.reduce(0) { $0 + $1.dauer }), spitze = max(1.25, bloecke.map { max(hoehen($0).0, hoehen($0).1) }.max() ?? 0)
            var ab = 0.0
            for b in bloecke {
                let (v, n) = hoehen(b), x0 = ab / gesamt * platz.width, x1 = (ab + b.dauer) / gesamt * platz.width - (bloecke.count > 30 ? 1 : 3)
                // Rampen in schmalen Streifen, jeder in seiner Zone
                let teile = v == n ? 1 : 24
                for i in 0..<teile {
                    let p = Double(i) / Double(teile), q = Double(i + 1) / Double(teile), w = { (r: Double) in platz.height * (1 - (v + (n - v) * r) / spitze) }
                    let l = x0 + (x1 - x0) * p, r = x0 + (x1 - x0) * q
                    let form = Path { f in f.move(to: .init(x: l, y: platz.height)); f.addLine(to: .init(x: l, y: w(p))); f.addLine(to: .init(x: r, y: w(q))); f.addLine(to: .init(x: r, y: platz.height)) }
                    let gefahren = position.map { ab + b.dauer * q <= $0 } ?? true
                    let grund = b.steigung != nil ? Farbe.berg : b.leistung == nil ? Farbe.zonen[0].opacity(0.6) : farbe(v + (n - v) * (p + q) / 2)
                    g.fill(form, with: .color(grund.opacity(gefahren ? 1 : 0.4)))
                }
                ab += b.dauer
            }
            if let position {
                let x = min(1, position / gesamt) * platz.width
                g.fill(Path(CGRect(x: x - 2, y: 0, width: 4, height: platz.height)), with: .color(Farbe.tinte))
            }
        }.accessibilityHidden(true)
    }
}

struct FahrtSeite: View {
    let a: Ansicht, f: Fahrt
    @State private var fragt = false
    @FocusState private var pause: Bool
    private var z: Zustand { .eins }

    var body: some View {
        VStack(spacing: 24) {
            HStack(alignment: .firstTextBaseline) {
                Text(f.pausiert.map { t(GRUENDE[$0] ?? "Pausiert") } ?? f.titel)
                Spacer()
                if let d = f.danach {
                    Text(t("danach")).font(.system(size: 30)).foregroundStyle(Farbe.tinte2)
                    Text("\(t(ARTEN[d.art] ?? d.art)) \(uhr(d.dauer_s))")
                    if let w = d.watt { Text("\(ganz(w)) W").font(.system(size: 34)).foregroundStyle(Farbe.tinte2) } else if let s = d.steigung { Text(prozent(s)).font(.system(size: 34)).foregroundStyle(Farbe.tinte2) }
                    if let tf = d.tf { Text("\(ganz(tf)) rpm").font(.system(size: 34)).foregroundStyle(Farbe.tinte2) }
                }
            }.font(.breit(48))
            HStack(alignment: .firstTextBaseline, spacing: 20) { Text(ganz(a.werte.leistung)).font(.breit(270, .bold)); Text("W").font(.system(size: 64)).foregroundStyle(Farbe.tinte2) }
                .frame(height: 230).opacity(f.pausiert == nil ? 1 : 0.5)
            ziel.font(.system(size: 40, weight: .semibold))
            ForEach(f.hinweise + [a.meldung, f.text].compactMap { $0 }, id: \.self) { Text($0).font(.system(size: 30, weight: .medium)) }
            HStack(alignment: .bottom) {
                wert(ganz(a.werte.trittfrequenz), "rpm", trittziel ?? t("Trittfrequenz")); wert(ganz(a.werte.puls), "bpm", t("Puls"))
                if let r = f.rest_s { wert(uhr(r), "", t("noch im Abschnitt"), 110) } else if let g = f.schaltung { wert("\(g.gang)", "", t("Gang"), 110) }
                wert(uhr(f.zeit_s), "", t("Fahrzeit"))
                if f.rest_s != nil, let g = f.schaltung { wert("\(g.gang)", "", t("Gang")) }
            }
            Spacer(minLength: 0)
            if let w = f.workout { Balken(bloecke: w.bloecke, zonen: a.profil.zonen, position: f.position_s).frame(height: 190) }
            HStack(spacing: 26) {
                if f.schaltung != nil {
                    Button { z.tu("schalte", ["stufen": -1]) } label: { Image(systemName: "minus") }.accessibilityLabel(t("Leichterer Gang"))
                    Button { z.tu("schalte", ["stufen": 1]) } label: { Image(systemName: "plus") }.accessibilityLabel(t("Schwererer Gang"))
                } else if let s = f.stellwert {
                    Button { z.tu("stelle", ["stufen": -1]) } label: { Image(systemName: "minus") }
                    Text(stellwert(s)).monospacedDigit().frame(minWidth: 120)
                    Button { z.tu("stelle", ["stufen": 1]) } label: { Image(systemName: "plus") }
                }
                Menu { ForEach(f.modi, id: \.self) { m in Button(t(MODI[m] ?? m)) { z.tu("modus", ["modus": m]) } } } label: { Text(t(MODI[f.modus] ?? f.modus)) }
                Spacer()
                Button(action: schaltePause) { Label(f.pausiert == nil ? t("Pause") : t("Weiter#Fahrt"), systemImage: f.pausiert == nil ? "pause.fill" : "play.fill") }.focused($pause)
                Spacer()
                Button(f.workout == nil ? t("Runde") : t("Überspringen")) { z.tu(f.workout == nil ? "runde" : "ueberspringen") }
                Button(t("Beenden")) { fragt = true }
            }
        }
        .onAppear { pause = true }
        .onPlayPauseCommand(perform: schaltePause)
        .onExitCommand { fragt = true }
        .alert(t("Fahrt beenden?"), isPresented: $fragt) {
            Button(t("Beenden"), role: .destructive) { z.tu("beenden") }
            Button(t("Weiterfahren"), role: .cancel) {}
        } message: { Text(t("Die Aufzeichnung wird gespeichert und der Widerstand zurückgenommen.")) }
    }
    private func schaltePause() { z.tu(f.pausiert == nil ? "pause" : "weiter") }

    @ViewBuilder private var ziel: some View {
        HStack(spacing: 18) {
            if let w = f.ziel_w { Text(t("Ziel {watt} W", ["watt": ganz(w)])) } else if let s = f.ziel_steigung { Text("\(t("Steigung")) \(prozent(s))") } else { Text(t("Ohne Zielleistung")) }
            let fehlt = Int(abs((f.ziel_w ?? 0) - (a.werte.leistung ?? 0)).rounded())
            switch f.abweichung {
            case "im_ziel": Label(t("im Ziel"), systemImage: "checkmark")
            case "zu_niedrig": Label(t("{watt} W mehr", ["watt": fehlt]), systemImage: "arrow.up")
            case "zu_hoch": Label(t("{watt} W weniger", ["watt": fehlt]), systemImage: "arrow.down")
            default: EmptyView()
            }
        }
    }
    /// Steht statt des Namens unter der Trittfrequenz.
    private var trittziel: String? {
        f.ziel_tf.map { t("Ziel {tf}", ["tf": ganz($0)]) + (["im_ziel": " ✓", "zu_niedrig": " ↑", "zu_hoch": " ↓"][f.abweichung_tf ?? ""] ?? "") }
    }
    private func wert(_ w: String, _ einheit: String, _ name: String, _ g: CGFloat = 68) -> some View {
        VStack(spacing: 6) {
            HStack(alignment: .firstTextBaseline, spacing: 8) { Text(w).font(.breit(g)); if !einheit.isEmpty { Text(einheit).font(.system(size: 28)).foregroundStyle(Farbe.tinte2) } }.lineLimit(1).fixedSize()
            Text(name).font(.system(size: 28, weight: .medium))
        }.frame(maxWidth: .infinity)
    }
}
