//! Voice chat on the game thread: the `volt:voice` channel, the settings
//! hand-off to `horizon_client::voice`, and the microphone badges.

use super::*;
use horizon_client::voice::{VoiceSettingsView, register_payload};
use horizon_client::voice_icons::{self, VoiceIcon};
use horizon_protocol::packets::play::Serverbound as S;

impl Game<'_> {
    /// The host part of the address the player joined with.
    pub(super) fn voice_server_host(&self) -> String {
        let addr = self.server_address().unwrap_or("");
        if let Some(rest) = addr.strip_prefix('[') {
            return rest.split(']').next().unwrap_or("").to_owned();
        }
        addr.rsplit_once(':')
            .map_or(addr, |(host, _)| host)
            .to_owned()
    }

    pub(super) fn tick_voice(&mut self) {
        let v = &self.settings.extras.voice;
        let external = self.server_address().is_some();
        let joined = self.remote.as_ref().is_some_and(|r| r.joined);
        let view = VoiceSettingsView {
            enabled: v.enabled,
            mic: v.mic,
            sound: v.sound,
            mic_volume: v.mic_volume,
            speaker_volume: v.speaker_volume,
            threshold: v.mic_threshold,
            // Only group members are trimmed; proximity speakers play as is.
            peer_gain: self
                .voice
                .view
                .group
                .as_ref()
                .map(|g| {
                    g.members
                        .iter()
                        .map(|(u, _)| (*u, v.peer_gain(*u)))
                        .filter(|(_, gain)| (*gain - 1.0).abs() > f32::EPSILON)
                        .collect()
                })
                .unwrap_or_default(),
        };
        let enabled = v.enabled;
        // The server delivers `volt:voice` only to clients that list it.
        if enabled && external && joined && self.voice.needs_register() {
            self.send(S::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: "minecraft:register".into(),
                    data: register_payload(),
                },
            ));
        }
        self.voice.tick(&view);
        for data in self.voice.take_outgoing() {
            self.send(S::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: horizon_client::voice::CHANNEL.into(),
                    data,
                },
            ));
        }
        self.ui.options.voice_view = self.voice.view.clone();
        // Skins for the heads of the group's members.
        let members: Vec<u128> = self
            .voice
            .view
            .group
            .as_ref()
            .map(|g| g.members.iter().map(|(u, _)| *u).collect())
            .unwrap_or_default();
        if !members.is_empty() {
            self.update_remote_skins();
            let skins = members
                .into_iter()
                .map(|u| {
                    let skin = self
                        .remote_skin_of(u)
                        .unwrap_or_else(|| horizon_client::tab_list::default_skin(u).to_owned());
                    (u, skin)
                })
                .collect();
            self.ui.options.voice_skins = skins;
        }
    }

    /// The heads of the voice group's members down the left edge, as in
    /// Simple Voice Chat: a mint outline while a member talks, coral when
    /// muted.
    fn draw_voice_group_heads(&self, batch: &mut HudBatch) {
        let Some(group) = self.voice.view.group.as_ref() else {
            return;
        };
        let atlas = &self.gui.atlas;
        let (x, mut y) = match self.settings.extras.voice.heads_pos {
            Some((fx, fy)) => horizon_client::voice_icons::heads_origin(
                fx,
                fy,
                batch.width,
                batch.height,
                group.members.len().min(8),
            ),
            None => (4.0, 44.0),
        };
        for (uuid, _) in group.members.iter().take(8) {
            let skin = self
                .ui
                .options
                .voice_skins
                .get(uuid)
                .cloned()
                .unwrap_or_else(|| horizon_client::tab_list::default_skin(*uuid).to_owned());
            let talking = self.voice.is_talking(*uuid) || self.voice.self_talking();
            let muted = self
                .voice
                .flags_of(*uuid)
                .is_some_and(horizon_client::voice::VoiceClient::is_muted);
            let edge = if talking && !muted {
                Some(voice_icons::GREEN)
            } else if muted {
                Some(voice_icons::RED)
            } else {
                None
            };
            batch.fill(
                atlas,
                x - 2.0,
                y - 2.0,
                20.0,
                20.0,
                horizon_client::hud::rgba(0, 0, 0, 140),
            );
            if let Some(c) = edge {
                batch.fill(atlas, x - 2.0, y - 2.0, 20.0, 1.0, c);
                batch.fill(atlas, x - 2.0, y + 17.0, 20.0, 1.0, c);
                batch.fill(atlas, x - 2.0, y - 2.0, 1.0, 20.0, c);
                batch.fill(atlas, x + 17.0, y - 2.0, 1.0, 20.0, c);
            }
            let mut face = Vec::new();
            horizon_client::tab_list::face(
                &mut face,
                &skin,
                x as i32,
                y as i32,
                16,
                true,
                false,
                u32::MAX,
            );
            horizon_client::hud_layout::paint(batch, atlas, &face);
            y += 22.0;
        }
    }

    /// Draws the player's own badge is done in `draw_extras`; this draws the
    /// icons over other players' heads: red slash when muted, green while
    /// they talk.
    pub(super) fn draw_voice_player_icons(&self, batch: &mut HudBatch) {
        let v = &self.settings.extras.voice;
        let Some(remote) = self.remote.as_ref() else {
            return;
        };
        if v.enabled && self.title.is_none() {
            self.draw_voice_group_heads(batch);
        }
        if !v.enabled || self.title.is_some() || !self.voice.connected() {
            return;
        }
        let Some((cam, yaw, pitch, fov)) = self.locator_camera else {
            return;
        };
        for mob in &self.mobs {
            let Some(&uuid) = remote.level_players.get(&(mob.id as i32)) else {
                continue;
            };
            if mob.death_time > 0 || mob.is_invisible() {
                continue;
            }
            let talking = self.voice.is_talking(uuid);
            let muted = self
                .voice
                .flags_of(uuid)
                .is_some_and(horizon_client::voice::VoiceClient::is_muted);
            let in_group = self
                .voice
                .view
                .group
                .as_ref()
                .is_some_and(|g| g.members.iter().any(|(u, _)| *u == uuid));
            if !talking && !muted && !in_group {
                continue;
            }
            let p = horizon_client::volt_features::project_waypoint(
                cam,
                yaw,
                pitch,
                fov,
                batch.width,
                batch.height,
                [mob.position.x, mob.position.y + 2.7, mob.position.z],
            );
            if !p.in_front || !p.on_screen || p.distance > 48.0 || p.distance < 0.5 {
                continue;
            }
            let mut icons: Vec<(VoiceIcon, u32, bool)> = Vec::new();
            if muted {
                icons.push((VoiceIcon::Mic, voice_icons::MIC_OFF, true));
            } else if talking {
                icons.push((VoiceIcon::Speaker, voice_icons::MIC_ON, false));
            }
            if in_group {
                icons.push((VoiceIcon::Group, voice_icons::LIGHT, false));
            }
            self.draw_name_icons(batch, p.screen_x, p.screen_y, icons);
        }
        // Your own name tag, when the camera shows you (F5 / third person):
        // the same mic you see in the corner, red when silent or muted, green
        // while you talk.
        if !self.camera_type.first_person()
            && let Some(me) = self.player.as_ref()
        {
            let p = horizon_client::volt_features::project_waypoint(
                cam,
                yaw,
                pitch,
                fov,
                batch.width,
                batch.height,
                [me.position.x, me.position.y + 2.7, me.position.z],
            );
            if p.in_front && p.on_screen && p.distance >= 0.5 {
                let muted = !v.mic;
                let talking = !muted && self.voice.self_talking();
                let icon = if talking {
                    (VoiceIcon::Mic, voice_icons::MIC_ON, false)
                } else {
                    (VoiceIcon::Mic, voice_icons::MIC_OFF, muted)
                };
                self.draw_name_icons(batch, p.screen_x, p.screen_y, vec![icon]);
            }
        }
    }

    /// Tiny, like Simple Voice Chat's: 8 px icons on a thin plate, centred
    /// just above a name tag so names and gameplay stay clear.
    fn draw_name_icons(
        &self,
        batch: &mut HudBatch,
        screen_x: f32,
        screen_y: f32,
        icons: Vec<(VoiceIcon, u32, bool)>,
    ) {
        const ICON: f32 = 8.0;
        const STEP: f32 = 9.0;
        let width = icons.len() as f32 * STEP + 1.0;
        let x = (screen_x - width / 2.0).round();
        let y = (screen_y - 14.0).round();
        batch.fill(
            &self.gui.atlas,
            x,
            y - 1.0,
            width,
            ICON + 2.0,
            horizon_client::hud::rgba(0, 0, 0, 110),
        );
        for (n, (glyph, col, off)) in icons.into_iter().enumerate() {
            let ix = x + 1.0 + n as f32 * STEP;
            voice_icons::draw(batch, &self.gui.atlas, glyph, ix, y, 0.5, col, off);
        }
    }
}
