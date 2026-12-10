<div align="center">

# BLOCK LAUNCHER

**Minecraft Rust Edition 26.3 for Android (ARM64)**

A launcher and game client whose engine is written in Rust (wgpu), not Java.

![Platform](https://img.shields.io/badge/platform-Android%20ARM64-3ddc84)
![Engine](https://img.shields.io/badge/engine-Rust%20%2B%20wgpu-orange)
![Minecraft](https://img.shields.io/badge/Minecraft-26.3-62b47a)

<img src="docs/images/main-menu.jpg" alt="BLOCK LAUNCHER main menu: Play, Worlds, Create Profile, Mods, Skins, Shaders, Resource Packs, Controls, Virtual Mouse, Accounts, Settings" width="760">

<sub>The main menu launcher.</sub>

</div>

A fork of VOLT UI Bypass Edition, built on the Horizon engine.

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

## Building the APK

### Requirements
- Android SDK and NDK, a JDK, Python 3, and Rust 1.95 (pinned in `rust-toolchain.toml`).
- Gradle 8.14 (the build script finds the cached copy, or pass `--gradle PATH`).
- The Android target: `rustup target add aarch64-linux-android`

### Build with Gradle (one command)
`tools/android_build.py` compiles the Rust library, stages the assets and then runs Gradle
(`gradle -p packaging/android -Pabi=arm64-v8a assembleDebug`) for you:

```sh
python3 tools/android_build.py --abi arm64-v8a --public --profile release \
  --sdk "$ANDROID_HOME" --java-home "$JAVA_HOME"
```

The signed APK is written to `.local/android/horizon-android-public.apk`. Use `--profile fast` for a
quicker, less optimized build, and `--check` to only type-check the Android target.

### Build on GitHub
Run the **Android APK** workflow (`.github/workflows/android-apk.yml`) from the Actions tab, or:

```sh
gh workflow run android-apk.yml --ref <branch> -f abis=arm64-v8a -f profile=release -f publish_release=false
```

The APK is attached to the run as an artifact.

### CurseForge key
Map search needs a CurseForge API key. Add it as the repository secret `HORIZON_CURSEFORGE_API_KEY`.
The build splits it into masked pieces and it is never stored in the source. Without it the APK
still builds and everything except map search works.

## Credits
Based on the open-source Horizon engine and the VOLT launcher. Minecraft is a trademark of Mojang
AB; this project is not affiliated with Mojang or Microsoft.
