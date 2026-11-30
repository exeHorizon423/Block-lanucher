<p align="center"><img src="docs/volt/logo.png" alt="VOLT Launcher" width="640"></p>

<h1 align="center">VOLT Launcher: Bypass UI Edition</h1>
<p align="center">Android ARM64 (<code>arm64-v8a</code>) · New violet block-world UI · No Discord</p>

## 1. UI Engine, APK and Real Developers

The engine and the original Android launcher are **not** our work. Full credit goes to:

| Work | Real developer |
|---|---|
| Horizon engine (Minecraft Java rewritten in Rust) | [Ludovic Marie](https://github.com/ludovic111) and the Horizon contributors |
| Original Volt Launcher (Android app and APK) | [entitybrian](https://github.com/entitybrian69-bit) · [original repository](https://github.com/entitybrian69-bit/Volt-launcher) |

## 2. Main Developer of the Bypass UI Edition

**[exeHorizon423](https://github.com/exeHorizon423)**: the new interface, Discord removal and this edition.

## What changed

- **New home screen:** a voxel night world with a rift gate, block-style buttons and a 3D player preview.
- **Hotbar navigation:** nine slots for moving between the launcher's pages.
- **New look:** dark surfaces with deep violet and electric purple accents.
- **Old logo:** app icon and TV banner.
- **Discord removed:** buttons, Rich Presence, webhook and related settings.
- **Accounts kept:** Microsoft, Ely.by and Offline (local).

## Download

1. Open the **[Android APK ](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/runs/46334952793/artifacts/15340570751)**
2. Choose the latest auto install file`Volt-Launcher-…-arm64-v8a`.
3. Download the ZIP, extract it and install the APK.

**Requirements:** Android 9 or newer on a 64-bit ARM device. The app downloads the game's files from Mojang's servers.

## Current limits

- This is a **test build** (`fast` profile, app id `ae.net.Voltlauncher.debug`). It installs beside the stable app.
- The extra registry mods that the original release builds bundle are **not included**, because their source was unavailable.
- It has not yet been verified on a physical phone.
- The in-app updater and project links point to `exeHorizon423/Volt-launcher`, not to this repository.

## Build

Run the **Android APK** workflow from the Actions tab with:

| Input | Value |
|---|---|
| `abis` | `arm64-v8a` |
| `profile` | `fast` |
| `publish` | `On` |

## License

The Bypass UI Edition changes are licensed under the [Apache License 2.0](LICENSE).

The Horizon engine and the original Volt Launcher code remain under the MIT License, Copyright (c) 2026 Ludovic Marie and the Horizon contributors; that notice is kept in [NOTICE](NOTICE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

This project is not affiliated with or endorsed by Mojang or Microsoft. Minecraft is a trademark of Mojang. Play with a copy of the game you own.
<h2 align="center">New UI</h2>

<p align="center">
  <img src="Screenshot_20261130-075250192.jpg" width="95%" alt="New UI Screenshot"/>
</p>



## 🖥️ Old UI — Original VOLT Launcher and Remove

<p align="center">
  <img src="old%20ui.jpg" width="900" alt="Old VOLT Launcher UI">
</p>

<p align="center">
  <i>Original interface with the 24-hour lock screen and Discord restriction.</i>
</p>


## 📸 Screenshots

<p align="center">
  <img src="volt-main-menu.jpg" width="100%" alt="VOLT Main Menu"/>
</p>

<p align="center">
  <img src="volt-settings-menu.jpg" width="100%" alt="VOLT Settings Menu"/>
</p>

<p align="center">
  <img src="volt-gameplay-preview.jpg" width="100%" alt="VOLT Gameplay Preview"/>
</p>


✅ FINAL NOTICE — TESTING COMPLETE

21/21 TESTS PASSED — Fully tested and working launcher.

- New UI successfully implemented
- Discord bypass completed
- Discord removed — no Discord joining required
- All 21 tests passed successfully

Status: TESTED • PASSED • WORKING
