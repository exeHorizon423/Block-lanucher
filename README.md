<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/volt/logo.png" alt="VOLT Launcher" width="560"></p>

<h1 align="center">⚡ VOLT UI Bypass Edition 2.0</h1>

<p align="center"><b>A violet block-world launcher for Minecraft rust on Android, with built-in voice chat.</b></p>

<p align="center">
  <img src="https://img.shields.io/badge/Android-ARM64-7c3aed?style=for-the-badge&labelColor=0d0d12&logo=android&logoColor=white" alt="Android ARM64">
  <img src="https://img.shields.io/badge/Minecraft%20Java-26.3-5b21b6?style=for-the-badge&labelColor=0d0d12" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Launcher-Public-16a34a?style=for-the-badge&labelColor=0d0d12" alt="Launcher public">
  <img src="https://img.shields.io/badge/Voice%20Chat-Experimental-f59e0b?style=for-the-badge&labelColor=0d0d12" alt="Voice chat experimental">
</p>

<p align="center">
  <a href="https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases"><b>⬇️ Download</b></a> ·
  <a href="#-testing-status">🧪 Testing status</a> ·
  <a href="#-screenshots">📸 Screenshots</a> ·
  <a href="#-credits">🙌 Credits</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-01-home-screen.jpg" width="95%" alt="VOLT home screen"/>
</p>

> [!IMPORTANT]
> 🧪 **Version 2.0 adds built-in voice chat, and it is experimental.** It has been tested on **one phone only** (the developer's own). It has **not** been tested between two phones yet, so do not assume that voice audio reaches other players. See [Testing status](#-testing-status).

## 📊 Status

| Part | Public | What it means |
|---|:---:|---|
| 🚀 **VOLT Launcher** | ✅ **Yes** | Ready to use. Play in the launcher and join other servers. Microsoft, Ely.by and Offline accounts are supported. |
| 🎙️ **Voice Chat** (built-in client and the VoltVoice server plugin) | 🧪 **Not yet** | Built and shown working on one phone's menus, but **not yet proven between two phones**. When it is confirmed, this cell changes to ✅ **Yes**. |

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

### 🎨 The launcher

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-01-home-screen.jpg" width="100%" alt="Home screen"/><br><sub><b>🏠 Home</b>: profile, Mod Forge, Wardrobe, Shader Skies and the page bar</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-02-main-menu.jpg" width="100%" alt="Main menu"/><br><sub><b>🎮 Main menu</b>: Singleplayer, Multiplayer and Volt Settings</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-03-options-menu.jpg" width="100%" alt="Options"/><br><sub><b>⚙️ Options</b>: video, controls, mods and Volt settings</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-04-gameplay-touch-controls.jpg" width="100%" alt="Gameplay"/><br><sub><b>🕹️ Gameplay</b> with touch controls</sub></td>
  </tr>
</table>

<details>
<summary><b>🕰️ The old interface (before this edition)</b></summary>
<br>
<p align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/launcher-05-old-interface.jpg" width="900" alt="Old VOLT Launcher UI"/></p>
<p align="center"><i>Original interface with the 24-hour lock screen and Discord restriction.</i></p>
</details>

### 🎙️ New voice chat design (preview illustrations)

> ℹ️ These four pictures are **preview illustrations** drawn from the launcher's real icon bitmaps to show the new black-and-white design. They are **not phone screenshots**. The build with this design is in the latest test APK.

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/previews/voice-ui-01-main-menu.png" width="100%" alt="New voice menu"/><br><sub><b>Menu</b>: small translucent black panel, white icons, Customize Position button</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/previews/voice-ui-02-group.png" width="100%" alt="Group with player heads"/><br><sub><b>Group</b>: members with their heads, icon bar, Leave Group</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/previews/voice-ui-03-customize-position.png" width="100%" alt="Customize Position"/><br><sub><b>Customize Position</b>: drag the heads and the mic badge anywhere; microphone on and muted look different</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/docs/previews/voice-ui-04-name-tag-icons.png" width="100%" alt="Name tag icons"/><br><sub><b>Name tags</b>: speaker icon while someone talks, crossed microphone when muted</sub></td>
  </tr>
</table>

### 🎙️ Voice chat on a real phone (previous design)

<table>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/voice-chat-01-main-menu.jpg" width="100%" alt="Voice Chat main menu"/><br><sub><b>Main menu</b>: Settings, Group and quick buttons (captured before joining a server, so it says Not connected)</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/voice-chat-02-settings.jpg" width="100%" alt="Voice Chat settings"/><br><sub><b>Settings</b>: microphone, sound, volumes, icon mode, corner and microphone permission</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/voice-chat-03-groups.jpg" width="100%" alt="Voice Chat groups"/><br><sub><b>Groups</b>: Create Group, Join Group and the list of groups on the server</sub></td>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/voice-chat-04-in-game-microphone-on.jpg" width="100%" alt="Microphone on"/><br><sub><b>In game</b>: green microphone icon = microphone on</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="https://raw.githubusercontent.com/exeHorizon423/volt-launcher-ui-bypass-edition/main/voice-chat-05-in-game-microphone-muted.jpg" width="100%" alt="Microphone muted"/><br><sub><b>In game</b>: red crossed microphone icon = microphone muted</sub></td>
    <td></td>
  </tr>
</table>

<a id="-testing-status"></a>
## 🧪 Testing status

> ⚠️ **Tested on the developer's own phone only.**
>
> The voice chat screenshots above were taken on a single phone. Voice chat has **not** yet been tested between **two phones**, so please do **not** assume that:
>
> - the UDP voice connection carries audio to other players,
> - other players can hear you, or that you can hear them,
> - groups work between two real players.
>
> A "Connected" line in the menu only shows what that one phone reports. It does **not** prove that voice is flowing between players.
>
> **A two-phone test is planned for tomorrow.** There is no guarantee it will happen exactly tomorrow. Until that test is done and the result is written here, please treat voice chat as **experimental and unproven**.

## ⬇️ Download

Get the launcher from the **[Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases)**. Releases hold the launcher ZIP (with the APK inside) and the `VoltVoice` server plugin.

<a id="-credits"></a>
## 🙌 Credits

<div align="center">

### 👑 MAIN DEVELOPER

# ⚡ exeHorizon423 ⚡

**Creator and lead developer of the VOLT UI Bypass Edition**

The new interface · the Discord requirement removal · built-in voice chat and the VoltVoice plugin · the signed Android build · this edition as a whole

[**github.com/exeHorizon423**](https://github.com/exeHorizon423)

</div>

---

### 🤝 Built on the work of others

The engine, the original launcher and the touch controls are **not** our work. Full credit and thanks to:

| Developer | What they made | License |
|---|---|---|
| [Ludovic Marie](https://github.com/ludovic111) and the Horizon contributors | Horizon engine (Minecraft Java rewritten in Rust) | MIT |
| [entitybrian](https://github.com/entitybrian69-bit) | Original Volt Launcher (Android app and APK), [original repository](https://github.com/entitybrian69-bit/Volt-launcher) | see the original repository |
| [PojavLauncher Team](https://github.com/PojavLauncherTeam/PojavLauncher) | Touch controls: our control layouts follow the PojavLauncher format, and layout files from PojavLauncher, Amethyst, MojoLauncher and Zalith can be imported | LGPL-3.0 (PojavLauncher) |

Each project remains the property of its authors and keeps its own license. Their copyright and license notices are kept in [NOTICE](NOTICE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). This edition is not affiliated with or endorsed by the PojavLauncher Team, Mojang or Microsoft.

## 💬 About "Discord bypass"

"Discord bypass" does **not** mean that any Discord server, service or account system was bypassed or attacked. The original launcher required players to join a Discord server before they could continue. This edition **removes that requirement from the launcher** (the Discord buttons, the forced popups, Rich Presence and the webhook settings), so the app works without joining Discord.

## 📄 License

The Bypass UI Edition changes are licensed under the [Apache License 2.0](LICENSE).

The Horizon engine and the original Volt Launcher code remain under the MIT License, Copyright (c) 2026 Ludovic Marie and the Horizon contributors; that notice is kept in [NOTICE](NOTICE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

This project is not affiliated with or endorsed by Mojang or Microsoft. Minecraft is a trademark of Mojang. Play with a copy of the game you own.

---

**Singleplayer notworking mod**

**server working mod**

> [!NOTE]
> 📦 **Notice:** a **new release is now available** on the [Releases page](https://github.com/exeHorizon423/volt-launcher-ui-bypass-edition/releases). Please download the newest one, and **do not get confused by the names of older releases**, which may look similar.
>
> 🧪 Voice chat is **still experimental**. It has been tested on one phone so far. After a test between **two phones**, the final working files will be uploaded here.
>
> 🙏 **Thanks for watching!**
