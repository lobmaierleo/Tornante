import SwiftUI

@main struct TornanteApp: App {
    @Environment(\.scenePhase) private var lage
    @StateObject private var z = Zustand.eins

    var body: some Scene {
        WindowGroup {
            Wurzel().environmentObject(z).preferredColorScheme(.dark).foregroundStyle(Farbe.tinte)
                .task {
                    z.starte()
                    #if DEBUG
                    if ProcessInfo.processInfo.environment["TORNANTE_PRUEFUNG"] != nil { await Pruefung.laufe() }
                    #endif
                }
        }
        .onChange(of: lage) { _, neu in if neu == .background { z.verlassen() } }
    }
}

/// Dunkles Schema aus `ui/src/stil.css`. Kräftige Farbe heißt immer Leistungszone.
enum Farbe {
    static let tinte = Color(hex: 0xF2F2F0), tinte2 = Color(hex: 0xC6D0CD), platte = Color(hex: 0x33413F), voll = Color(hex: 0x1B2624), himmel = Color(hex: 0x0F171B), warnung = Color(hex: 0xFF9C9F), berg = Color(hex: 0xB79F78)
    static let zonen = [0x8D99A5, 0x3F8CF0, 0x26B27F, 0xF0B71F, 0xF28030, 0xE23F4E, 0xA566E6].map { Color(hex: $0) }
}
extension Color { init(hex: Int) { self.init(red: Double(hex >> 16 & 255) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255) } }
extension Font { static func breit(_ g: CGFloat, _ w: Font.Weight = .semibold) -> Font { .system(size: g, weight: w).width(.expanded).monospacedDigit() } }

struct Wurzel: View {
    @EnvironmentObject var z: Zustand
    var body: some View {
        ZStack {
            if let f = z.startfehler {
                VStack(spacing: 24) { Text(t("Start nicht möglich")).font(.breit(60)); Text(f).foregroundStyle(Farbe.tinte2) }
            } else if let a = z.a {
                if let f = a.fahrt { FahrtSeite(a: a, f: f) } else if let id = z.einheit { Zusammenfassung(id: id) } else { Reiter(a: a) }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background { Image("Pass").resizable().scaledToFill().overlay(Farbe.himmel.opacity(z.a?.fahrt == nil ? 0.35 : 0.6)).ignoresSafeArea() }
        .overlay(alignment: .top) {
            if let h = z.hinweis { Text(h).font(.system(size: 30, weight: .semibold)).padding(.horizontal, 36).padding(.vertical, 20).background(Farbe.voll, in: .rect(cornerRadius: 16)).transition(.opacity) }
        }
        .animation(.easeOut(duration: 0.2), value: z.hinweis)
        .alert(t("Trainer prüfen"), isPresented: .constant(z.a?.meldung != nil && z.a?.fahrt == nil)) {
            Button(t("Verstanden")) { z.tu("meldung_gelesen") }
        } message: { Text("\(z.a?.meldung ?? "") \(t("Tritt vorsichtig an. Bleibt er schwer, zieh kurz seinen Netzstecker."))") }
        .alert(t("Eine Fahrt ist noch offen"), isPresented: .constant(z.a?.offen != nil && z.a?.meldung == nil)) {
            Button(t("Fortsetzen")) { z.tu("fortsetzen") }
            Button(t("Speichern")) { z.tu("sichern"); z.einheit = z.a?.zuletzt }
            Button(t("Verwerfen"), role: .destructive) { if let o = z.a?.offen { z.tu("verwerfen", ["id": o.id]) } }
        } message: { if let o = z.a?.offen { Text(t("„{name}“ wurde nach {zeit} unterbrochen. Alles bis dahin ist gesichert.", ["name": o.name, "zeit": uhr(o.dauer_s)])) } }
    }
}

struct Reiter: View {
    let a: Ansicht
    @State private var seite = "start"
    var body: some View {
        TabView(selection: $seite) {
            StartSeite(a: a, seite: $seite).tabItem { Text(t("Start")) }.tag("start")
            WorkoutSeite(a: a).tabItem { Text(t("Workouts")) }.tag("workouts")
            VerlaufSeite().tabItem { Text(t("Verlauf")) }.tag("verlauf")
            GeraeteSeite(a: a).tabItem { Text(t("Geräte")) }.tag("geraete")
            HandySeite().tabItem { Text(t("Handy")) }.tag("handy")
            ProfilSeite(a: a).tabItem { Text(t("Profil")) }.tag("profil")
        }
        #if DEBUG
        .onReceive(NotificationCenter.default.publisher(for: Pruefung.seite)) { seite = $0.object as? String ?? "start" }
        #endif
    }
}
