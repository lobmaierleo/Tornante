#!/bin/bash
# Legt den letzten Bau aus target/neu als Tornante in „Programme“ und öffnet ihn. Die alte App kommt in den Papierkorb, target/neu wird gelöscht.
# Zum Ausprobieren: neue-version.sh <target-Ordner> <Zielordner>, dann wird nichts geöffnet.
set -euo pipefail
ziel="${1:-$(cd "$(dirname "$0")" && pwd)/target}"
neu="$ziel/neu/release/bundle/macos/Tornante.app"; app="${2:-/Applications}/Tornante.app"
if pgrep -qf "Tornante.app/Contents/MacOS"; then echo "Bitte zuerst die App beenden (Cmd+Q), dann noch einmal starten."; exit 1; fi
codesign --verify --deep "$neu"
if [ -d "$app" ]; then /usr/bin/trash "$app"; fi
ditto "$neu" "$app"
codesign --verify --deep "$app"
rm -rf "$ziel/neu"
if [ $# = 0 ]; then open "$app"; fi
echo "Neue Version ist da."
