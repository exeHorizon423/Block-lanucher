# BLOCK LAUNCHER

An Android (ARM64) launcher and game client for **Minecraft Rust Edition 26.3**. The game engine is
written in Rust (wgpu), not Java. The launcher is a fork of VOLT UI Bypass Edition built on the
Horizon engine.

> **Not real Java.** This is a Rust re-implementation. Vanilla Java Edition is the specification,
> but mods and maps that need Java code can't run here. Minecraft itself isn't included: the game's
> original resources are downloaded from official sources on your phone, and a Minecraft account
> is needed for online servers.

## What's in this version

**Platform:** Android, **ARM64 (arm64-v8a)**. The APK installs over the previous one (same signing
key and package name), so your data stays.

### Voice chat
- The old in-game voice chat (and Volt Replay) has been **removed**, and every voice chat bug it had went
  with it.
- A new voice chat is being built from scratch for ARM64. It is not in this build yet.

### Maps (new)
- **Map Import:** pick a map `.zip`; the launcher unpacks it into your single-player worlds by
  itself. No folder picking.
- **Search Maps & Download:** search CurseForge maps, tap Download, then play from Singleplayer.
- ZIPs are checked while unpacking: unsafe paths are refused, sizes are capped, and a ZIP without a
  `level.dat` isn't installed.
- Some authors only allow downloads on CurseForge's own website. For those, download the ZIP there
  and use Map Import.

### Controls
- Joystick modes: **Normal** or **Auto Sprint + Lock** (push fully forward and let go to lock the run;
  tap the gold lock to stop).
- Shift has its own button, and the Shift lock survives opening the inventory.
- The three-dot key panel no longer repeats keys that already have buttons.
- Custom controls studio for moving and resizing buttons.

### Video settings
- New **Informative** tab: **Dynamic Lights** and **Full Bright**, both off by default. They only change
  how your own game draws; nothing is sent to servers.
- FPS Setting keeps just **Boost** and **Visuals**.

### Skin preview
- 3D player preview with 14 animations: wave, jump, spin, backflip, sit, punch, clap, cheer, kick,
  headbang and more.

### Mods
- The mod browser says plainly when a mod is native Rust code: **"Native mod: will NOT run unless
  compiled in."** Built-in mods are labelled **Built-in**.
- Java mod jars aren't executed. Only mods compiled into the APK change gameplay.

## Install
1. Download the APK from the latest GitHub Actions run (Artifacts) or a release.
2. Install it over your existing copy.
3. First launch downloads the game's resources, which needs a network connection.

## Known limits
- Not tested on every phone; emulator results aren't phone performance.
- Many maps need command blocks, data packs or mods that the engine may not fully run.
- CurseForge needs the build's API key; without it, map search is off and the rest works.

## Building
CI builds the APK (`.github/workflows/android-apk.yml`, ARM64). The CurseForge key is supplied as the
repository secret `HORIZON_CURSEFORGE_API_KEY` and is split into masked pieces at build time. It is
never stored in the source.

## Credits
Based on the open-source Horizon engine and the VOLT launcher. Minecraft is a trademark of Mojang
AB; this project is not affiliated with Mojang or Microsoft.
