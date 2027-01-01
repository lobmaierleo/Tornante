<div align="center">

<img src="app/ui/public/icon.svg" width="72" alt="">

# Tornante

A free, open source indoor cycling app for smart trainers.<br>
Runs on macOS and Windows. A test version runs on Linux, phones, tablets and TVs. No account needed.

[Download](https://github.com/lobmaierleo/Tornante/releases/latest) · [Deutsch](README.de.md)

<img src="docs/bilder/fahrt.webp" alt="A workout in time-lapse: power, target, cadence and heart rate above the plan" width="100%">

</div>

## Features

- Structured workouts in ERG mode, free rides with gradient or fixed resistance
- Workout editor in watts, with ZWO import and export
- Works with Zwift Cog and Click: virtual gears and ride controls on the handlebar
- Rides are saved as you go and can be resumed after a crash
- Ride history and FIT export; your data stays on your device
- Shows and controls whatever is playing on your computer, such as Spotify, Apple Music or a browser tab (Mac and Windows app)

The interface is available in English, German, French, Italian and Spanish. It follows your system and can be changed in the profile.

<img src="docs/bilder/editor.webp" alt="Workout editor: dragging blocks to change power and duration" width="100%">

## Install

- **Mac (macOS 13 or later):** unzip the [download](https://github.com/lobmaierleo/Tornante/releases/latest) and move Tornante to Applications. It is not notarized by Apple; allow the first start under System Settings → Privacy & Security → "Open Anyway".
- **Windows:** run the [installer](https://github.com/lobmaierleo/Tornante/releases/latest). It is not signed, so Windows shows a warning first.

### Test version for more devices

Linux, Raspberry Pi, Android, iPhone, iPad, Apple TV and TVs from LG and Samsung come as a test version. It is built and checked automatically with simulated trainers. **None of these has been tried with a real trainer yet.**

**[How to get the test version on your device](docs/test-version.md)**

Close other training apps before you connect; most trainers accept only one connection.

## Devices

| Device | Support | Tried on real hardware |
|---|---|---|
| Smart trainers with Bluetooth FTMS | ERG, gradient, resistance | Van Rysel |
| Tacx and older Wahoo trainers without FTMS | ERG, gradient, up to 400 W | not yet |
| Power, heart rate, cadence and speed sensors | Bluetooth | Garmin Rally, HRM 600 |
| Zwift Click | one-part and two-part version | two-part |
| [OpenBikeControl](https://github.com/OpenBikeControl/openbikecontrol-protocol) buttons | shifting | not yet |
| CORE | core and skin temperature | not yet |

ANT+ is not supported. The real-hardware tests were done with the Mac app. The Windows app and the test versions have only been tested with simulated devices.

The left half of the two-part Click locks itself unless Zwift unlocks it from time to time. Tornante does not bypass this; the right half then takes over the main functions.

[Reports about other devices](https://github.com/lobmaierleo/Tornante/issues/new/choose) are welcome.

## Development

A Rust core holds all the logic, with a Svelte interface and Tauri for the desktop, Android and iOS apps. Apple TV has its own SwiftUI interface. See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build it. Code and docs are in German: [design decisions](docs/entscheidungen.md), [protocol sources](docs/quellen.md).

## License

[AGPL-3.0](LICENSE)

Tornante is an independent project, not affiliated with or endorsed by Zwift, Spotify, Garmin, Decathlon, Tacx, Wahoo or CORE, Apple, Google, LG or Samsung. Names belong to their owners and only describe compatibility.
