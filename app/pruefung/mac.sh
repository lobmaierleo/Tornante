#!/bin/bash
# Komplette simulierte Einheit in der App, mit echtem Prozessabbruch: pruefung/mac.sh <Ausgabeordner>
# Läuft auf dem Mac, unter Windows in der Git-Bash und unter Linux (dort unsichtbar in xvfb).
# Baut eine Prüffassung (Merkmal „selbsttest“) in ein eigenes Zielverzeichnis; die fertige App bleibt unberührt.
set -euo pipefail
aus="$1"; hier="$(cd "$(dirname "$0")/.." && pwd)"
if [ -f ~/.cargo/env ]; then . ~/.cargo/env; fi
art=(); programm=bundle/macos/Tornante.app/Contents/MacOS/tornante; python=python3
case "$(uname -s)" in MINGW*|MSYS*) art=(--no-bundle); programm=tornante.exe; python=python; aus="$(cygpath -m "$aus")"; hier="$(cygpath -m "$hier")"; export PYTHONUTF8=1;;
  Linux) art=(--no-bundle); programm=tornante
    # Ein Bildschirm für alle drei Teile, damit „kill“ die App selbst trifft.
    if [ -z "${DISPLAY:-}" ]; then exec xvfb-run -a -s "-screen 0 1400x900x24" "$0" "$@"; fi;; esac
rm -rf "$aus/daten" "$aus/fit"; mkdir -p "$aus/daten" "$aus/fit"
cd "$hier/mac"
CARGO_TARGET_DIR="$hier/target/selbsttest" ../ui/node_modules/.bin/tauri build --debug ${art[@]+"${art[@]}"} --features selbsttest >"$aus/bau.log" 2>&1 || { tail -30 "$aus/bau.log"; exit 1; }
app="$hier/target/selbsttest/debug/$programm"
export INDOOR_DATEN="$aus/daten" INDOOR_FIT="$aus/fit" INDOOR_TEMPO=20 INDOOR_SPRACHE=de INDOOR_SELBSTTEST="$hier/pruefung/mac.js"
# Speicher füllen, mit dem Tabellenaufbau von Version 1: lege_an <Ordner> <JSON mit Einträgen oder Workouts>
lege_an() { "$python" - "$2" "$1/indoor-cycling.sqlite" <<'PY'
import json, sqlite3, sys
e = json.load(open(sys.argv[1]))
if isinstance(e[0], dict):
    e = [["workouts", w["id"], json.dumps(w)] for w in e] + [["einstellungen", "vorschlag", "schwelle-3x10"]]
d = sqlite3.connect(sys.argv[2])
d.execute("CREATE TABLE eintraege (tabelle TEXT NOT NULL, schluessel TEXT NOT NULL, wert TEXT NOT NULL, PRIMARY KEY (tabelle, schluessel)) WITHOUT ROWID")
d.executemany("INSERT INTO eintraege VALUES (?, ?, ?)", e)
d.commit()
PY
}
lege_an "$aus/daten" "$hier/kern/tests/daten/workouts.json"
"$app" >"$aus/teil1.log" 2>&1 & pid=$!
for _ in $(seq 120); do grep -qE '^(TEIL1|ENDE)' "$aus/teil1.log" && break; kill -0 $pid 2>/dev/null || break; sleep 0.5; done
kill -9 $pid 2>/dev/null || true; wait $pid 2>/dev/null || true
cat "$aus/teil1.log"; grep -q '^TEIL1' "$aus/teil1.log"
"$app" >"$aus/teil2.log" 2>&1 & pid=$!
for _ in $(seq 300); do grep -q '^ENDE' "$aus/teil2.log" && break; kill -0 $pid 2>/dev/null || break; sleep 0.5; done
sleep 5; kill $pid 2>/dev/null || true
cat "$aus/teil2.log"; grep -q '^BESTANDEN' "$aus/teil2.log"
grep -q '^offen: true' "$aus/teil2.log"; grep -q '^BEENDET Steuerung offen: false' "$aus/teil2.log"

# Speicher aus Version 1 öffnen
rm -rf "$aus/alt"; mkdir -p "$aus/alt"
lege_an "$aus/alt" "$hier/kern/tests/daten/v1.json"
INDOOR_DATEN="$aus/alt" "$app" >"$aus/teil3.log" 2>&1 & pid=$!
for _ in $(seq 120); do grep -q '^ENDE' "$aus/teil3.log" && break; kill -0 $pid 2>/dev/null || break; sleep 0.5; done
sleep 5; kill $pid 2>/dev/null || true
cat "$aus/teil3.log"; grep -q '^ALT BESTANDEN' "$aus/teil3.log"
