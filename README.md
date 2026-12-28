<div align="center">

<img src="app/ui/public/icon.svg" width="84" alt="">

# Tornante

**Structured indoor cycling without the subscription, the account or the clutter.**<br>
A fast, open source training app for smart trainers, on macOS and in your browser.

[**Try the live demo**](https://lobmaierleo.github.io/Tornante/?demo&tempo=20) &nbsp; [Open the app](https://lobmaierleo.github.io/Tornante/) &nbsp; [Download for Mac](https://github.com/lobmaierleo/Tornante/releases/latest) &nbsp; [Deutsch](README.de.md)

[![CI](https://github.com/lobmaierleo/Tornante/actions/workflows/ci.yml/badge.svg)](https://github.com/lobmaierleo/Tornante/actions/workflows/ci.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-2f6f4f)](LICENSE)

<img src="docs/bilder/fahrt.webp" alt="A VO₂max workout in time-lapse: large power number, target, cadence, heart rate and the ridden power drawn over the plan" width="100%">

</div>

The demo runs with simulated devices at 20× speed, so you need neither a trainer nor a sign-up. *Tornante* is Italian for a hairpin bend, like the ones on the mountain pass behind the app. The interface is currently in German only; [translations are welcome](CONTRIBUTING.md).

## Why Tornante

**Your Zwift Cog and Click, without Zwift.** Pair the Click and shift through 21 virtual gears in any free ride or gradient workout. An illustrated guide lights up each button as you press it.

**You plan in watts.** Want 230 W for six minutes? Drag the block to 230 W and six minutes. Percent of FTP is one click away if you prefer it.

**Nothing gets lost.** Your ride is saved while you ride. If the app is killed or the browser crashes, you pick up where you stopped. If the trainer drops out, the workout pauses and reconnects, and the resistance only returns when you say so.

**ERG that lets you breathe.** If your cadence collapses, compared to how you were riding, the target drops to 60 % and eases back over ten seconds, so you don't get stuck in the "spiral of death". Steady low-cadence work keeps its full load. Stop pedalling and the clock and the resistance stop too.

**It is yours.** No account, no server, no tracking. Rides stay on your device and leave it only as a FIT file that you export yourself. After the first load, it works without internet. The one exception is opt-in: if you connect Spotify, album covers load from Spotify.

**It is small.** The Mac download is under 10 MB. The browser version starts after loading about 0.5 MB.

## A closer look

### Build workouts by dragging

Pull a block up for more watts, pull its edge for more time, drop in a climb. Repeats change together. Everything also works from the keyboard, and ZWO files go in and out.

<img src="docs/bilder/editor.webp" alt="Workout editor: dragging an interval to 230 W, extending it to six minutes and dropping in a climb" width="100%">

### Shift with Zwift Cog and Click

<img src="docs/bilder/click-hell.webp" alt="Guide for the Zwift Click with both controllers on the handlebar and the current virtual gear" width="100%">

### Start, ride, review

<table>
<tr>
<td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/bilder/start-dunkel.webp"><img src="docs/bilder/start-hell.webp" alt="Start page with the next workout and connected devices"></picture><br>One key press from opening the app to riding.</td>
<td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/bilder/fahrt-dunkel.webp"><img src="docs/bilder/fahrt-hell.webp" alt="Ride screen with large numbers"></picture><br>Readable from the saddle, in light and dark.</td>
</tr>
<tr>
<td><img src="docs/bilder/workouts-hell.webp" alt="Workout library with zone colours"><br>Your own library and groups. It starts empty, just for you.</td>
<td><img src="docs/bilder/zusammenfassung-hell.webp" alt="Ride summary with power, heart rate and time in zones"><br>Power, heart rate and time in zones, ready as a FIT file.</td>
</tr>
</table>

Strong colour always means a power zone. Everything else stays quiet.

## Get started

**In the browser:** open [lobmaierleo.github.io/Tornante](https://lobmaierleo.github.io/Tornante/) in Chrome or Edge, press `G` and connect your trainer. Safari and Firefox have no Web Bluetooth, so only the demo works there.

**On the Mac (macOS 13 or later):** download the [latest release](https://github.com/lobmaierleo/Tornante/releases/latest), unzip it and move Tornante to your Applications folder. The app is not notarized by Apple, so macOS blocks the first start. Allow it under System Settings → Privacy & Security → "Open Anyway", or [build it yourself](CONTRIBUTING.md#build).

**On the bike:** close other training apps first, because most trainers accept only one connection. Start gently the first time.

## Works with

| Device | How |
|---|---|
| Smart trainers | Bluetooth FTMS with ERG, gradient and resistance |
| Tacx and older Wahoo trainers without FTMS | Their own Bluetooth protocols, capped at 400 W |
| Power meters, heart rate, cadence and speed sensors | Bluetooth standard profiles; you choose the source for each value |
| Zwift Click | The older single and the newer two-part version |
| Spotify | Mac app only: shows and controls the Spotify app on the same Mac, also from the Zwift Click |
| Handlebar buttons | [OpenBikeControl](https://github.com/OpenBikeControl/openbikecontrol-protocol) |
| CORE | Core and skin temperature |

ANT+ is not supported.

## Status

Tornante is young, and you should know what has been proven:

- **Tested automatically:** complete rides with simulated devices in Chrome and in the Mac app, including dropouts, crashes and recovery. The native and WebAssembly cores give byte-identical answers to 35,534 recorded inputs.
- **Tested on real hardware:** one full manual test of the Mac app with a Van Rysel trainer (FTMS), Garmin Rally pedals, an HRM 600, Zwift Cog and the two-part Zwift Click, including virtual gears, dropouts and the Spotify control. In Chrome, only an early prototype has been tried on the trainer.
- **Not yet confirmed on real hardware:** Tacx, older Wahoo trainers, CORE, the older single Click, OpenBikeControl buttons and the Zwift Click in Chrome.

Do you own one of these? [Your report](https://github.com/lobmaierleo/Tornante/issues/new/choose) helps more than any pull request.

**One known limit:** the left half of the newer Click locks itself after a short while unless Zwift keeps unlocking it. Tornante does not bypass that. It tells you, and `B` on the right half shifts down instead.

**Next up:** English interface, optional Strava and Intervals.icu upload, Windows.

## Under the hood

One Rust core makes every decision, from trainer commands to FIT files. It knows nothing about Bluetooth, clocks or windows: JSON goes in, a view and a list of effects come out. That is why the Mac app and the browser behave the same, and why whole rides can be tested in milliseconds.

| Folder | Contents |
|---|---|
| [`app/kern`](app/kern) | Core: protocols, ride logic, workouts, FIT and ZWO |
| [`app/ui`](app/ui) | Interface in Svelte, plus Web Bluetooth and IndexedDB |
| [`app/mac`](app/mac) | Mac shell with Tauri, native Bluetooth and SQLite |
| [`app/wasm`](app/wasm) | The core as WebAssembly |
| [`app/pruefung`](app/pruefung) | End-to-end checks and the script behind these pictures |

Code and docs are in German. Start with the [design decisions](docs/entscheidungen.md) and the [protocol sources](docs/quellen.md).

## License

[AGPL-3.0](LICENSE). Use it, change it, share it. If you distribute a modified version or run one as a service, publish your source too.

Tornante is an independent project, not affiliated with or endorsed by Zwift, Auuki, Garmin, Tacx, Wahoo, CORE or Strava. All names belong to their owners and are used only to describe compatibility.
