#!/bin/bash
# Legt das Xcode-Projekt für iPhone und iPad in mac/gen/apple an, mit unserem Symbol und Apples Angaben zum Datenschutz.
# Vorher die Oberfläche bauen. Für eine signierte Fassung APPLE_DEVELOPMENT_TEAM setzen.
set -euo pipefail
cd "$(dirname "$0")/mac"; tauri=../ui/node_modules/.bin/tauri
$tauri ios init --ci
bilder="$(mktemp -d)"; $tauri icon icons/ios.svg -o "$bilder" --ios-color '#16262B' >/dev/null
# Apple lehnt Symbole mit Transparenz ab, auch mit unbenutzter. Über den Umweg JPEG fällt sie weg.
for b in "$bilder"/ios/*.png; do
  sips -s format jpeg -s formatOptions best "$b" --out "$bilder/b.jpg" >/dev/null
  sips -s format png "$bilder/b.jpg" --out "gen/apple/Assets.xcassets/AppIcon.appiconset/$(basename "$b")" >/dev/null
done
sips -g hasAlpha "gen/apple/Assets.xcassets/AppIcon.appiconset/AppIcon-512@2x.png" | grep -q 'hasAlpha: no'
cp PrivacyInfo.xcprivacy gen/apple/tornante_iOS/
(cd gen/apple && xcodegen generate --spec project.yml && grep -q PrivacyInfo.xcprivacy tornante.xcodeproj/project.pbxproj)
