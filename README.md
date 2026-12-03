<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/volt/logo.png" alt="VOLT Launcher" width="560"></p>

<h1 align="center">⚡ VOLT UI Bypass Edition 2.0</h1>

<p align="center"><b>A violet block-world launcher for Minecraft Java on Android, with built-in voice chat.</b></p>

<p align="center">
  <img src="https://img.shields.io/badge/Android-ARM64-7c3aed?style=for-the-badge&logo=android&logoColor=white" alt="Android ARM64">
  <img src="https://img.shields.io/badge/Minecraft%20Java-26.3-5b21b6?style=for-the-badge" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Launcher-Public-16a34a?style=for-the-badge" alt="Launcher public">
  <img src="https://img.shields.io/badge/Voice%20Chat-Experimental-f59e0b?style=for-the-badge" alt="Voice chat experimental">
</p>

<p align="center">
  <a href="https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases"><b>⬇️ Download</b></a> ·
  <a href="#-voice-chat-built-in-experimental">🎙️ Voice Chat</a> ·
  <a href="#-screenshots">📸 Screenshots</a> ·
  <a href="#-credits">🙌 Credits</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/Screenshot_20261130-075250192.jpg" width="95%" alt="VOLT home screen"/>
</p>

> [!IMPORTANT]
> 🧪 **Version 2.0 adds built-in voice chat, and it is experimental.** It is written and tested on a computer, but it has **not yet been proven on a real phone or a real Paper server**. If it does not work for you, see [Voice chat does not work?](#-voice-chat-does-not-work) first. The rest of the launcher is ready to use.

## 📊 Status

| Part | Public | What it means |
|---|:---:|---|
| 🚀 **VOLT Launcher** | ✅ **Yes** | Ready to use. Play in the launcher and join other servers. Microsoft, Ely.by and Offline accounts are supported. |
| 🎙️ **Voice Chat** (built-in client and the VoltVoice server plugin) | 🧪 **Not yet** | Built, but **not yet proven** to work on a phone or on a real server. When it is confirmed, this cell changes to ✅ **Yes**. |

## ✨ What is new in 2.0

- 🎙️ **Built-in voice chat:** proximity voice, password groups, a voice menu, a microphone badge on screen and mute icons over other players. **Nothing extra to download on the phone.**
- 🔑 **Persistent signing key:** new APKs install as normal updates, without uninstalling.
- ⌨️ **Custom touch buttons:** add any keyboard key as an on-screen button from the Controls editor.
- 🎮 **Java Edition default controls** for new profiles.

### 🕰️ From the earlier releases

- 🌌 **New home screen:** a voxel night world with a rift gate, block-style buttons and a 3D player preview.
- 🧭 **Hotbar navigation:** nine slots for moving between the launcher's pages.
- 🎨 **New look:** dark surfaces with deep violet and electric purple accents.
- 🚫 **Discord requirement removed:** buttons, forced popups, Rich Presence, webhook and related settings. See [About "Discord bypass"](#-about-discord-bypass).
- 👤 **Accounts kept:** Microsoft, Ely.by and Offline (local).

## 📸 Screenshots

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/Screenshot_20261130-075250192.jpg" width="100%" alt="Home screen"/><br><sub><b>🏠 Home</b>: profile, Mod Forge, Wardrobe, Shader Skies and the page bar</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-main-menu.jpg" width="100%" alt="Main menu"/><br><sub><b>🎮 Main menu</b>: Singleplayer, Multiplayer and Volt Settings</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-settings-menu.jpg" width="100%" alt="Options"/><br><sub><b>⚙️ Options</b>: video, controls, mods and Volt settings</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/volt-gameplay-preview.jpg" width="100%" alt="Gameplay"/><br><sub><b>🕹️ Gameplay</b> with touch controls</sub></td>
  </tr>
</table>

<details>
<summary><b>🕰️ The old interface (before this edition)</b></summary>
<br>
<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/old%20ui.jpg" width="900" alt="Old VOLT Launcher UI"/></p>
<p align="center"><i>Original interface with the 24-hour lock screen and Discord restriction.</i></p>
</details>

## ⬇️ Download and install

Get everything from the **[Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases)**.

| File | For | Size |
|---|---|---|
| 📦 `Volt-Launcher-…-arm64-v8a.zip` | Your phone: the launcher | about 38 MB |
| 🧩 `VoltVoice-….jar` | The Paper server owner: the voice plugin | under 100 KB |

### 📦 Why a ZIP and not a direct APK?

The launcher is built by GitHub Actions, and GitHub always packages build results as a ZIP. The ZIP contains:

| File inside the ZIP | What it is |
|---|---|
| 📱 `…apk` | The launcher app itself. This is the only file you install. |
| 🔐 `SHA256SUMS.txt` | A checksum so you can check that the APK was not damaged or changed. You can ignore it if you do not need it. |

**To install:** download the ZIP, **extract it** (a file manager or ZIP app), open the `.apk` and install it. You cannot install the ZIP directly. Allow "Install unknown apps" for your file manager or browser if Android asks.

### ⚠️ Mobile data warning

> **The APK is small (about 38 MB), but the first launch downloads the real Minecraft game, roughly 500 MB, from Mojang's servers.**
> This can use up your mobile data. **Use Wi-Fi the first time**, and make sure you have free storage.
> After that first download the game files stay on the phone, and updating the launcher does not download Minecraft again (as long as you update over the existing app).

**Requirements:** Android 9 or newer on a 64-bit ARM device.

## 🎙️ Voice chat (built-in, experimental)

Voice chat is **built into the launcher**: there is **no separate app or mod to download** on the phone. Only the **server** needs a small plugin (VoltVoice, for Paper 26.3).

| Feature | |
|---|---|
| 📍 **Proximity voice** | Players hear each other by distance (default 48 blocks, set on the server). Louder when close, silent when far. |
| 👥 **Groups** | Create a group, join it with a password, leave it, see its members. Group members hear each other at any distance. |
| 🎛️ **Voice menu** | Settings and Group buttons, microphone and speaker toggles, in the launcher style. |
| 🔴 **On-screen microphone badge** | Always, only when talking, or hidden. Put it in any of the four screen corners. |
| 🔒 **Encrypted** | ChaCha20-Poly1305, a separate key per player. Not end-to-end: the server relays the audio and could decrypt it. |
| ⌨️ **Key binds** | *Main Menu* and *Mic Start Shortcut*. Both show "Not bound" until you set them. |

### 🏷️ Icons

| Icon | Meaning |
|---|---|
| 🎤 green microphone over a player | That player is talking |
| 🔇 red crossed-out microphone over a player | That player is muted |
| 🎤 badge on your own screen | Your microphone state (red slash = off) |

### 👥 Example: talk to your friends in a group

1. Open the **Voice Chat menu** (the *Main Menu* key you bound, or the Voice Chat entry in the options).
2. Press **Group**.
3. Type a group name, for example `Red Team`. Press **Password**, type `1234`, then press **Create Group**. 🎉
4. Your friend opens **Group**, taps `Red Team` in the list (press **Refresh** if it is missing), types the password `1234` and presses **Join Group**.
5. You now hear each other at any distance. Press **Leave Group** to go back to nearby voice.

## 🖥️ Server setup (Paper 26.3)

1. 🧩 Download `VoltVoice-….jar` from the [Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases) and put it in the server's `plugins` folder.
2. ▶️ Start the server once. `plugins/VoltVoice/config.yml` is created. Edit it (see below).
3. 🌐 **Open the UDP port** (default `24454`) in your hosting panel and in the firewall.
4. 🔁 Restart. The console shows `Voice listening on UDP ...`.
5. 📱 In the launcher turn on **Voice Chat** under Mods, join the server and open the Voice Chat menu. **"Connected"** means it works.

### 🔌 UDP port vs TCP port

| | TCP port | UDP port |
|---|---|---|
| Used for | Joining the server, chat, the game itself | Voice only |
| Default here | `25565` (your normal Minecraft port) | `24454` (the voice port) |
| Why | Reliable: nothing is lost, but slower | Fast, ideal for live voice: a lost packet is simply skipped |
| Open it in the panel | Already open (players can join) | **You must open this one too, as UDP** |

Opening `25565` is **not enough**. The voice port is a separate **UDP** port. If it is closed, the voice menu stays on "Connecting...".

### 🧱 Firewall examples

Replace `24454` with your `udp.port`. Many hosting panels have a "Network" or "Allocations" page where you add a **UDP** port instead.

```bash
# Ubuntu / Debian (ufw)
sudo ufw allow 24454/udp

# CentOS / Rocky / Fedora (firewalld)
sudo firewall-cmd --permanent --add-port=24454/udp && sudo firewall-cmd --reload

# iptables
sudo iptables -A INPUT -p udp --dport 24454 -j ACCEPT
```

Cloud providers (AWS, Oracle, Google, Azure) also need a **UDP rule in their security group or network firewall**, in addition to the one on the machine. Home routers need a **UDP port forward** to the server.

### ⚙️ Default `config.yml` (the important part)

```yaml
server:
  id: "my-server"            # a name for this server
  host: ""                   # public IP or domain players use, e.g. "play.example.com". Empty = the address they joined with
  port: 25565                # your normal Minecraft TCP port (information only)

udp:
  port: 24454                # PUBLIC UDP port players connect to. Open this one in your host panel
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

Example for a host that maps the public UDP port `30123` to the plugin's port `24454`:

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

🛠️ Commands: `/voltvoice status` and `/voltvoice reload` (permission `voltvoice.admin`, default operators).
📚 More: [full guide (PDF)](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/blob/arena/voice-chat-menu/docs/VOLT-Voice-Chat-Guide.pdf) · [plugin README](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/tree/arena/voice-chat-menu/voice-plugin) · [protocol](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/blob/arena/voice-chat-menu/docs/voice-protocol.md).

### 📸 Voice chat on a real phone

Screenshots taken on an Android phone while connected to a server with the plugin. The menu shows **Connected**, the groups page opens, and the on-screen microphone icon follows the mute state.

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/arena/voice-chat-menu/docs/screenshots/voice-menu-main.jpg" width="100%" alt="Voice Chat main menu"/><br><sub><b>Main menu</b>: Settings, Group, quick mic / sound / icon buttons</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/arena/voice-chat-menu/docs/screenshots/voice-menu-settings.jpg" width="100%" alt="Voice Chat settings"/><br><sub><b>Settings</b>: microphone, sound, volumes, icon mode and corner, microphone permission</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/arena/voice-chat-menu/docs/screenshots/voice-menu-groups.jpg" width="100%" alt="Voice Chat groups"/><br><sub><b>Groups</b>: Create Group, Join Group and the list of groups on the server</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/arena/voice-chat-menu/docs/screenshots/voice-ingame-mic-on.jpg" width="100%" alt="Microphone on"/><br><sub><b>In game</b>: green microphone icon = microphone on</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/arena/voice-chat-menu/docs/screenshots/voice-ingame-mic-muted.jpg" width="100%" alt="Microphone muted"/><br><sub><b>In game</b>: red crossed microphone icon = microphone muted</sub></td>
    <td></td>
  </tr>
</table>

### 🧪 Honest status

The encryption and the connection were tested on a computer against a simulated server, and the plugin has 41 automated tests. It has **not yet been verified with a real phone microphone or a real Paper server**, so expect the first real use to turn up problems.

## 🛟 Voice chat does not work?

Go through this list in order:

1. 🎤 **Microphone permission.** In the voice menu open *Settings* and press **Microphone Permission**, or go to Android Settings, Apps, the launcher, Permissions, Microphone, and allow it.
2. 🔛 **Voice Chat is on.** Mods, then Voice Chat, switched on. Join the server again after enabling it.
3. 🧩 **The plugin is on the server** (Paper 26.3).
4. 🌐 **The UDP port is open.** "Connecting..." forever almost always means the UDP port is closed. Check the hosting panel and the firewall. TCP is not enough.
5. 🔇 **Your mic is not muted.** A red slash on the microphone means it is off.

Still stuck? Open an issue and include the status line shown in the voice menu.

## 🚧 Current limits

- 🧪 **Voice chat is experimental** and not yet verified on a physical phone or a real server.
- 🧱 This is a **test build** (`fast` profile, app id `ae.net.Voltlauncher.debug`). It installs beside the stable app.
- 📦 The extra registry mods that the original release builds bundle are **not included**, because their source was unavailable.
- 🔗 The in-app updater and project links point to `exeHorizon423/Volt-launcher`, not to this repository.

## 🔧 Build

Run the **[Android APK workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/android-apk.yml)** from the Actions tab with:

| Input | Value |
|---|---|
| `abis` | `arm64-v8a` |
| `profile` | `fast` |
| `publish` | `On` |

The voice plugin is built by the **[Voice Plugin workflow](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/actions/workflows/voice-plugin.yml)** (artifact `VoltVoice-plugin`).

<a id="-credits"></a>
## 🙌 Credits

The engine and the original Android launcher are **not** our work. Full credit goes to:

| Work | Real developer |
|---|---|
| Horizon engine (Minecraft Java rewritten in Rust) | [Ludovic Marie](https://github.com/ludovic111) and the Horizon contributors |
| Original Volt Launcher (Android app and APK) | [entitybrian](https://github.com/entitybrian69-bit) · [original repository](https://github.com/entitybrian69-bit/Volt-launcher) |

### 👨‍💻 Main developer of the Bypass UI Edition

**[exeHorizon423](https://github.com/exeHorizon423)**: the new interface, Discord removal and this edition.

## 💬 About "Discord bypass"

"Discord bypass" does **not** mean that any Discord server, service or account system was bypassed or attacked. The original launcher required players to join a Discord server before they could continue. This edition **removes that requirement from the launcher** (the Discord buttons, the forced popups, Rich Presence and the webhook settings), so the app works without joining Discord.

## 📄 License

The Bypass UI Edition changes are licensed under the [Apache License 2.0](LICENSE).

The Horizon engine and the original Volt Launcher code remain under the MIT License, Copyright (c) 2026 Ludovic Marie and the Horizon contributors; that notice is kept in [NOTICE](NOTICE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

This project is not affiliated with or endorsed by Mojang or Microsoft. Minecraft is a trademark of Mojang. Play with a copy of the game you own.

---

## ✅ Real output from a real host

The server plugin was started on a real Paper host. This is the exact console line it printed:

```
[04:18:54 INFO]: VoltVoice: 0 sessions (0 connected), 0 groups. UDP 0.0.0.0:10410 (public port 10410).
```

The plugin started correctly and is listening on UDP port `10410`. Nobody had joined with the voice client at that moment, so it shows `0 sessions`.

Check it yourself any time with `voltvoice status` in the console (or `/voltvoice status` as an OP).

> ⚠️ The server plugin is tested on a real host. The client (phone) side is still being tested.

### 🧩 The config used on that host

The host gave us a normal TCP port for Minecraft and one extra port for voice, so `config.yml` was set up like this:

```yaml
server:
  id: "my-server"
  host: "play.example.com"   # your public IP or domain; empty = the address players joined with
  port: 10282                # the normal Minecraft (TCP) port from the host panel

udp:
  port: 10410                # the extra port from the host panel, used only for voice (UDP)
  bind-address: "0.0.0.0"
  local-port: 0              # 0 = same as udp.port

voice:
  range: 48
  group-also-proximity: false
  max-packet-rate: 100

groups:
  enabled: true
  max-groups: 50
  max-group-size: 32
  max-name-length: 32
```

### 🔥 UDP port and firewall

Voice chat does **not** use the normal Minecraft port. It needs its own **UDP** port.

- **Hosting panel:** add or use an extra port, make sure it is UDP, and put that number in `udp.port`.
- **Your own PC or VPS:** open the same port for **UDP**, not only TCP (Linux: `sudo ufw allow 10410/udp`; Windows: an inbound UDP rule; router: forward the UDP port).
- **Not working?** Run `voltvoice status`. A player who is online but shows `(0 connected)` almost always means the UDP port is blocked.
