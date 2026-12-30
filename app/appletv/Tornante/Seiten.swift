import SwiftUI

struct StartSeite: View {
    let a: Ansicht
    @Binding var seite: String
    var body: some View {
        VStack(alignment: .leading, spacing: 30) {
            if let w = a.vorschlag {
                Text(w.name).font(.breit(96, .bold)).lineLimit(2).minimumScaleFactor(0.5)
                Text(untertitel(w)).font(.system(size: 36)).foregroundStyle(Farbe.tinte2)
            } else {
                Text(t("Noch kein Workout")).font(.breit(84, .bold))
                Text(t("Hol dir Workouts vom Handy. Frei fahren geht immer.")).font(.system(size: 36)).foregroundStyle(Farbe.tinte2)
            }
            HStack(spacing: 30) {
                if let w = a.vorschlag { Button { Zustand.eins.tu("losfahren", ["workout": w.id]) } label: { Label(t("Losfahren"), systemImage: "play.fill") } }
                Button(t("Frei fahren")) { Zustand.eins.tu("frei_fahren") }
                if a.vorschlag == nil { Button(t("Workouts vom Handy")) { seite = "handy" } }
            }
            Spacer()
            if let w = a.vorschlag { Balken(bloecke: w.bloecke, zonen: a.profil.zonen).frame(height: 260) }
            HStack(spacing: 40) {
                if a.demo { Text("Demo").foregroundStyle(Farbe.tinte2) }
                if !a.bluetooth && !a.demo { Label(t("Bluetooth ist aus oder nicht erlaubt."), systemImage: "exclamationmark.triangle").foregroundStyle(Farbe.warnung) }
                ForEach(a.geraete.filter { $0.gewollt }) { g in
                    Label(g.name, systemImage: g.zustand == "verbunden" ? "checkmark" : "circle").foregroundStyle(g.zustand == "verbunden" ? Farbe.tinte : Farbe.tinte2)
                }
                if a.geraete.allSatisfy({ !$0.gewollt }) { Text(t("Noch kein Gerät verbunden.")).foregroundStyle(Farbe.tinte2) }
            }.font(.system(size: 28, weight: .medium)).lineLimit(1)
        }.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading).padding(.top, 40)
    }
}
func untertitel(_ w: Workout) -> String { "\(minuten(w.dauer_s)) min, " + (w.intervall_w.map { t("{watt} W in den Intervallen", ["watt": Int($0.rounded())]) } ?? t("Ø {watt} W", ["watt": Int(w.mittel_w.rounded())])) }

struct WorkoutSeite: View {
    let a: Ansicht
    @State private var liste: [Workout] = []
    @FocusState private var gewaehlt: String?
    var body: some View {
        Group {
            if liste.isEmpty {
                VStack(spacing: 24) { Text(t("Noch keine Workouts")).font(.breit(56)); Text(t("Öffne „Handy“ und schick ZWO-Dateien vom Handy oder Rechner hierher.")).foregroundStyle(Farbe.tinte2) }.frame(maxWidth: .infinity, maxHeight: .infinity).focusable()
            } else {
                HStack(alignment: .top, spacing: 60) {
                    ScrollView {
                        LazyVStack(spacing: 18) {
                            ForEach(liste) { w in
                                Button { Zustand.eins.tu("losfahren", ["workout": w.id]) } label: {
                                    HStack { Text(w.name).lineLimit(1); Spacer(); Text("\(minuten(w.dauer_s)) min").foregroundStyle(.secondary) }.frame(maxWidth: .infinity)
                                }.focused($gewaehlt, equals: w.id)
                            }
                        }.padding(40)
                    }.frame(width: 860)
                    if let w = liste.first(where: { $0.id == gewaehlt }) ?? liste.first {
                        VStack(alignment: .leading, spacing: 24) {
                            Text(w.name).font(.breit(52)).lineLimit(2).minimumScaleFactor(0.6)
                            Text(untertitel(w)).foregroundStyle(Farbe.tinte2)
                            Balken(bloecke: w.bloecke, zonen: a.profil.zonen).frame(height: 260)
                            Text(w.beschreibung).font(.system(size: 28)).foregroundStyle(Farbe.tinte2).lineLimit(8)
                        }.padding(.top, 40)
                    }
                }
            }
        }.onAppear { liste = lies([Workout].self, Zustand.eins.rufe(["art": "bibliothek"])["antwort"]) ?? [] }
    }
}

struct VerlaufSeite: View {
    @State private var alle: [Einheit] = []
    var body: some View {
        ScrollView {
            LazyVStack(spacing: 18) {
                if alle.isEmpty { Text(t("Noch keine Fahrten.")).font(.breit(48)).padding(.top, 200).focusable() }
                ForEach(alle) { e in
                    Button { Zustand.eins.einheit = e.id } label: {
                        HStack(spacing: 40) {
                            VStack(alignment: .leading) { Text(e.name).lineLimit(1); Text(datum(e) + (e.demo ? ", Demo" : "")).font(.system(size: 24)).foregroundStyle(.secondary) }
                            Spacer()
                            Text(uhr(e.werte.dauer_s)); Text("\(ganz(e.werte.leistung)) W").frame(width: 160, alignment: .trailing); Text("\(ganz(e.werte.puls)) bpm").frame(width: 200, alignment: .trailing)
                        }.monospacedDigit().frame(maxWidth: .infinity)
                    }
                }
                if !alle.isEmpty { Text(t("Der Apple TV kann Fahrten bei Platzmangel löschen. Lade sie unter „Handy“ als FIT-Datei.")).font(.system(size: 26)).foregroundStyle(Farbe.tinte2).padding(.top, 20) }
            }.padding(40)
        }.onAppear { alle = lies([Einheit].self, Zustand.eins.rufe(["art": "verlauf"])["antwort"]) ?? [] }
    }
}

struct GeraeteSeite: View {
    let a: Ansicht
    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 18) {
                ForEach(a.geraete) { g in
                    Button { Zustand.eins.tu(g.gewollt ? "geraet_trennen" : "geraet_verbinden", ["id": g.id]) } label: {
                        zeile(g.name, g.zustand == "verbunden" ? t("verbunden") : g.gewollt ? t("wird gesucht …") : t("getrennt"), g.gewollt ? t("Trennen") : t("Verbinden"), g.zustand == "verbunden")
                    }.contextMenu { if !a.demo { Button(t("Vergessen"), role: .destructive) { Zustand.eins.tu("geraet_vergessen", ["id": g.id]) } } }
                }
                if !a.demo {
                    Text(t("In der Nähe")).font(.breit(38)).padding(.top, 30)
                    if !a.bluetooth { Text(t("Bluetooth ist aus oder nicht erlaubt.")).foregroundStyle(Farbe.warnung) }
                    ForEach(a.gefunden) { g in
                        Button { Zustand.eins.tu("geraet_verbinden", ["id": g.id]) } label: { zeile(g.name.isEmpty ? t("Unbenanntes Gerät") : g.name, "", t("Verbinden"), false) }
                    }
                    if a.gefunden.isEmpty, a.bluetooth { Text(t("Suche läuft. Tritt kurz an, damit Trainer und Pedale aufwachen. Beim Zwift Click eine Taste drücken.")).foregroundStyle(Farbe.tinte2) }
                }
                Button(a.demo ? t("Demo beenden") : t("Demo-Geräte verwenden")) {
                    Zustand.eins.tu("demo", ["an": !a.demo])
                    if Zustand.eins.a?.demo == false { Zustand.eins.tu("suche", ["an": true]) }
                }.padding(.top, 30)
            }.padding(40)
        }
        .onAppear { if !a.demo { Zustand.eins.tu("suche", ["an": true]) } }
        .onDisappear { Zustand.eins.tu("suche", ["an": false]) }
    }
    private func zeile(_ name: String, _ lage: String, _ tun: String, _ da: Bool) -> some View {
        HStack { Image(systemName: da ? "checkmark" : "circle"); VStack(alignment: .leading) { Text(name); if !lage.isEmpty { Text(lage).font(.system(size: 24)).foregroundStyle(.secondary) } }; Spacer(); Text(tun).foregroundStyle(.secondary) }.frame(maxWidth: .infinity)
    }
}

struct HandySeite: View {
    @StateObject private var netz = Uebertragung()
    var body: some View {
        HStack(spacing: 90) {
            if let adresse = netz.adresse, let b = Uebertragung.bild(adresse) {
                Image(uiImage: b).interpolation(.none).resizable().frame(width: 440, height: 440).padding(30).background(.white, in: .rect(cornerRadius: 24))
                VStack(alignment: .leading, spacing: 28) {
                    Text(t("Mit dem Handy öffnen")).font(.breit(56))
                    Text(t("Schick Workouts als ZWO-Datei auf den Apple TV und lade deine Fahrten als FIT-Datei. Handy und Apple TV müssen im selben WLAN sein.")).foregroundStyle(Farbe.tinte2)
                    Text(adresse).font(.system(size: 34, design: .monospaced))
                    Text(t("Die Adresse gilt nur, solange diese Seite offen ist.")).font(.system(size: 26)).foregroundStyle(Farbe.tinte2)
                }.frame(maxWidth: 900, alignment: .leading)
            } else { Text(t("Der Apple TV hat gerade kein Netz.")).font(.breit(44)) }
        }.frame(maxWidth: .infinity, maxHeight: .infinity).focusable().onAppear { netz.starte() }.onDisappear { netz.halte() }
    }
}

struct ProfilSeite: View {
    let a: Ansicht
    private let SPRACHEN = [("system", ""), ("de", "Deutsch"), ("en", "English"), ("fr", "Français"), ("it", "Italiano"), ("es", "Español")]
    var body: some View {
        VStack(alignment: .leading, spacing: 40) {
            Text(t("FTP in Watt")).font(.breit(38))
            HStack(spacing: 30) {
                Button("−5") { stelle(-5) }; Button("−1") { stelle(-1) }
                Text(ganz(a.profil.ftp)).font(.breit(76)).frame(width: 240)
                Button("+1") { stelle(1) }; Button("+5") { stelle(5) }
            }
            Text(t("Die Leistung, die du etwa eine Stunde halten kannst. Alle Ziele rechnen damit.")).foregroundStyle(Farbe.tinte2)
            HStack(spacing: 30) {
                Button { Zustand.eins.aendere("toene", !a.profil.toene) } label: { Label(t("Signalton vor dem Intervallwechsel"), systemImage: a.profil.toene ? "speaker.wave.2" : "speaker.slash") }
                Menu { ForEach(SPRACHEN, id: \.0) { s in Button(s.1.isEmpty ? t("Wie das System") : s.1) { Zustand.eins.aendere("sprache", s.0) } } } label: { Label(SPRACHEN.first { $0.0 == a.profil.sprache && !$0.1.isEmpty }?.1 ?? t("Wie das System"), systemImage: "globe") }
            }
            Spacer()
            Text("Tornante \(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""), AGPL-3.0, github.com/lobmaierleo/Tornante").font(.system(size: 24)).foregroundStyle(Farbe.tinte2)
        }.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading).padding(.top, 60)
    }
    private func stelle(_ d: Double) { Zustand.eins.aendere("ftp", Int(min(600, max(50, a.profil.ftp + d)))) }
}

struct Zusammenfassung: View {
    let id: String
    @State private var e: Einheit?
    var body: some View {
        VStack(alignment: .leading, spacing: 50) {
            if let e {
                Text(e.name).font(.breit(84, .bold)).lineLimit(2).minimumScaleFactor(0.5)
                Text(datum(e) + (e.demo ? ", Demo" : "")).font(.system(size: 34)).foregroundStyle(Farbe.tinte2)
                HStack(spacing: 80) {
                    wert(uhr(e.werte.dauer_s), t("Dauer")); wert("\(ganz(e.werte.leistung)) W", t("Ø Leistung")); wert("\(ganz(e.werte.puls)) bpm", t("Ø Puls"))
                    wert("\(ganz(e.werte.trittfrequenz)) rpm", t("Ø Trittfrequenz")); wert("\(ganz(e.werte.arbeit_kj)) kJ", t("Arbeit"))
                }
            }
            Spacer()
            HStack(spacing: 40) {
                Button(t("Fertig")) { Zustand.eins.einheit = nil }
                Text(t("FIT-Datei laden: unter „Handy“")).foregroundStyle(Farbe.tinte2)
            }
        }.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading).padding(.top, 60)
        .onExitCommand { Zustand.eins.einheit = nil }
        .onAppear { e = (lies([Einheit].self, Zustand.eins.rufe(["art": "verlauf"])["antwort"]) ?? []).first { $0.id == id } }
    }
    private func wert(_ w: String, _ n: String) -> some View { VStack(alignment: .leading, spacing: 8) { Text(w).font(.breit(56)); Text(n).foregroundStyle(Farbe.tinte2) } }
}
