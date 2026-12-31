# How to get the test version

[Deutsch](testversion.md)

All files are on the [releases page](https://github.com/lobmaierleo/Tornante/releases), under “Assets” of the newest entry marked “Pre-release”. If the file for your device is missing there, this test version does not include it yet.

**This is a test version.** Except on the Mac, Tornante has only been tested with simulated trainers. Stay close to the trainer on your first ride, start with little resistance and check that “Pause” releases it. [Tell us](https://github.com/lobmaierleo/Tornante/issues/new/choose) what works and what doesn't.

| Your device | File | Effort |
|---|---|---|
| Mac, macOS 13 or later | `…-mac.zip` | low |
| Windows PC | `…-windows.exe` | low |
| Linux PC | `…-linux.deb` or `…-linux.rpm` | low |
| Raspberry Pi and other ARM computers | `…-linux-arm64.deb` or `…-linux-arm64.rpm` | low |
| Android phone or tablet | `…-android.apk` | low |
| Android TV, Google TV | `…-android.apk` | medium |
| iPhone, iPad | `…-ios.ipa` | medium, renew every 7 days |
| Apple TV | `…-appletv.ipa` | high, renew every 7 days |
| LG TV from webOS 24 (2024) | `…-lg.ipk` | high |
| Samsung TV from Tizen 8 (2024) | `…-samsung.wgt` | high, not every model |

**Another TV?** Older LG and Samsung models and other brands without Google TV are not supported. Plug in a Google TV stick or box, connect a computer by HDMI, or mirror your phone.

**Not supported:** Apple Watch and Apple Vision Pro.

## Mac
1. Unzip the file and move Tornante to Applications.
2. macOS warns on the first start because Apple has not notarized the app. Allow it under System Settings → Privacy & Security → “Open Anyway”.

## Windows
Run the installer. It is not signed, so Windows shows a warning first: “More info” → “Run anyway”.

## Linux
The `.deb` is for Debian 12, Ubuntu 22.04, Raspberry Pi OS 12 (64-bit) and later, the `.rpm` for Fedora. Open it with your software manager or install it in a terminal:

```bash
sudo apt install ./Tornante-*-linux.deb     # Fedora: sudo dnf install ./Tornante-*-linux.rpm
```

## Android phone and tablet
You need Android 7 or later.

1. Download the `.apk` on the phone and open it.
2. Allow your browser to install apps when Android asks.
3. When you first connect, allow access to nearby devices. Before Android 12 this is called “Location”.

If the page stays empty or Tornante reports an outdated browser component, update “Android System WebView” in the Play Store. During 2027 Google is gradually introducing stricter rules for apps from outside the Play Store. If your phone asks for a developer registered with Google, see [Google's guide](https://developer.android.com/developer-verification).

## Android TV and Google TV
The TV or stick needs Bluetooth. Move the `.apk` to the TV with a file transfer app such as “Send files to TV” and open it there with a file manager. Allow the installation of unknown apps. You control Tornante with the remote.

## iPhone and iPad
On iPhone and iPad, Tornante only runs in landscape. You need iOS 16 or later, a Mac or Windows PC and an Apple account. A free one is enough. Tornante is not in the App Store.

1. Install [Sideloadly](https://sideloadly.io) on the computer and connect the iPhone by cable.
2. Drag the `.ipa` into Sideloadly, sign in with your Apple account and start the installation.
3. On the iPhone, turn on Developer Mode under Settings → Privacy & Security.
4. Trust your account under Settings → General → VPN & Device Management.

With a free account the app runs for 7 days. Then install it again on top, with the same account, and your data stays. Sideloadly is not made by us; a separate Apple account is a good idea.

## Apple TV
You need tvOS 17 or later, a computer on the same network and an Apple account.

1. Install [atvloadly](https://github.com/bitxeno/atvloadly) on the computer.
2. On the Apple TV open Settings → Remotes and Devices → Remote App and Devices.
3. Choose the Apple TV in atvloadly and enter the code it shows.
4. Choose the `.ipa` and install it.

With a free account the app runs for 7 days here too. atvloadly can renew it while it runs on the computer. It is not made by us; a separate Apple account is a good idea here too. Workouts and rides move to and from the TV through your phone on the same Wi-Fi.

## LG TV
You need webOS 24 or later, a computer on the same network and a free [LG developer account](https://webostv.developer.lge.com).

1. On the TV, install the “Developer Mode” app from the LG Content Store, sign in and turn on “Dev Mode”. The TV restarts.
2. Open the app again and turn on “Key Server”.
3. On the computer, install [Dev Manager](https://github.com/webosbrew/dev-manager-desktop) and add the TV.
4. Click “Install” there and choose the `.ipk`.

Developer mode ends after 1000 hours, and the TV then deletes the app and your rides. Extend it in time in the “Developer Mode” app. This version cannot import or export files.

## Samsung TV
You need Tizen 8 or later, a computer on the same network and a Samsung account. Samsung leaves it to each model whether apps may use Bluetooth, so you only find out by trying.

1. On the TV open “Apps”, enter 12345 on the remote, turn on “Developer mode” and enter your computer's IP address. Restart the TV.
2. On the computer, install [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung).
3. Choose your own `.wgt` file there and install it. The first time you sign in with your Samsung account so the program can sign the app for your TV.

This version cannot import or export files.
