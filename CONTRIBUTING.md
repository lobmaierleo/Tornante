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

Mac or Windows app (after building the browser version). It ends up in `app/target/release/bundle/`. On Windows, use Git Bash and install the Visual Studio C++ build tools first:

```bash
cd app/mac && ../ui/node_modules/.bin/tauri build
```

Add `?demo&tempo=20` to the address to ride with simulated devices at 20× speed.

## Checks

Run these in `app/`:

| Command | Checks |
|---|---|
| `cargo test --workspace --exclude kern-wasm` | Core and app shell (macOS and Windows; use `-p kern` elsewhere) |
| `node pruefung/abgleich.mjs` | Native and WebAssembly cores answer identically |
| `npm --prefix ui run check` | Types |
| `node pruefung/browser.mjs /tmp/tornante` | A complete ride in Google Chrome on macOS, after `npm run build` |
| `pruefung/mac.sh /tmp/tornante-mac` | The same in the Mac or Windows app, with a separate data folder |
| `python3 pruefung/lizenzen.py` | Licenses of all dependencies |
| `node pruefung/bilder.mjs` | Retakes the README pictures (needs ffmpeg) |
