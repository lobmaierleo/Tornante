#!/bin/bash
# Tauscht die ausgelieferte Mac-App gegen den letzten Bau in target/neu und öffnet sie. Die alte bleibt in target/alt.
set -euo pipefail
ziel="${1:-$(cd "$(dirname "$0")" && pwd)/target}"
neu="$ziel/neu/release/bundle/macos/Tornante.app"; ordner="$ziel/release/bundle/macos"; app="$ordner/Tornante.app"
# Bis Version 1.1 hieß die App „Indoor Cycling“.
if pgrep -qf "bundle/macos/(Tornante|Indoor Cycling).app/Contents/MacOS"; then echo "Bitte zuerst die App beenden (Cmd+Q), dann noch einmal starten."; exit 1; fi
codesign --verify --deep "$neu"
for name in Tornante "Indoor Cycling"; do
  if [ -d "$ordner/$name.app" ]; then mkdir -p "$ziel/alt"; mv "$ordner/$name.app" "$ziel/alt/$name $(date +%Y%m%d-%H%M%S).app"; fi
done
ditto "$neu" "$app"
codesign --verify --deep "$app"
if [ $# = 0 ]; then open "$app"; fi
echo "Neue Version ist da."
