# VoltVoice V21 Advanced Clear Voice Edition (server plugin)

Voice chat for players using the VOLT launcher. Runs on Paper (Minecraft 26.3).
Protocol: [docs/voice-protocol.md](../docs/voice-protocol.md).

## Install

1. Download `VoltVoice-plugin` from the latest "voice-plugin" workflow run (Actions tab) and unzip it.
2. Put `VoltVoice-21.0.0.jar` in your server's `plugins/` folder.
3. Start the server once. It creates `plugins/VoltVoice/config.yml`.
4. **Open the UDP port 24454** in your host's panel / firewall (UDP, not TCP). This is the one thing people forget.
5. Restart. The console shows a line like
   `Voice listening on UDP 0.0.0.0:24454 (players connect to your server address:24454)`.

Players need no mod or plugin on their side beyond the VOLT launcher.

## Updating from an older VoltVoice to V21

1. Stop the server (or just replace the file and restart later; do not use `/reload`).
2. Delete the old `VoltVoice-*.jar` from `plugins/` and put `VoltVoice-21.0.0.jar` there.
3. Keep `plugins/VoltVoice/config.yml`. Old keys keep working; the new `voice.processing` block is
   optional and falls back to the defaults when missing. To tune it, copy the block from the new
   `config.yml` (or delete your old file once and let V21 write a fresh one).
4. Start the server. The UDP port and the protocol are unchanged: **no client update is needed**,
   old and new launcher builds work together.
5. Run `/voltvoice status`: it shows "Voice clean-up (V21): on" and counters of cleaned frames.

To go back to exactly the old behaviour set `voice.processing.enabled: false` (then `/voltvoice reload`).
Removing V21 is just putting the old jar back.

## What V21 does on the server

Every speaker's audio is cleaned once, separately, when it arrives, before it is relayed (so the
cost does not grow with the number of listeners). Chain per 20 ms frame: high-pass (wind, rumble),
adaptive noise floor and a soft expander (quiet noise between words is turned down, never to dead
silence), background-voice suppression (voices far below the main speaker's own level are turned
down), loudness normalisation with a soft limiter, and dropping of long pure silence (saves network).
Proximity distance, groups (full volume at any distance), mute and the voice indicator are unchanged.

The server does not run a neural denoiser (RNNoise): the VOLT client already runs RNNoise, and a
second neural pass on audio that has been compressed (ADPCM) would add CPU cost and artefacts. The
background-voice step is level based, so it is approximate: a loud person right next to the
microphone cannot be told apart from the main speaker. Nothing native is needed; the plugin has no
dependencies.

## Config walkthrough (`plugins/VoltVoice/config.yml`)

| Key | Meaning |
|---|---|
| `server.host` | Public IP or domain for voice. Leave empty to use the address players joined with. |
| `udp.port` | The PUBLIC UDP port players connect to. Open this one. Default 24454. |
| `udp.bind-address` | Leave `0.0.0.0` unless you know better. |
| `udp.local-port` | Only if your host maps a public port X to another port Y: put Y here. `0` = same as `udp.port`. |
| `voice.range` | How far (blocks) players hear each other. |
| `voice.group-also-proximity` | `true`: group members also hear nearby players. |
| `voice.max-packet-rate` | Voice packets per player per second before extras are ignored. |
| `voice.processing.enabled` | Master switch of the V21 clean-up. `false` = audio is relayed untouched (old behaviour). |
| `voice.processing.high-pass-hz` | Cuts rumble/wind below this frequency (0 = off, default 100). |
| `voice.processing.noise-gate.*` | `enabled`, `snr-db` (how far above the noise floor counts as speech, default 7), `max-reduction-db` (never turn noise down more than this, default 22), `hangover-ms` (keep the gate open after speech, default 200: protects word endings and quiet speech). |
| `voice.processing.background-voices.*` | `enabled`, `dominance-db` (voices this far below the main speaker are turned down, default 15; use 12 for stricter, 20 for whispering players). |
| `voice.processing.normalize.*` | `enabled`, `target-rms` (default 3000), `max-boost-db` (12), `max-cut-db` (6). Evens out quiet and loud speakers. |
| `voice.processing.drop-silence` | Do not send frames after long silence (less network). |
| `groups.*` | Turn groups on/off and set limits. |
| `messages.*` | The pop-up texts players see. Translate freely. |

## Commands

* `/voltvoice status` shows sessions and groups (permission `voltvoice.admin`, default: ops).
* `/voltvoice reload` re-reads the config. A change of UDP port needs a restart.

## Troubleshooting

* "UDP port 24454 is already in use": another program uses it. Change `udp.port`.
* Players join but nobody hears anything: the UDP port is not open (it must be UDP).
* The plugin only works if the client registers the `volt:voice` plugin channel (the VOLT launcher does).

## Build

```
cd voice-plugin
gradle build        # needs JDK 25; jar in build/libs/VoltVoice-21.0.0.jar
```
CI: `.github/workflows/voice-plugin.yml` (artifact `VoltVoice-plugin`).
