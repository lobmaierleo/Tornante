#!/bin/bash
# Dieselbe simulierte Einheit wie mac.sh, in der App auf einem iPhone- oder iPad-Simulator: pruefung/ios.sh <Ordner> <App> <Kennung des Simulators>
# Die App ist eine Prüffassung: tauri ios build --debug --target aarch64-sim --features selbsttest
set -euo pipefail
aus="$1"; app="$2"; geraet="$3"; hier="$(cd "$(dirname "$0")/.." && pwd)"; kennung=io.github.lobmaierleo.tornante
rm -rf "$aus/daten" "$aus/fit"; mkdir -p "$aus/daten" "$aus/fit"
python3 - "$hier/kern/tests/daten/workouts.json" "$aus/daten/indoor-cycling.sqlite" <<'PY'
import json, sqlite3, sys
e = [["workouts", w["id"], json.dumps(w)] for w in json.load(open(sys.argv[1]))] + [["einstellungen", "vorschlag", "schwelle-3x10"]]
d = sqlite3.connect(sys.argv[2])
d.execute("CREATE TABLE eintraege (tabelle TEXT NOT NULL, schluessel TEXT NOT NULL, wert TEXT NOT NULL, PRIMARY KEY (tabelle, schluessel)) WITHOUT ROWID")
d.executemany("INSERT INTO eintraege VALUES (?, ?, ?)", e)
d.commit()
PY
xcrun simctl bootstatus "$geraet" -b >/dev/null
xcrun simctl install "$geraet" "$app"
# Der Simulator sieht die Dateien des Rechners. Er stockt auf den Rechnern von GitHub oft über eine halbe Sekunde, bei Tempo 20 wäre
# das schon eine Unterbrechung der Fahrt (ab 10 s). Darum hier nur Tempo 5.
export SIMCTL_CHILD_INDOOR_DATEN="$aus/daten" SIMCTL_CHILD_INDOOR_FIT="$aus/fit" SIMCTL_CHILD_INDOOR_TEMPO=5 SIMCTL_CHILD_INDOOR_SPRACHE=de SIMCTL_CHILD_INDOOR_SELBSTTEST="$hier/pruefung/mac.js"
laufe() { # <Protokoll> <Muster, das das Ende zeigt> <Sekunden>
  : >"$1"
  SIMCTL_CHILD_INDOOR_PROTOKOLL="$1" xcrun simctl launch --console-pty --terminate-running-process "$geraet" $kennung >"$1.log" 2>&1 & local pid=$!
  for i in $(seq "$3"); do
    grep -qE "$2" "$1" && break
    if [ $((i % 6)) = 0 ]; then xcrun simctl io "$geraet" screenshot "$1-$i.png" >/dev/null 2>&1 || true; fi
    sleep 1
  done
  xcrun simctl terminate "$geraet" $kennung 2>/dev/null || true
  wait $pid 2>/dev/null || true
  tr -d '\r' <"$1" | grep -E '^(✓|✗|TEIL1|BESTANDEN|offen|BEENDET)' || { echo "Kein Ergebnis:"; tail -40 "$1" "$1.log"; xcrun simctl spawn "$geraet" log show --last 3m --style compact --predicate 'process == "Tornante"' 2>/dev/null | grep -iE "tornante|panick|error" | tail -40; }
}
laufe "$aus/teil1.log" '^(TEIL1|ENDE)' 150; grep -q '^TEIL1' "$aus/teil1.log"
laufe "$aus/teil2.log" '^ENDE' 240; grep -q '^BESTANDEN' "$aus/teil2.log"
xcrun simctl shutdown "$geraet" || true # der nächste Simulator braucht den Rechner für sich
