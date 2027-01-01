#!/bin/bash
# Kurze simulierte Einheit auf dem Apple-TV-Simulator, mit echtem Prozessabbruch: pruefung/appletv.sh <Ausgabeordner>
set -euo pipefail
mkdir -p "$1"; aus="$(cd "$1" && pwd)"; cd "$(dirname "$0")/../appletv"; kennung=io.github.lobmaierleo.tornante.tv
xcodebuild -project Tornante.xcodeproj -target Tornante -configuration Debug -sdk appletvsimulator SYMROOT="$aus/bau" CODE_SIGNING_ALLOWED=NO >"$aus/bau.log" 2>&1 || { grep -E "error:|warning: unre" "$aus/bau.log" | sort -u | head -60; tail -15 "$aus/bau.log"; exit 1; }
geraet=$(xcrun simctl list devices available -j | python3 -c "import json,sys; print([d['udid'] for l in json.load(sys.stdin)['devices'].values() for d in l if d['name'].startswith('Apple TV')][-1])")
xcrun simctl bootstatus "$geraet" -b >/dev/null
xcrun simctl uninstall "$geraet" $kennung 2>/dev/null || true
xcrun simctl install "$geraet" "$aus/bau/Debug-appletvsimulator/Tornante.app"
laufe() { # <Protokoll> <Muster, das das Ende zeigt>
  SIMCTL_CHILD_TORNANTE_PRUEFUNG=1 xcrun simctl launch --console-pty --terminate-running-process "$geraet" $kennung >"$1" 2>&1 & local pid=$! fertig=""
  for _ in $(seq 240); do
    # Wo die App anhält, wird fotografiert.
    for b in $(tr -d '\r' <"$1" | sed -n 's/^BILD //p'); do case " $fertig " in *" $b "*) ;; *) xcrun simctl io "$geraet" screenshot "$aus/tv-$b.png" >/dev/null 2>&1 || true; fertig="$fertig $b";; esac; done
    grep -qE "$2" "$1" && break
    kill -0 $pid 2>/dev/null || break
    sleep 0.5
  done
  xcrun simctl terminate "$geraet" $kennung 2>/dev/null || true
  wait $pid 2>/dev/null || true
  tr -d '\r' <"$1" | grep -vE '^BILD' | tail -40
}
laufe "$aus/teil1.log" '^(TEIL1|FEHLGESCHLAGEN)'; grep -q '^TEIL1' "$aus/teil1.log"
laufe "$aus/teil2.log" '^(BESTANDEN|FEHLGESCHLAGEN)'; grep -q '^BESTANDEN' "$aus/teil2.log"
