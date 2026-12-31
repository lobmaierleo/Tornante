#!/bin/bash
# Baut die unsignierten Apps für echte Apple-Geräte: ./apple.sh <ios|appletv> <Ordner für die .ipa>
# Ohne bezahltes Konto bei Apple gibt es keine fertig signierte App. Wer sie installiert, signiert sie mit dem eigenen Apple-Account,
# etwa mit Sideloadly oder atvloadly, siehe docs/testversion.md. Für „ios“ vorher in mac/: tauri ios init
set -euo pipefail
art="$1"; mkdir -p "$2"; ziel="$(cd "$2" && pwd)"; cd "$(dirname "$0")"; paket="$(mktemp -d)"; mkdir "$paket/Payload"
case "$art" in
  ios) rm -rf mac/gen/apple/build # sonst läge hier noch eine Fassung für den Simulator
    (cd mac && ../ui/node_modules/.bin/tauri ios build --ci --no-sign --target aarch64)
    # Je nach Fassung legt Tauri eine .ipa oder nur das Archiv ab, die App selbst steckt immer im Archiv.
    app="$(find mac/gen/apple/build -path '*.xcarchive/Products/Applications/*.app' -prune | head -1)";;
  appletv) xcodebuild -project appletv/Tornante.xcodeproj -target Tornante -configuration Release -sdk appletvos SYMROOT="$paket/bau" CODE_SIGNING_ALLOWED=NO >"$paket/bau.log" 2>&1 || { tail -40 "$paket/bau.log"; exit 1; }
    app="$paket/bau/Release-appletvos/Tornante.app";;
  *) echo "ios oder appletv?"; exit 1;;
esac
test -n "$app" && test -d "$app"
ditto "$app" "$paket/Payload/Tornante.app"; app="$paket/Payload/Tornante.app"
cp ../LICENSE ui/public/lizenzen.txt "$app/"
# Die Prüffassung führt ein Skript aus und darf nie ausgeliefert werden.
if grep -qr INDOOR_SELBSTTEST "$app"; then echo "Das ist eine Prüffassung"; exit 1; fi
programm="$app/$(plutil -extract CFBundleExecutable raw "$app/Info.plist")"
lipo -archs "$programm" | grep -qw arm64
xcrun vtool -show-build "$programm" | grep -E "platform|minos"
plutil -extract NSBluetoothAlwaysUsageDescription raw "$app/Info.plist"
(cd "$paket" && zip -qry "$ziel/Tornante-$art.ipa" Payload)
ls -l "$ziel/Tornante-$art.ipa"
