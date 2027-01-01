# Contributing

Issues and pull requests are welcome in English or German. The most useful contribution right now is a **device report**: which trainer, sensor or controller did you try, and what happened?

## Ground rules

- **Do not copy code from other training apps**, and do not translate it either. Protocol knowledge comes from specifications and public descriptions, and every source goes into [`docs/quellen.md`](docs/quellen.md).
- **Logic belongs in the core** (`app/kern`). The interface only shows the view and carries out effects.
- **Resistance is a safety topic.** Any change to trainer commands needs a test that shows the load is released on pause, stop and errors.
- Code and comments are in German. If that is a hurdle, write in English and we will sort it out in review.
- Interface texts are keyed by their German wording and translated in `app/ui/src/sprachen/` and `app/kern/src/sprache.rs`. Corrections from native speakers are welcome.
- For larger changes, please open an issue first.

Contributions are licensed under [AGPL-3.0](LICENSE), like the rest of the project.

## Build

You need [Rust](https://rustup.rs) with the WebAssembly target, and Node.js 24 or later.

```bash
rustup target add wasm32-unknown-unknown
```

Browser version, then open http://localhost:5198 in Chrome or Edge:

```bash
cd app/ui && npm ci && npm run build && npm run preview
```

Mac, Windows or Linux app (after building the browser version). It ends up in `app/target/release/bundle/`. On Windows, use Git Bash and install the Visual Studio C++ build tools first:

```bash
cd app/mac && ../ui/node_modules/.bin/tauri build
```

Add `?demo&tempo=20` to the address to ride with simulated devices at 20× speed.

### Phones, tablets and TVs

To install a finished test version, see [docs/test-version.md](docs/test-version.md). This section is about building it yourself.

Everything below runs in `app/`, after `npm --prefix ui ci && npm --prefix ui run build`. None of it has been tried with a real trainer yet; reports are welcome.

- **Linux:** the desktop build above needs `libwebkit2gtk-4.1-dev`, `libdbus-1-dev` and `librsvg2-dev`. It makes a `.deb` and an `.rpm`.
- **Android and Android TV:** Android SDK, NDK and Java 21, then in `mac/`: `../ui/node_modules/.bin/tauri android build --apk`. Without `TORNANTE_SCHLUESSEL` (path to a keystore with the alias `tornante`) and `TORNANTE_KENNWORT` it is signed with a debug key. An update only installs over an app signed with the same key. Releases include Android only if the repository secrets `ANDROID_SCHLUESSEL` (that keystore, base64) and `ANDROID_KENNWORT` are set.
- **iPhone and iPad:** a Mac with Xcode and `xcodegen`, then `./ios.sh` and in `mac/`: `../ui/node_modules/.bin/tauri ios dev --open`. Choose your team in Xcode and run it on your device. `./apple.sh ios <folder>` makes the unsigned `.ipa` from the releases, `./apple.sh appletv <folder>` the one for Apple TV. With a free Apple account the app stops working after 7 days and has to be installed again.
- **Apple TV:** `rustup target add aarch64-apple-tvos aarch64-apple-tvos-sim`, open `appletv/Tornante.xcodeproj` in Xcode, choose your team and run it.
- **LG, webOS 24 or later:** `node tv/baue.mjs`, then with LG's tools (`npm i -g @webos-tools/cli`) `ares-package --no-minify target/tv/lg` and `ares-install --device <tv> <file>.ipk`. The TV needs LG's Developer Mode app and a free LG developer account. When the developer session runs out, the TV removes the app, so extend it in time.
- **Samsung, Tizen 8 or later:** `node tv/baue.mjs`, then package and sign `target/tv/samsung` with a Samsung certificate in Tizen Studio and install it from there. Samsung lists Bluetooth for apps as optional, so it depends on the model.

## Checks

Run these in `app/`:

| Command | Checks |
|---|---|
| `cargo test --workspace --exclude kern-wasm` | Core and app shell (macOS and Windows; use `-p kern` elsewhere) |
| `node pruefung/abgleich.mjs` | Native and WebAssembly cores answer identically |
| `npm --prefix ui run check` | Types |
| `node pruefung/browser.mjs /tmp/tornante` | A complete ride in Google Chrome on macOS, after `npm run build` |
| `pruefung/mac.sh /tmp/tornante-mac` | The same in the Mac, Windows or Linux app, with a separate data folder |
| `node pruefung/formate.mjs /tmp/formate` | Phone, tablet and TV layouts, and riding with a TV remote only |
| `node pruefung/grenzen.mjs /tmp/grenzen` | Edge cases (long names, missing values, many hints) on 21 screen sizes |
| `node tv/baue.mjs && node pruefung/tv.mjs /tmp/tv` | The LG and Samsung apps, with imitations of their Bluetooth interfaces |
| `node pruefung/android.mjs`, `pruefung/ios.sh`, `pruefung/appletv.sh` | A ride in emulators and simulators, see `.github/workflows/ci.yml` |
| `python3 pruefung/lizenzen.py` | Licenses of all dependencies |
| `node pruefung/bilder.mjs` | Retakes the README pictures (needs ffmpeg) |
