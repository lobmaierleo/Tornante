"""Listet alle ausgelieferten Abhängigkeiten mit Lizenz (Ziel macOS, Windows, Linux, Android, iOS und WebAssembly) nach docs/abhaengigkeiten.md
und sammelt ihre Lizenztexte in ui/public/lizenzen.txt.
Aufruf in app/: python3 pruefung/lizenzen.py. Endet mit Fehler, wenn eine Lizenz nicht freigegeben ist."""
import json, subprocess, re, collections, pathlib, sys

ERLAUBT = {"MIT", "MIT-0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "CC0-1.0", "0BSD", "Unlicense", "BSL-1.0", "OFL-1.1", "MPL-2.0", "blessing"}
def frei(a):
    a = a.replace("/", " OR ")
    def oder(x): return any(und(t) for t in re.split(r"\s+OR\s+", x))
    def und(x): return all(t.strip("() ") in ERLAUBT for t in re.split(r"\s+AND\s+", x.strip("() ")))
    # Klammern der Form (A OR B) AND C zuerst auflösen
    while (m := re.search(r"\(([^()]*)\)", a)): a = a[:m.start()] + ("MIT" if oder(m[1]) else "UNFREI") + a[m.end():]
    return oder(a)

md = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--filter-platform", "aarch64-apple-darwin", "--filter-platform", "x86_64-pc-windows-msvc", "--filter-platform", "x86_64-unknown-linux-gnu", "--filter-platform", "aarch64-linux-android", "--filter-platform", "aarch64-apple-ios"]))
pakete = {p["id"]: p for p in md["packages"]}
knoten = {n["id"]: n for n in md["resolve"]["nodes"]}
def huelle(name):
    start = next(i for i, p in pakete.items() if p["name"] == name)
    gesehen, offen = set(), [start]
    while offen:
        i = offen.pop()
        if i in gesehen: continue
        gesehen.add(i)
        offen += [d["pkg"] for d in knoten[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return {i for i in gesehen if pakete[i]["source"]}
mac, web = huelle("tornante"), huelle("kern-wasm")
direkt = {d["name"] for p in md["packages"] if not p["source"] for d in p["dependencies"] if d["kind"] is None}
schlecht = []
gruppen = collections.defaultdict(list)
for i in sorted(mac | web, key=lambda i: pakete[i]["name"]):
    p = pakete[i]; l = p["license"] or f"Datei {p['license_file']}"
    if not frei(l): schlecht.append((p["name"], l))
    gruppen[l].append(f"{p['name']} {p['version']}")
npm = []
for n in ("svelte", "@fontsource-variable/archivo"):
    j = json.load(open(f"ui/node_modules/{n}/package.json")); npm.append((n, j["version"], j["license"]))
aus = ["# Abhängigkeiten und Lizenzen", "", "Erzeugt mit `python3 pruefung/lizenzen.py` in `app/`. Aufgeführt ist, was ausgeliefert wird. Bau- und Prüfwerkzeuge stehen am Ende.", "",
"**Ergebnis:** Alle Lizenzen passen zur Veröffentlichung unter AGPL-3.0. Zu beachten:", "",
"- **MIT, Apache-2.0, BSD, ISC, Zlib, Unicode:** Urheberhinweise und Lizenztexte stehen in `app/ui/public/lizenzen.txt` und liegen App und Browser-Version bei.",
"- **MPL-2.0:** gilt nur für die Dateien dieser Pakete. Sie sind unverändert; bei Weitergabe muss stehen, wo ihr Quelltext liegt (crates.io).",
"- **OFL-1.1 (Schrift Archivo):** darf mitgeliefert, aber nicht allein verkauft werden; Lizenztext beilegen.", "- **SQLite** (in `libsqlite3-sys` enthalten) ist gemeinfrei.", "",
"Das ist eine technische Durchsicht der angegebenen Lizenzen, keine Rechtsberatung.", "",
"## Oberfläche (Browser und App)", "", "| Paket | Version | Lizenz |", "|---|---|---|", *[f"| {a} | {b} | {c} |" for a, b, c in npm], "",
"## Direkt verwendete Rust-Pakete", "", "| Paket | Version | Lizenz | Browser |", "|---|---|---|---|"]
aus += [f"| {pakete[i]['name']} | {pakete[i]['version']} | {pakete[i]['license']} | {'ja' if i in web else ''} |" for i in sorted(mac | web, key=lambda i: pakete[i]["name"]) if pakete[i]["name"] in direkt]
aus += ["", f"## Alle {len(mac | web)} Rust-Pakete nach Lizenz", ""]
for l, v in sorted(gruppen.items(), key=lambda x: -len(x[1])): aus += [f"**{l}** ({len(v)}): {', '.join(v)}", ""]
aus += ["## Nur zum Bauen und Prüfen, nicht ausgeliefert", "", "Vite, TypeScript, svelte-check, vite-plugin-svelte, Tauri-CLI (MIT bzw. Apache-2.0), fitdecode (MIT, unabhängiger FIT-Leser), Google Chrome für den Durchlauf.", ""]
pathlib.Path("../docs/abhaengigkeiten.md").write_text("\n".join(aus))

# Gleiche Texte nur einmal, davor alle Pakete, für die sie gelten
texte, ohne = collections.defaultdict(list), []
def sammle(name, ordner):
    funde = [f for f in sorted(pathlib.Path(ordner).iterdir()) if f.is_file() and re.match(r"(?i)(li[cs]en[cs]e|copying|unlicense|notice|copyright)", f.name)]
    for f in funde: texte[f.read_text(errors="replace").strip()].append(name)
    return bool(funde)
for i in sorted(mac | web, key=lambda i: pakete[i]["name"]):
    p = pakete[i]
    if not sammle(f"{p['name']} {p['version']}", pathlib.Path(p["manifest_path"]).parent):
        ohne.append(f"{p['name']} {p['version']}, {p['license']}, {', '.join(p['authors']) or 'ohne Angabe'}, {p['repository'] or 'https://crates.io/crates/' + p['name']}")
for n, v, _ in npm: sammle(f"{n} {v}", f"ui/node_modules/{n}")
linie = "\n\n" + "=" * 80 + "\n"
sammlung = ["Tornante steht unter der GNU AGPL 3.0: https://github.com/lobmaierleo/Tornante\n\nEs enthält die folgenden Pakete. Ihr unveränderter Quelltext liegt auf https://crates.io und https://www.npmjs.com.",
    "Pakete ohne eigene Lizenzdatei (Lizenz, Urheber, Quelle). Die Standardtexte stehen weiter unten bei anderen Paketen.\n\n" + "\n".join(ohne)]
sammlung += [", ".join(sorted(set(n))) + "\n" + "-" * 80 + "\n" + t for t, n in sorted(texte.items(), key=lambda x: x[1][0])]
pathlib.Path("ui/public/lizenzen.txt").write_text(linie.join(sammlung) + "\n")
print(len(texte), "Lizenztexte,", len(ohne), "Pakete ohne eigene Datei")
print(len(mac), "App,", len(web), "Browser;", {l: len(v) for l, v in gruppen.items()})
if schlecht: print("NICHT FREIGEGEBEN:", schlecht); sys.exit(1)
