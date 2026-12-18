# Keychron Battery Tray

**See your Keychron mouse’s battery percentage right in the Windows system tray.** The icon updates every minute, even when Keychron Launcher is closed. The app runs locally and needs no browser, internet connection, or background service.

![Tray icons showing 54% in green, 21% in amber, 7% in red, 86% while charging, and a dash when unavailable](docs/indicadores.png)

[![Windows CI](https://github.com/Mancuerna/keychron-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/Mancuerna/keychron-battery/actions/workflows/ci.yml)

**[Download for Windows x64](https://github.com/Mancuerna/keychron-battery/releases/latest/download/KeychronBatteryTray.exe)** · [All releases and SHA-256 checksums](https://github.com/Mancuerna/keychron-battery/releases) · [Supported mice](#supported-mice)

## Get started

1. Save `KeychronBatteryTray.exe` where you want to keep it and double-click it. No installation is required.
2. Connect your mouse using a [supported receiver or USB cable](#supported-mice).
3. Look for the battery icon next to the clock. If Windows hides it, open the **^** menu and drag the icon onto the taskbar.

The number is the battery percentage. The bar below it shows how much charge remains. Hover over the icon for the mouse model, connection type, and charging status.

| Icon | Meaning |
| --- | --- |
| Green | Above 25% |
| Amber | 11–25% |
| Red | 10% or less |
| Blue | Charging |
| Gray with a dash | No current reading |

### Language and controls

The app follows your Windows display language by default. All Spanish regional variants use Spanish. English and other languages use English. To override this setting, click the tray icon and choose **Language → English** or **Idioma → Español**. Select **Automatic (Windows)** to follow Windows again.

| English | Español | Action |
| --- | --- | --- |
| **Refresh now** | **Actualizar ahora** | Read the battery immediately. |
| **Start with Windows** | **Iniciar con Windows** | Toggle automatic startup for your Windows account. Off by default. |
| **Language** | **Idioma** | Choose Automatic (Windows), English, or Español. |
| **Exit** | **Salir** | Quit the app. |

The choice takes effect immediately and also applies to `--status`. The app saves your selection under `HKCU\Software\KeychronBatteryTray\Language` for your account only. It never changes the Windows display language.

If the mouse goes to sleep, the app retries every 15 seconds. Move the mouse and select **Refresh now** to check immediately.

To update, select **Exit**, replace the executable, and reopen it. If you enabled automatic startup, turn it off before moving or deleting the file. The setting stores the executable path in the `KeychronBatteryTray` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Only one tray instance runs per Windows session.

## Supported mice

| Mouse | Connection | Status |
| --- | --- | --- |
| G6 HE 8K · `3434:D09D` | TurboLink 8K · `3434:D05A` | Verified on physical hardware running Windows x64 |
| G6 HE 8K · `3434:D09D` | USB cable | Implemented, awaiting hardware testing |
| M6 8K · `3434:D049` | USB cable or Ultra-Link 8K · `3434:D028` | Experimental |
| M6 · `3434:D064` | USB cable or Link-KM · `3434:D026` | Experimental |

The app displays one mouse at a time and prioritizes a wired connection. It reads the battery installed in the mouse. Bluetooth, the dock’s spare battery, and the 1K and 4K protocols are currently unsupported.

## Build from source

The app uses Rust, Win32, and the native Windows backend of `hidapi`. Install [Rust with the MSVC toolchain](https://www.rust-lang.org/tools/install) and Visual Studio Build Tools with **Desktop development with C++** and the Windows SDK. Run these commands in PowerShell from the repository root.

```powershell
cargo build --release --locked
.\target\release\keychron-battery-tray.exe
```

### Read the battery once

Use `--status` to print a single reading without starting another tray instance. Pipe the output through PowerShell because the executable uses the Windows GUI subsystem.

```powershell
.\target\release\keychron-battery-tray.exe --status | Out-String
```

The exit code is `0` for a valid reading and `1` when no reading is available.

### Run the checks

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

To build the portable executable and its SHA-256 checksum locally, run `./scripts/build.ps1` in PowerShell 7.4 or later. The script writes both files to `dist/`.

## How the battery query works

[Keychron’s Launcher guide](https://www.keychron.com/blogs/news/keychron-launcher-guide) describes how the web app uses WebHID. We found no documented public API for this battery reading. The implementation follows the commands observed in [Keychron Launcher](https://launcher.keychron.com/) and verified with a TurboLink 8K receiver. Firmware changes may affect compatibility.

The app opens the vendor-defined HID collection with usage page `0xFFC1` and usage `0x0001`. It only requests status information and leaves settings and firmware unchanged. Offsets below are zero-based and include the report ID in the first byte on Windows.

| Query | Request | Reply | Data layout |
| --- | --- | --- | --- |
| Receiver status | `B5 03` | `B6 03` | Three five-byte slots start at offset 3. Each contains a little-endian vendor ID, a little-endian product ID, and a connection flag. |
| Mouse information | `B3 06` | `B4 06` | At offset 20, the low seven bits hold the percentage and the high bit indicates charging. |

For example, `0x36` means 54% on battery and `0xB6` means 54% while charging. The [reader and its tests](src/battery.rs) show how the app rejects empty responses and percentages above 100.

Technical references include the [BatteryHub driver](https://github.com/maoleng/Wireless-Device-Battery-Monitor/blob/main/src/drivers/keychron.cpp), [keychronctl](https://github.com/impact112/keychronctl), [keychron-battery for Linux](https://github.com/xdarklight/keychron-battery), and Microsoft’s [Shell_NotifyIconW documentation](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw).

## Publish a release

[Release Please](https://github.com/googleapis/release-please-action) uses [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) on `main` to prepare a release pull request. Use `fix:` for bug fixes and `feat:` for new features. Review the proposed version, [changelog](CHANGELOG.md), and Windows CI results before merging.

After the merge, GitHub Actions builds the tagged source, checks the Windows file version, and attaches the executable and its SHA-256 checksum to a draft release. It downloads both files and verifies them before publishing. To retry an interrupted release, choose **Actions → Release → Run workflow** and enter the existing tag, such as `v0.2.0`. The workflow refuses to overwrite a published release.

---

This is an independent project with no affiliation with Keychron.
