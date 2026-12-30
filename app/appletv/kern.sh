#!/bin/bash
# Bauschritt in Xcode: der Rust-Kern als Bibliothek und die Texte aller Sprachen.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
case "$PLATFORM_NAME" in appletvsimulator) ziel=aarch64-apple-tvos-sim;; *) ziel=aarch64-apple-tvos;; esac
# Xcode setzt SDKROOT für tvOS, damit scheitern Rusts Bauhelfer für den Mac.
env -u SDKROOT -u TVOS_DEPLOYMENT_TARGET cargo rustc --locked --release -p kern-wasm --crate-type staticlib --target "$ziel"
mkdir -p "$BUILT_PRODUCTS_DIR" "$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
cp "target/$ziel/release/libkern_wasm.a" "$BUILT_PRODUCTS_DIR/libtornantekern.a"
node appletv/texte.mjs "$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH/Texte.json"
cp ui/public/lizenzen.txt ../LICENSE "$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH/"
