<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/volt/logo.png" alt="VOLT Launcher" width="560"></p>

<h1 align="center">VOLT UI Bypass Edition 2.0</h1>

<p align="center"><b>A new violet block-world interface, no Discord requirement, and in-game voice chat.</b><br>
Android ARM64 (<code>arm64-v8a</code>) · Minecraft Java 26.3 (Rust engine)</p>

<p align="center">
  <a href="https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/android-apk.yml"><b>Download the APK</b></a> ·
  <a href="#voice-chat-experimental">Voice Chat</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#credits">Credits</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/Screenshot_20261130-075250192.jpg" width="95%" alt="VOLT home screen"/>
</p>

> [!IMPORTANT]
> **Version 2.0 adds in-game voice chat, and it is experimental.** The voice client and the Paper server plugin are written and automatically tested on a computer, but they have **not been verified yet on a real phone or a real Paper server**. If voice does not work for you, see [If voice chat does not work](#if-voice-chat-does-not-work) first. Everything else in this edition is the stable launcher.

## Status

| Part | Public | What it means |
|---|:---:|---|
| **VOLT Launcher** | **Yes** | Ready to use. Play in the launcher and join other servers. Microsoft, Ely.by and Offline accounts are supported. |
| **Voice Chat mod** (and the VoltVoice plugin) | **No** | Built and tested on a computer, but **not yet proven** to work on a phone or on a real server. When it is confirmed, this cell changes to **Yes**. |

**Downloads** (see the [Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases)): the launcher APK and the VoltVoice plugin file.

## What is new in 2.0

- **In-game voice chat** with proximity voice, password groups, a voice menu, a microphone badge on screen and mute icons over other players. Needs the VoltVoice plugin on the server ([details below](#voice-chat-experimental)).
- **Persistent signing key:** from this release on, new APKs install as normal updates, without uninstalling.
- **Custom touch buttons:** add any keyboard key as an on-screen button from the Controls editor.
- **Java Edition default controls** for new profiles.

### From the earlier releases

- **New home screen:** a voxel night world with a rift gate, block-style buttons and a 3D player preview.
- **Hotbar navigation:** nine slots for moving between the launcher's pages.
- **New look:** dark surfaces with deep violet and electric purple accents.
- **Discord requirement removed:** buttons, forced popups, Rich Presence, webhook and related settings. See [About "Discord bypass"](#about-discord-bypass).
- **Accounts kept:** Microsoft, Ely.by and Offline (local).

## Screenshots

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/Screenshot_20261130-075250192.jpg" width="100%" alt="Home screen"/><br><sub><b>Home</b>: profile, Mod Forge, Wardrobe, Shader Skies and the page bar</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-main-menu.jpg" width="100%" alt="Main menu"/><br><sub><b>Main menu</b>: Singleplayer, Multiplayer and Volt Settings</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-settings-menu.jpg" width="100%" alt="Options"/><br><sub><b>Options</b>: video, controls, mods and Volt settings</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-gameplay-preview.jpg" width="100%" alt="Gameplay"/><br><sub><b>Gameplay</b> with touch controls</sub></td>
  </tr>
</table>

<details>
<summary><b>The old interface (before this edition)</b></summary>
<br>
<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/old%20ui.jpg" width="900" alt="Old VOLT Launcher UI"/></p>
<p align="center"><i>Original interface with the 24-hour lock screen and Discord restriction.</i></p>
</details>

## Voice Chat (experimental)

In-game voice chat built into the launcher, with no separate app, plus a Paper plugin for the server.

- **Proximity voice:** players hear each other by distance (default 48 blocks, set on the server).
- **Groups:** create a group, join it with a password, leave it, see its members. Group members hear each other at any distance.
- **Voice menu** in the launcher style: Settings and Group buttons, microphone and speaker toggles.
- **On-screen microphone badge:** Always, only When talking, or Hidden, in any of the four screen corners.
- **Player icons:** a red crossed microphone over muted players, a green microphone over players who are talking.
- **Key binds:** *Main Menu* and *Mic Start Shortcut* (both show "Not bound" until you set them).
- **Encrypted UDP:** ChaCha20-Poly1305, a separate key per player. Not end-to-end: the server relays and can decrypt audio.

### If voice chat does not work

Work through this list in order:

1. **Microphone permission.** In the voice menu open *Settings* and press **Microphone Permission**, or go to Android Settings, Apps, the launcher, Permissions, Microphone, and allow it.
2. **Voice Chat is on.** Mods, then Voice Chat, switched on. Join the server again after enabling it.
3. **The server has the plugin.** The VoltVoice plugin must be installed on the Paper server.
4. **The UDP port is open.** The voice menu says "Connecting..." forever when it is not. Open the UDP port from `udp.port` (default `24454`) in the hosting panel. TCP is not enough.
5. **Your mic is not muted.** A red slash on the microphone means it is off.

If it still fails, open an issue with the status line shown in the voice menu.

### Server setup (Paper 26.3)

1. Download `VoltVoice-1.0.0.jar` from the [Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases) (or from the [Voice Plugin workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/voice-plugin.yml), artifact `VoltVoice-plugin`) and put it in `plugins/`.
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

**Status:** the encryption and the connection were tested on a computer against a simulated server, and the plugin has 41 automated tests. Not yet verified with a real phone microphone or a real Paper server.

## Download

1. Open the **[Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases)** and download the launcher ZIP (`Volt-Launcher-…-arm64-v8a`). Extract it and install the APK.
2. For voice chat on a Paper server, also download the plugin file `VoltVoice-….jar` from the same page and put it in the server's `plugins` folder.
3. Newest test builds are also available from the [Android APK workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/android-apk.yml) (Actions tab, latest successful run, artifact `Volt-Launcher-…-arm64-v8a`).

**Requirements:** Android 9 or newer on a 64-bit ARM device. The app downloads the game's files from Mojang's servers.

## Current limits

- **Voice chat is experimental** and not yet verified on a physical phone or a real server (see [Voice Chat](#voice-chat-experimental)).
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

<a id="credits"></a>
## Credits

The engine and the original Android launcher are **not** our work. Full credit goes to:

| Work | Real developer |
|---|---|
| Horizon engine (Minecraft Java rewritten in Rust) | **[Ludovic Marie](https://github.com/ludovic111)** and the Horizon contributors |
| Original Volt Launcher (Android app and APK) | **[entitybrian](https://github.com/entitybrian69-bit) · [original repository](https://github.com/entitybrian69-bit/Volt-launcher)**

### Main developer of the Bypass UI Edition

**[exeHorizon423](https://github.com/exeHorizon423)**: the new interface, Discord removal and this edition.

## About "Discord bypass"

"Discord bypass" does **not** mean that any Discord server, service or account system was bypassed or attacked. The original launcher required players to join a Discord server before they could continue. This edition **removes that requirement from the launcher** (the Discord buttons, the forced popups, Rich Presence and the webhook settings), so the app works without joining Discord.

## License

The Bypass UI Edition changes are licensed under the [Apache License 2.0](LICENSE).

The Horizon engine and the original Volt Launcher code remain under the MIT License, Copyright (c) 2026 Ludovic Marie and the Horizon contributors; that notice is kept in [NOTICE](NOTICE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

This project is not affiliated with or endorsed by Mojang or Microsoft. Minecraft is a trademark of Mojang. Play with a copy of the game you own.
