# Abhängigkeiten und Lizenzen

Erzeugt mit `python3 pruefung/lizenzen.py` in `app/`. Aufgeführt ist, was ausgeliefert wird. Bau- und Prüfwerkzeuge stehen am Ende.

**Ergebnis:** Alle Lizenzen passen zur Veröffentlichung unter AGPL-3.0. Zu beachten:

- **MIT, Apache-2.0, BSD, ISC, Zlib, Unicode:** Urheberhinweise und Lizenztexte stehen in `app/ui/public/lizenzen.txt` und liegen App und Browser-Version bei.
- **MPL-2.0:** gilt nur für die Dateien dieser Pakete. Sie sind unverändert; bei Weitergabe muss stehen, wo ihr Quelltext liegt (crates.io).
- **OFL-1.1 (Schrift Archivo):** darf mitgeliefert, aber nicht allein verkauft werden; Lizenztext beilegen.
- **SQLite** (in `libsqlite3-sys` enthalten) ist gemeinfrei.

Das ist eine technische Durchsicht der angegebenen Lizenzen, keine Rechtsberatung.

## Oberfläche (Browser und App)

| Paket | Version | Lizenz |
|---|---|---|
| svelte | 5.63.0 | MIT |
| @fontsource-variable/archivo | 6.0.0 | OFL-1.1 |

## Direkt verwendete Rust-Pakete

| Paket | Version | Lizenz | Browser |
|---|---|---|---|
| btleplug | 0.13.7 | MIT/Apache-2.0/BSD-3-Clause |  |
| dbus | 0.9.12 | Apache-2.0/MIT |  |
| futures | 0.3.34 | MIT OR Apache-2.0 |  |
| jni | 0.22.5 | MIT OR Apache-2.0 |  |
| jni | 0.21.1 | MIT/Apache-2.0 |  |
| objc2 | 0.6.5 | MIT |  |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |  |
| objc2-foundation | 0.3.2 | MIT |  |
| objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |  |
| roxmltree | 0.20.0 | MIT OR Apache-2.0 | ja |
| rusqlite | 0.37.0 | MIT |  |
| serde | 1.0.230 | MIT OR Apache-2.0 | ja |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | ja |
| tauri | 2.13.1 | Apache-2.0 OR MIT |  |
| tauri-plugin-dialog | 2.9.0 | Apache-2.0 OR MIT |  |
| tauri-plugin-fs | 2.8.0 | Apache-2.0 OR MIT |  |
| tokio | 1.55.0 | MIT |  |
| uuid | 1.30.0 | Apache-2.0 OR MIT |  |
| windows | 0.62.2 | MIT OR Apache-2.0 |  |

## Alle 365 Rust-Pakete nach Lizenz

**MIT OR Apache-2.0** (157): android_system_properties 0.1.7, anyhow 1.0.105, async-trait 0.1.92, base64 0.23.1, base64 0.21.7, bitflags 2.13.2, block-buffer 0.12.3, bluez-async 0.9.1, bluez-generated 0.4.0, camino 1.2.6, cargo-platform 0.3.5, cfg-if 1.0.5, cookie 0.18.4, core-foundation 0.10.1, core-foundation-sys 0.8.7, core-graphics 0.25.0, core-graphics-types 0.2.0, cpufeatures 0.3.2, crc32fast 1.5.6, crossbeam-channel 0.5.17, crossbeam-utils 0.8.23, crypto-common 0.2.2, deranged 0.5.9, digest 0.11.3, dirs 7.0.0, dirs-sys 0.5.0, displaydoc 0.2.7, dtoa 1.0.11, dyn-clone 1.0.20, embed_plist 1.2.2, erased-serde 0.4.12, fdeflate 0.3.7, field-offset 0.3.7, flate2 1.1.11, form_urlencoded 1.2.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.3.4, getrandom 0.4.4, glob 0.3.4, hashbrown 0.14.5, hashbrown 0.12.3, hashbrown 0.17.2, hashbrown 0.15.5, hashlink 0.10.0, heck 0.5.0, html5ever 0.40.1, http 1.6.0, httparse 1.10.1, hybrid-array 0.4.16, idna 1.1.0, ipnet 2.12.3, itoa 1.0.19, jni 0.22.5, jni-macros 0.22.5, jni-sys 0.3.1, jni-sys 0.4.1, jni-sys-macros 0.4.1, jsonptr 0.8.2, keyboard-types 0.8.3, libc 0.2.192, lock_api 0.4.14, log 0.4.35, markup5ever 0.40.0, mime 0.3.18, ndk 0.9.0, ndk-context 0.1.1, ndk-sys 0.6.0+11769913, num-conv 0.2.2, once_cell 1.21.4, parking_lot 0.12.5, parking_lot_core 0.9.12, percent-encoding 2.3.2, png 0.18.1, powerfmt 0.2.1, proc-macro-crate 3.5.0, proc-macro2 1.0.109, quote 1.0.47, regex 1.13.2, regex-automata 0.4.19, regex-syntax 0.8.12, reqwest 0.13.5, roxmltree 0.20.0, rustversion 1.0.23, scopeguard 1.2.0, semver 1.0.28, serde 1.0.230, serde-untagged 0.1.9, serde_core 1.0.230, serde_derive 1.0.230, serde_derive_internals 0.29.1, serde_json 1.0.157, serde_repr 0.1.21, serde_spanned 1.1.3, serde_with 3.25.0, serde_with_macros 3.25.0, serialize-to-javascript 0.1.2, serialize-to-javascript-impl 0.1.2, servo_arc 0.5.0, sha2 0.11.3, simdutf8 0.1.5, siphasher 1.0.6, smallvec 1.16.7, socket2 0.6.7, stable_deref_trait 1.2.1, static_assertions 1.1.0, string_cache 0.11.0, swift-rs 1.0.9, syn 3.0.10, syn 2.0.119, tao-macros 0.1.4, tendril 0.5.1, thiserror 1.0.69, thiserror 2.0.24, thiserror-impl 1.0.69, thiserror-impl 2.0.24, time 0.3.55, time-core 0.1.9, time-macros 0.2.32, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.22+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spec-1.1.0, tray-icon 0.27.0, typeid 1.0.3, typenum 1.20.1, unicode-segmentation 1.14.0, url 2.5.9, web-time 1.1.0, web_atoms 0.3.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.100.0, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.3.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.61.2, windows-sys 0.45.0, windows-sys 0.101.0, windows-targets 0.42.2, windows-threading 0.2.1, windows-version 0.1.7, windows_x86_64_msvc 0.42.2

**MIT** (92): atk 0.19.0, atk-sys 0.19.0, block2 0.6.2, bytes 1.12.2, cairo-rs 0.22.11, cairo-sys-rs 0.22.9, cargo_metadata 0.23.1, cfb 0.14.0, combine 4.6.10, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, dashmap 6.2.1, derive_more 2.1.1, derive_more-impl 2.1.1, dlopen2 0.8.2, dlopen2_derive 0.4.3, dom_query 0.30.1, gdk 0.19.0, gdk-pixbuf 0.22.11, gdk-pixbuf-sys 0.22.9, gdk-sys 0.19.0, gdkwayland-sys 0.19.0, gdkx11 0.19.0, gdkx11-sys 0.19.0, gio 0.22.11, gio-sys 0.22.11, glib 0.22.11, glib-macros 0.22.11, glib-sys 0.22.11, gobject-sys 0.22.9, gtk 0.19.0, gtk-sys 0.19.0, gtk3-macros 0.19.0, http-body 1.1.0, http-body-util 0.1.5, hyper 1.13.1, hyper-util 0.1.22, ico 0.6.0, infer 0.22.0, javascriptcore-rs 2.1.0, javascriptcore-rs-sys 2.1.0, libsqlite3-sys 0.35.0, memoffset 0.9.1, mio 1.2.6, new_debug_unreachable 1.0.6, objc2 0.6.5, objc2-encode 4.1.0, objc2-foundation 0.3.2, pango 0.22.9, pango-sys 0.22.11, phf 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0, plist 1.11.0, precomputed-hash 0.1.1, quick-xml 0.42.0, rfd 0.18.0, rusqlite 0.37.0, schemars 0.8.22, schemars_derive 0.8.22, serde-xml-rs 0.8.2, simd-adler32 0.3.10, slab 0.4.12, soup3 0.9.0, soup3-sys 0.9.0, strsim 0.11.1, synstructure 0.14.0, tokio 1.55.0, tokio-macros 2.7.2, tokio-stream 0.1.19, tokio-util 0.7.20, tower 0.5.3, tower-http 0.6.11, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.45, tracing-core 0.1.37, try-lock 0.2.5, urlpattern 0.6.0, want 0.3.2, webkit2gtk 3.1.0, webkit2gtk-sys 3.1.0, webview2-com 0.39.1, webview2-com-macros 0.8.1, webview2-com-sys 0.39.1, winnow 1.0.5, x11 2.21.0, x11-dl 2.21.0, xml 1.4.0, zmij 1.0.23

**Apache-2.0 OR MIT** (34): async-channel 2.5.0, atomic-waker 1.1.2, bit-set 0.11.1, bit-vec 0.10.2, concurrent-queue 2.5.0, const-oid 0.10.3, ctor 1.0.15, equivalent 1.0.3, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 2.5.0, idna_adapter 1.2.2, indexmap 2.15.0, indexmap 1.9.3, libappindicator 0.10.0, libappindicator-sys 0.10.0, muda 0.22.3, parking 2.2.1, pin-project-lite 0.2.19, rustc-hash 2.1.5, simd_cesu8 1.2.1, tauri 2.13.1, tauri-codegen 2.8.1, tauri-macros 2.8.1, tauri-plugin-dialog 2.9.0, tauri-plugin-fs 2.8.0, tauri-runtime 2.13.1, tauri-runtime-wry 2.14.0, tauri-utils 2.11.1, utf8_iter 1.1.0, utf_types 1.0.0, uuid 1.30.0, window-vibrancy 0.8.1, wry 0.58.2

**Zlib OR Apache-2.0 OR MIT** (19): dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-cloud-kit 0.3.2, objc2-core-bluetooth 0.3.2, objc2-core-data 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-image 0.3.2, objc2-core-location 0.3.2, objc2-core-services 0.3.2, objc2-core-text 0.3.2, objc2-exception-helper 0.1.1, objc2-io-surface 0.3.2, objc2-quartz-core 0.3.2, objc2-security 0.3.2, objc2-ui-kit 0.3.2, objc2-uniform-type-identifiers 0.3.2, objc2-user-notifications 0.3.2, objc2-web-kit 0.3.2

**Unicode-3.0** (18): icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7

**MIT/Apache-2.0** (9): fallible-iterator 0.3.0, fallible-streaming-iterator 0.1.9, foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, ident_case 1.0.1, jni 0.21.1, json-patch 5.0.0, winapi 0.3.9

**MPL-2.0** (5): cssparser 0.38.0, cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0, selectors 0.41.0

**Unlicense OR MIT** (4): aho-corasick 1.1.5, byteorder 1.5.1, memchr 2.8.4, winapi-util 0.1.11

**Apache-2.0/MIT** (4): cesu8 1.1.0, dbus 0.9.12, dbus-tokio 0.7.6, libdbus-sys 0.2.7

**Zlib** (3): foldhash 0.2.0, foldhash 0.1.5, zlib-rs 0.6.10

**BSD-3-Clause** (2): alloc-no-stdlib 3.0.0, alloc-stdlib 0.3.0

**MIT OR Zlib OR Apache-2.0** (2): miniz_oxide 0.8.9, miniz_oxide 0.9.1

**BSD-3-Clause OR MIT OR Apache-2.0** (2): num_enum 0.7.6, num_enum_derive 0.7.6

**Unlicense/MIT** (2): same-file 1.0.6, walkdir 2.5.1

**Apache-2.0** (2): sync_wrapper 1.0.3, tao 0.38.0

**0BSD OR MIT OR Apache-2.0** (1): adler2 2.0.1

**BSD-3-Clause AND MIT** (1): brotli 9.1.6

**BSD-3-Clause/MIT** (1): brotli-decompressor 6.4.2

**MIT/Apache-2.0/BSD-3-Clause** (1): btleplug 0.13.7

**Apache-2.0 AND MIT** (1): dpi 0.1.2

**CC0-1.0 OR MIT-0 OR Apache-2.0** (1): dunce 1.0.5

**Apache-2.0 / MIT** (1): fnv 1.0.7

**ISC** (1): libloading 0.9.1

**MIT OR Apache-2.0 OR Zlib** (1): raw-window-handle 0.6.2

**(MIT OR Apache-2.0) AND Unicode-3.0** (1): unicode-ident 1.0.27

## Nur zum Bauen und Prüfen, nicht ausgeliefert

Vite, TypeScript, svelte-check, vite-plugin-svelte, Tauri-CLI (MIT bzw. Apache-2.0), fitdecode (MIT, unabhängiger FIT-Leser), Google Chrome für den Durchlauf.
