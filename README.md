<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/volt/logo.png" alt="VOLT Launcher" width="640"></p>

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

## Voice Chat (new)

In-game voice chat built into the launcher, with no separate app, plus a Paper plugin for the server.

- **Proximity voice:** players hear each other by distance (default 48 blocks, set on the server).
- **Groups:** create a group, join it with a password, leave it, see its members. Group members hear each other at any distance.
- **Voice menu** in the launcher style: Settings and Group buttons, microphone and speaker toggles.
- **On-screen microphone badge:** Always, only When talking, or Hidden, in any of the four screen corners.
- **Player icons:** a red crossed microphone over muted players, a green microphone over players who are talking.
- **Key binds:** *Main Menu* and *Mic Start Shortcut* (both show "Not bound" until you set them).
- **Encrypted UDP:** ChaCha20-Poly1305, a separate key per player. Not end-to-end: the server relays and can decrypt audio.
- **Persistent signing key:** later APKs install as updates, without uninstalling.

### Server setup (Paper 26.3)

1. Download the plugin from the [Voice Plugin workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/voice-plugin.yml) (artifact `VoltVoice-plugin`) and put `VoltVoice-1.0.0.jar` in `plugins/`.
2. Start the server once, then edit `plugins/VoltVoice/config.yml`.
3. Open the **UDP** port from `udp.port` (default `24454`) in your hosting panel or firewall. The normal Minecraft TCP port is not enough.
4. Restart. The console prints `Voice listening on UDP ...`. In the launcher, enable **Voice Chat** under Mods and open the Voice Chat menu. "Connected" means it works.

Default `config.yml` (the important part):

```yaml
server:
  id: "my-server"            # a name for this server
  host: ""                   # public IP or domain players use, e.g. "play.example.com". Empty = the address they joined with
  port: 25565                # your normal Minecraft TCP port (information only)

udp:
  port: 24454                # PUBLIC UDP port players connect to. Open this in your host panel
  bind-address: "0.0.0.0"    # leave as is
  local-port: 0              # port really listened on; 0 = same as udp.port (differs only behind port mapping)

voice:
  range: 48                  # hearing distance in blocks
  group-also-proximity: false
  max-packet-rate: 100

groups:
  enabled: true
  max-groups: 50
  max-group-size: 32
  max-name-length: 32
```

Example for a host that maps public UDP port `30123` to the plugin's port `24454`:

```yaml
server:
  id: "survival-1"
  host: "play.example.com"
udp:
  port: 30123
  local-port: 24454
voice:
  range: 32
  group-also-proximity: true
```

Commands: `/voltvoice status` and `/voltvoice reload` (permission `voltvoice.admin`, default operators).

More: [full guide (PDF)](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/blob/arena/voice-chat-menu/docs/VOLT-Voice-Chat-Guide.pdf), [plugin README](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/tree/arena/voice-chat-menu/voice-plugin), [protocol](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/blob/arena/voice-chat-menu/docs/voice-protocol.md).

**Status:** the encryption and the connection were tested on a computer against a simulated server, and the plugin has 41 automated tests. It has **not** yet been verified with a real phone microphone or a real Paper server.

## Download

1. Open the **[Android APK workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/android-apk.yml)** in the Actions tab.
2. Open the latest successful run and choose the artifact `Volt-Launcher-…-arm64-v8a`.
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
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/Screenshot_20261130-075250192.jpg" width="95%" alt="New UI Screenshot"/>
</p>



## 🖥️ Old UI — Original VOLT Launcher and Remove

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/old%20ui.jpg" width="900" alt="Old VOLT Launcher UI">
</p>

<p align="center">
  <i>Original interface with the 24-hour lock screen and Discord restriction.</i>
</p>


## 📸 Screenshots

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-main-menu.jpg" width="100%" alt="VOLT Main Menu"/>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-settings-menu.jpg" width="100%" alt="VOLT Settings Menu"/>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-gameplay-preview.jpg" width="100%" alt="VOLT Gameplay Preview"/>
</p>

## About "Discord bypass"

"Discord bypass" does **not** mean that any Discord server, service or account system was bypassed or attacked. The original launcher required players to join a Discord server before they could continue. This edition **removes that requirement from the launcher** (the Discord buttons, the forced popups, Rich Presence and the webhook settings), so the app works without joining Discord.
