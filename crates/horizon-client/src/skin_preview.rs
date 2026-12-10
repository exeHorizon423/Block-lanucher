use crate::{hud::Rect as AtlasRect, ui_theme::Ui};
use glam::{Mat3, Quat, Vec3};

#[derive(Clone)]
pub struct SkinPreviewTexture {
    pub hash: u64,
    pub rgba: Vec<u8>,
    pub slim: bool,
}

#[derive(Clone)]
pub struct CapePreviewTexture {
    pub hash: u64,
    pub rgba: Vec<u8>,
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Pass as the default uuid to show Steve (classic arms) or Alex (slim arms)
/// for an account that has no skin of its own.
pub const DEFAULT_STEVE: u128 = u128::MAX;
pub const DEFAULT_ALEX: u128 = u128::MAX - 1;

/// Renders an interactive, depth-tested 3D Minecraft player model (with Classic 4px
/// or Slim 3px arms, outer 2nd skin layer, directional lighting, and 3D cape)
/// inside `bounds`.
#[allow(clippy::too_many_arguments)]
pub fn draw_player_3d(
    ui: &mut Ui<'_>,
    bounds: [f32; 4],
    yaw_deg: f32,
    pitch_deg: f32,
    idle_phase: f32,
    spin_vel: f32,
    skin_slot: usize,
    cape_slot: usize,
    skin: Option<&SkinPreviewTexture>,
    cape: Option<&CapePreviewTexture>,
    default_uuid: u128,
) {
    let [bx, by, bw, bh] = bounds;
    if bw < 24.0 || bh < 24.0 {
        return;
    }

    let (skin_uv, slim) = if let Some(s) = skin
        && s.rgba.len() == 64 * 64 * 4
        && let Some(r) = ui.dynamic_rgba(skin_slot, s.hash, 64, 64, &s.rgba)
    {
        (r, s.slim)
    } else {
        let sprite_name = match default_uuid {
            DEFAULT_STEVE => "entity/player/wide/steve",
            DEFAULT_ALEX => "entity/player/slim/alex",
            other => crate::tab_list::default_skin(other),
        };
        let fallback = ui
            .atlas_ref()
            .sprites
            .get(sprite_name)
            .or_else(|| ui.atlas_ref().sprites.get("entity/player/wide/steve"))
            .copied();
        let Some(r) = fallback else {
            return;
        };
        (r, sprite_name.contains("/slim/"))
    };

    let cape_uv = cape.and_then(|c| {
        if c.rgba.len() == 64 * 64 * 4 {
            ui.dynamic_rgba(cape_slot, c.hash, 64, 64, &c.rgba)
        } else {
            None
        }
    });

    // Character stands 32 model units tall (y = 0 at feet, y = 32 at top of head; center y = 16).
    let unit = (bh / 42.0).min(bw / 24.0);
    // Animations fade out while the model is being spun by hand.
    let gate = (1.0 - spin_vel.abs() / 40.0).clamp(0.0, 1.0);
    let pose = Pose::at(idle_phase, gate);
    let cx = ui.to_batch(bx + bw * 0.5);
    let scale = ui.to_batch(unit);
    let cy = ui.to_batch(by + bh * 0.58) - scale * pose.lift;

    let clip = [
        ui.to_batch(bx),
        ui.to_batch(by),
        ui.to_batch(bx + bw),
        ui.to_batch(by + bh),
    ];

    // Model space: -X = character right (viewer left at yaw=0), +X = character left,
    // +Y = up, +Z = character front (toward viewer at yaw=0), -Z = character back.
    let root_rot = Mat3::from_rotation_x(pitch_deg.clamp(-32.0, 32.0).to_radians())
        * Mat3::from_rotation_y(yaw_deg.to_radians() + pose.body_yaw);
    // A flip tumbles the whole body about its centre, before the view tilts.
    let root_rot = root_rot * Mat3::from_rotation_x(-pose.body_pitch);

    let breathe = (idle_phase * 1.7).sin();

    let batch = ui.batch_mut();
    let start = batch.vertices.len();

    let ctx = DrawCtx {
        cx,
        cy,
        scale,
        root_rot,
    };

    // Head + Hat (pivot at neck y = 24)
    let head_rot = Mat3::from_rotation_y(pose.head_yaw) * Mat3::from_rotation_x(pose.head_pitch);
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(0.0, 24.0, 0.0),
        head_rot,
        Vec3::new(0.0, 4.0, 0.0),
        [8.0, 8.0, 8.0],
        0.0,
        [0, 0],
        [8, 8, 8],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(0.0, 24.0, 0.0),
        head_rot,
        Vec3::new(0.0, 4.0, 0.0),
        [8.0, 8.0, 8.0],
        0.5,
        [32, 0],
        [8, 8, 8],
    );

    // Torso + Jacket
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(0.0, 24.0, 0.0),
        Mat3::IDENTITY,
        Vec3::new(0.0, -6.0, 0.0),
        [8.0, 12.0, 4.0],
        0.0,
        [16, 16],
        [8, 12, 4],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(0.0, 24.0, 0.0),
        Mat3::IDENTITY,
        Vec3::new(0.0, -6.0, 0.0),
        [8.0, 12.0, 4.0],
        0.25,
        [16, 32],
        [8, 12, 4],
    );

    // Arms (Classic = 4 wide, Slim = 3 wide)
    let (arm_w, arm_tex_w) = if slim { (3.0, 3) } else { (4.0, 4) };
    let arm_pivot_x = 4.0 + arm_w * 0.5;

    // Right arm (-X) + Right sleeve
    let r_arm_rot = pose.r_arm;
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(-arm_pivot_x, 24.0, 0.0),
        r_arm_rot,
        Vec3::new(0.0, -6.0, 0.0),
        [arm_w, 12.0, 4.0],
        0.0,
        [40, 16],
        [arm_tex_w, 12, 4],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(-arm_pivot_x, 24.0, 0.0),
        r_arm_rot,
        Vec3::new(0.0, -6.0, 0.0),
        [arm_w, 12.0, 4.0],
        0.25,
        [40, 32],
        [arm_tex_w, 12, 4],
    );

    // Left arm (+X) + Left sleeve
    let l_arm_rot = pose.l_arm;
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(arm_pivot_x, 24.0, 0.0),
        l_arm_rot,
        Vec3::new(0.0, -6.0, 0.0),
        [arm_w, 12.0, 4.0],
        0.0,
        [32, 48],
        [arm_tex_w, 12, 4],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(arm_pivot_x, 24.0, 0.0),
        l_arm_rot,
        Vec3::new(0.0, -6.0, 0.0),
        [arm_w, 12.0, 4.0],
        0.25,
        [48, 48],
        [arm_tex_w, 12, 4],
    );

    // Right leg (-X) + Right pants
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(-2.0, 12.0, 0.0),
        pose.r_leg,
        Vec3::new(0.0, -6.0, 0.0),
        [4.0, 12.0, 4.0],
        0.0,
        [0, 16],
        [4, 12, 4],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(-2.0, 12.0, 0.0),
        pose.r_leg,
        Vec3::new(0.0, -6.0, 0.0),
        [4.0, 12.0, 4.0],
        0.25,
        [0, 32],
        [4, 12, 4],
    );

    // Left leg (+X) + Left pants
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(2.0, 12.0, 0.0),
        pose.l_leg,
        Vec3::new(0.0, -6.0, 0.0),
        [4.0, 12.0, 4.0],
        0.0,
        [16, 48],
        [4, 12, 4],
    );
    emit_part(
        batch,
        &ctx,
        skin_uv,
        Vec3::new(2.0, 12.0, 0.0),
        pose.l_leg,
        Vec3::new(0.0, -6.0, 0.0),
        [4.0, 12.0, 4.0],
        0.25,
        [0, 48],
        [4, 12, 4],
    );

    // 3D Cape hinged at shoulders on the back (-Z), rotated 180 deg around Y so
    // the cape's front UV (1..11, 1..17) faces outward (-Z) behind the player,
    // resting naturally at ~6.5 deg with dynamic billow & sway when spinning.
    if let Some(c_uv) = cape_uv {
        let billow = (spin_vel.abs() * 0.085).clamp(0.0, 20.0);
        let sway_z = (spin_vel * 0.032).clamp(-10.0, 10.0).to_radians();
        let cape_tilt = (6.5 + breathe * 1.4 + billow).to_radians();
        let cape_rot = Mat3::from_rotation_z(sway_z)
            * Mat3::from_rotation_x(cape_tilt)
            * Mat3::from_rotation_y(std::f32::consts::PI);
        emit_part(
            batch,
            &ctx,
            c_uv,
            Vec3::new(0.0, 24.0, -2.25),
            cape_rot,
            Vec3::new(0.0, -8.0, 0.5),
            [10.0, 16.0, 1.0],
            0.0,
            [0, 0],
            [10, 16, 1],
        );
    }

    batch.depth_since(start, clip);
}

struct DrawCtx {
    cx: f32,
    cy: f32,
    scale: f32,
    root_rot: Mat3,
}

#[allow(clippy::too_many_arguments)]
fn emit_part(
    batch: &mut crate::hud::HudBatch,
    ctx: &DrawCtx,
    atlas_rect: AtlasRect,
    pivot: Vec3,
    local_rot: Mat3,
    box_offset: Vec3,
    size: [f32; 3],
    inflate: f32,
    uv_origin: [u32; 2],
    tex_size: [u32; 3],
) {
    let hx = size[0] * 0.5 + inflate;
    let hy = size[1] * 0.5 + inflate;
    let hz = size[2] * 0.5 + inflate;

    let [u, v] = uv_origin;
    let [dx, dy, dz] = tex_size;

    let sub_uv = |px0: u32, py0: u32, px1: u32, py1: u32| -> [[f32; 2]; 4] {
        let eps_x = if px1 >= px0 { 0.02 } else { -0.02 };
        let eps_y = if py1 >= py0 { 0.02 } else { -0.02 };
        let u0 = atlas_rect.u0 + (px0 as f32 + eps_x) / 64.0 * (atlas_rect.u1 - atlas_rect.u0);
        let u1 = atlas_rect.u0 + (px1 as f32 - eps_x) / 64.0 * (atlas_rect.u1 - atlas_rect.u0);
        let v0 = atlas_rect.v0 + (py0 as f32 + eps_y) / 64.0 * (atlas_rect.v1 - atlas_rect.v0);
        let v1 = atlas_rect.v0 + (py1 as f32 - eps_y) / 64.0 * (atlas_rect.v1 - atlas_rect.v0);
        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
    };

    // Corners relative to box center (+Y up, +Z character front, -X character right / viewer left).
    let faces: [([Vec3; 4], Vec3, [[f32; 2]; 4]); 6] = [
        // Front (+Z)
        (
            [
                Vec3::new(-hx, hy, hz),
                Vec3::new(hx, hy, hz),
                Vec3::new(hx, -hy, hz),
                Vec3::new(-hx, -hy, hz),
            ],
            Vec3::new(0.0, 0.0, 1.0),
            sub_uv(u + dz, v + dz, u + dz + dx, v + dz + dy),
        ),
        // Back (-Z)
        (
            [
                Vec3::new(hx, hy, -hz),
                Vec3::new(-hx, hy, -hz),
                Vec3::new(-hx, -hy, -hz),
                Vec3::new(hx, -hy, -hz),
            ],
            Vec3::new(0.0, 0.0, -1.0),
            sub_uv(u + dz + dx + dz, v + dz, u + dz + dx + dz + dx, v + dz + dy),
        ),
        // Right side of character (-X)
        (
            [
                Vec3::new(-hx, hy, -hz),
                Vec3::new(-hx, hy, hz),
                Vec3::new(-hx, -hy, hz),
                Vec3::new(-hx, -hy, -hz),
            ],
            Vec3::new(-1.0, 0.0, 0.0),
            sub_uv(u, v + dz, u + dz, v + dz + dy),
        ),
        // Left side of character (+X)
        (
            [
                Vec3::new(hx, hy, hz),
                Vec3::new(hx, hy, -hz),
                Vec3::new(hx, -hy, -hz),
                Vec3::new(hx, -hy, hz),
            ],
            Vec3::new(1.0, 0.0, 0.0),
            sub_uv(u + dz + dx, v + dz, u + dz + dx + dz, v + dz + dy),
        ),
        // Top (+Y)
        (
            [
                Vec3::new(-hx, hy, -hz),
                Vec3::new(hx, hy, -hz),
                Vec3::new(hx, hy, hz),
                Vec3::new(-hx, hy, hz),
            ],
            Vec3::new(0.0, 1.0, 0.0),
            sub_uv(u + dz, v, u + dz + dx, v + dz),
        ),
        // Bottom (-Y)
        (
            [
                Vec3::new(-hx, -hy, hz),
                Vec3::new(hx, -hy, hz),
                Vec3::new(hx, -hy, -hz),
                Vec3::new(-hx, -hy, -hz),
            ],
            Vec3::new(0.0, -1.0, 0.0),
            sub_uv(u + dz + dx, v, u + dz + dx + dx, v + dz),
        ),
    ];

    let light_dir = Vec3::new(0.32, 0.58, 0.75).normalize();

    for (corners, normal, uv) in faces {
        let world_normal = ctx.root_rot * (local_rot * normal);
        let ndotl = world_normal.dot(light_dir).max(0.0);
        let shade = (0.64 + 0.36 * ndotl).clamp(0.58, 1.0);
        let byte = (shade * 255.0).round() as u32;
        let color = (byte << 24) | (byte << 16) | (byte << 8) | 0xFF;

        let pts = corners.map(|c| {
            let model_pos = pivot + local_rot * (box_offset + c) - Vec3::new(0.0, 16.0, 0.0);
            let v = ctx.root_rot * model_pos;
            [
                ctx.cx + v.x * ctx.scale,
                ctx.cy - v.y * ctx.scale,
                v.z * ctx.scale,
            ]
        });

        batch.quad_3d(pts, uv, color);
    }
}

/// The joints of the model for one moment: how the head, arms and legs are
/// turned, how far the body is lifted and twisted.
pub struct Pose {
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub r_arm: Mat3,
    pub l_arm: Mat3,
    pub r_leg: Mat3,
    pub l_leg: Mat3,
    /// Model units the whole body is raised (a hop).
    pub lift: f32,
    /// Extra turn of the body about its own axis, in radians.
    pub body_yaw: f32,
    /// Extra tumble of the body end over end (a flip), in radians.
    pub body_pitch: f32,
}

/// The idle animations the player strikes now and then.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Move {
    Wave,
    Walk,
    LookAround,
    Sway,
    Dance,
    Jump,
    Spin,
    Backflip,
    Sit,
    Punch,
    Clap,
    Cheer,
    Kick,
    Headbang,
}

const MOVES: [Move; 14] = [
    Move::Wave,
    Move::Walk,
    Move::LookAround,
    Move::Sway,
    Move::Dance,
    Move::Jump,
    Move::Spin,
    Move::Backflip,
    Move::Sit,
    Move::Punch,
    Move::Clap,
    Move::Cheer,
    Move::Kick,
    Move::Headbang,
];
const SLOT_SECS: f32 = 7.0;

fn mix(mut n: u32) -> u32 {
    n = n.wrapping_mul(0x9e37_79b1) ^ 0x85eb_ca6b;
    n ^= n >> 15;
    n = n.wrapping_mul(0x2c1b_3c6d);
    n ^ (n >> 12)
}

/// Which move plays in slot `n`, if any: most slots have one, none repeats
/// the move of the slot before, and each starts and lasts a different time.
/// Returns the move, when it starts and how long it lasts (seconds into the
/// slot).
fn slot_move(n: u32) -> Option<(Move, f32, f32)> {
    let h = mix(n);
    if h % 100 >= 82 {
        return None;
    }
    let mut kind = ((h >> 8) as usize) % MOVES.len();
    // Never the move the slot before actually plays.
    if n > 0
        && let Some((prev, _, _)) = slot_move(n - 1)
        && prev == MOVES[kind]
    {
        kind = (kind + 1 + ((h >> 16) % 4) as usize) % MOVES.len();
    }
    let start = 0.4 + (h >> 20) as f32 % 1500.0 / 1000.0;
    let len = 2.6 + (h >> 4) as f32 % 1600.0 / 1000.0;
    Some((MOVES[kind], start, len))
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Pose {
    /// Standing, breathing a little.
    pub fn idle(t: f32) -> Self {
        let breathe = (t * 1.7).sin();
        let flair = 0.055 + breathe * 0.02;
        let sway = (t * 1.15).cos() * 0.045;
        Self {
            head_yaw: (t * 0.75).sin() * 0.06,
            head_pitch: breathe * 0.025,
            r_arm: Mat3::from_rotation_z(-flair) * Mat3::from_rotation_x(sway),
            l_arm: Mat3::from_rotation_z(flair) * Mat3::from_rotation_x(-sway),
            r_leg: Mat3::IDENTITY,
            l_leg: Mat3::IDENTITY,
            lift: 0.0,
            body_yaw: 0.0,
            body_pitch: 0.0,
        }
    }

    /// The move playing at time `t` seconds, and how far into it (0..1).
    pub fn current_move(t: f32) -> Option<(Move, f32)> {
        let n = (t / SLOT_SECS).floor().max(0.0) as u32;
        let (kind, start, len) = slot_move(n)?;
        let local = t - n as f32 * SLOT_SECS - start;
        (0.0..len).contains(&local).then(|| (kind, local / len))
    }

    /// The pose at time `t`, with any move scaled by `gate` (0 stands still:
    /// a finger is on the model).
    pub fn at(t: f32, gate: f32) -> Self {
        let mut pose = Self::idle(t);
        let Some((kind, p)) = Self::current_move(t) else {
            return pose;
        };
        let e = smooth(0.0, 0.16, p) * (1.0 - smooth(0.84, 1.0, p)) * gate.clamp(0.0, 1.0);
        if e <= 0.0 {
            return pose;
        }
        let tau = std::f32::consts::TAU;
        let rx = Mat3::from_rotation_x;
        let rz = Mat3::from_rotation_z;
        // Each move says where the joints end up at full strength; the pose
        // is blended from standing towards that by `e`, so every move starts
        // and ends exactly standing.
        let idle = Self::idle(t);
        let mut to = Self::idle(t);
        match kind {
            Move::Wave => {
                to.r_arm = rz(-(2.55 + (t * 9.0).sin() * 0.28));
                to.head_yaw = 0.25;
            }
            Move::Walk => {
                let swing = (t * 5.5).sin() * 0.7;
                to.r_arm = rx(swing);
                to.l_arm = rx(-swing);
                to.r_leg = rx(-swing);
                to.l_leg = rx(swing);
                to.lift = (t * 11.0).sin().abs() * 0.5;
            }
            Move::LookAround => {
                to.head_yaw = (p * tau).sin() * 0.95;
                to.head_pitch = (p * tau * 2.0).sin() * 0.12;
            }
            Move::Sway => {
                to.body_yaw = (t * 2.2).sin() * 0.3;
                to.r_arm = rz(-0.18);
                to.l_arm = rz(0.18);
                to.head_yaw = -(t * 2.2).sin() * 0.2;
            }
            Move::Dance => {
                let beat = t * 6.0;
                to.lift = beat.sin().abs() * 1.6;
                to.r_arm = rz(-(1.35 + 0.8 * beat.sin()));
                to.l_arm = rz(1.35 + 0.8 * (beat + std::f32::consts::PI).sin());
                to.r_leg = rx(beat.sin() * 0.5);
                to.l_leg = rx(-beat.sin() * 0.5);
                to.body_yaw = (beat * 0.5).sin() * 0.38;
                to.head_pitch = beat.sin() * 0.08;
            }
            Move::Jump => {
                // Three hops, arms thrown up, knees tucking in the air.
                let hop = (p * std::f32::consts::PI * 3.0).sin().abs();
                to.lift = hop * 5.0;
                to.r_arm = rz(-(2.5 + hop * 0.3));
                to.l_arm = rz(2.5 + hop * 0.3);
                to.r_leg = rx(-hop * 0.5);
                to.l_leg = rx(-hop * 0.5);
            }
            Move::Spin => {
                to.r_arm = rz(-1.45);
                to.l_arm = rz(1.45);
                to.lift = (p * std::f32::consts::PI).sin() * 1.2;
            }
            Move::Backflip => {
                let q = smooth(0.2, 0.8, p);
                to.lift = (q * std::f32::consts::PI).sin() * 7.0;
                to.r_arm = rz(-2.6);
                to.l_arm = rz(2.6);
                to.r_leg = rx(-0.35);
                to.l_leg = rx(-0.35);
            }
            Move::Sit => {
                to.lift = -4.0;
                to.r_leg = rx(-1.45);
                to.l_leg = rx(-1.45);
                to.r_arm = rx(-0.7) * rz(-0.05);
                to.l_arm = rx(-0.7) * rz(0.05);
                to.head_pitch = 0.1;
                to.head_yaw = (p * tau).sin() * 0.3;
            }
            Move::Punch => {
                let pump = (t * 12.0).sin() * 0.3;
                to.r_arm = rx(-1.45 - pump);
                to.l_arm = rx(-1.45 + pump);
                to.body_yaw = (t * 6.0).sin() * 0.2;
                to.lift = (t * 12.0).sin().abs() * 0.6;
            }
            Move::Clap => {
                let c = 0.3 + (t * 14.0).sin() * 0.14;
                to.r_arm = rz(c) * rx(-1.35);
                to.l_arm = rz(-c) * rx(-1.35);
                to.head_pitch = 0.1;
            }
            Move::Cheer => {
                let bounce = (t * 8.0).sin().abs();
                to.lift = bounce * 1.8;
                to.r_arm = rz(-(2.7 + (t * 8.0).sin() * 0.2));
                to.l_arm = rz(2.7 + (t * 8.0).cos() * 0.2);
                to.head_pitch = -0.2;
            }
            Move::Kick => {
                let k = (t * 6.0).sin();
                to.r_leg = rx(-(k.max(0.0)) * 1.3);
                to.l_leg = rx(-((-k).max(0.0)) * 1.3);
                to.r_arm = rz(-0.9);
                to.l_arm = rz(0.9);
                to.body_yaw = k * 0.15;
            }
            Move::Headbang => {
                let b = (t * 10.0).sin();
                to.head_pitch = b * 0.55;
                to.lift = b.abs() * 0.5;
                to.r_arm = rx(-0.4 + b * 0.2);
                to.l_arm = rx(-0.4 - b * 0.2);
            }
        }
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        let blend =
            |a: Mat3, b: Mat3| Mat3::from_quat(Quat::from_mat3(&a).slerp(Quat::from_mat3(&b), e));
        pose.head_yaw = lerp(idle.head_yaw, to.head_yaw);
        pose.head_pitch = lerp(idle.head_pitch, to.head_pitch);
        pose.r_arm = blend(idle.r_arm, to.r_arm);
        pose.l_arm = blend(idle.l_arm, to.l_arm);
        pose.r_leg = blend(idle.r_leg, to.r_leg);
        pose.l_leg = blend(idle.l_leg, to.l_leg);
        pose.lift = lerp(idle.lift, to.lift);
        pose.body_yaw = lerp(idle.body_yaw, to.body_yaw);
        // Whole turns look like standing at both ends, so they are not
        // blended: the model turns a full circle, or somersaults, in between.
        match kind {
            Move::Spin => pose.body_yaw = tau * smooth(0.12, 0.88, p) * e.signum(),
            Move::Backflip => pose.body_pitch = tau * smooth(0.2, 0.8, p) * e.signum(),
            _ => {}
        }
        pose
    }
}

/// How the player on the game's main menu has been turned by hand.
struct MenuSpin {
    /// Degrees turned from the resting view, any number of full turns.
    yaw: f32,
    pitch: f32,
    /// Degrees per second the last drag left it turning at.
    vel: f32,
    /// Where the finger last was, while it holds the model.
    held: Option<(f32, f32)>,
    released: Option<std::time::Instant>,
    last_draw: Option<std::time::Instant>,
    /// Where the model was last drawn, in the menu's GUI units.
    bounds: [f32; 4],
}

static MENU_SPIN: std::sync::Mutex<MenuSpin> = std::sync::Mutex::new(MenuSpin {
    yaw: 0.0,
    pitch: 0.0,
    vel: 0.0,
    held: None,
    released: None,
    last_draw: None,
    bounds: [0.0; 4],
});

/// A press at `at` (menu GUI units): takes hold of the model if it is there.
pub fn menu_player_press(at: (f32, f32)) -> bool {
    let Ok(mut m) = MENU_SPIN.lock() else {
        return false;
    };
    let [x, y, w, h] = m.bounds;
    if w <= 0.0 || at.0 < x || at.0 > x + w || at.1 < y || at.1 > y + h {
        return false;
    }
    m.held = Some(at);
    m.vel = 0.0;
    true
}

/// The finger moved to `at` while holding the model: turn it 360 degrees
/// about, and tilt the view a little.
pub fn menu_player_drag(at: (f32, f32)) {
    let Ok(mut m) = MENU_SPIN.lock() else {
        return;
    };
    let Some((px, py)) = m.held else {
        return;
    };
    let turn = (at.0 - px) * 1.5;
    m.yaw += turn;
    m.pitch = (m.pitch - (at.1 - py) * 0.4).clamp(-28.0, 28.0);
    // Per-frame turn as a speed, so letting go keeps it spinning briefly.
    m.vel = m.vel * 0.5 + turn * 30.0;
    m.held = Some(at);
}

/// The finger let go.
pub fn menu_player_release() {
    if let Ok(mut m) = MENU_SPIN.lock()
        && m.held.take().is_some()
    {
        m.released = Some(std::time::Instant::now());
    }
}

/// The 3D player on the game's own main menu, beside the buttons, with the
/// name above: the same model and the same skin the launcher shows (`None`
/// when the launcher has not set a player, as on a desktop run). `w` and `h`
/// are the menu's GUI size, `t` the seconds since it opened. A finger on it
/// turns it (see `menu_player_press`); when let go it coasts to a stop, then
/// eases back to face front, and the idle animations carry on.
pub fn draw_menu_player(
    atlas: &crate::hud::HudAtlas,
    batch: &mut crate::hud::HudBatch,
    w: f32,
    h: f32,
    t: f32,
) {
    use crate::hud::{HudBatch, rgba};
    // Beside the 200-wide button column, clear of the splash text.
    let bx = (w / 2.0 + 108.0).floor();
    let bw = (w - 6.0 - bx).min(120.0);
    let by = 100.0;
    let bh = (h - 26.0 - by).min(bw * 2.1);
    if bw < 40.0 || bh < 60.0 {
        if let Ok(mut m) = MENU_SPIN.lock() {
            m.bounds = [0.0; 4];
        }
        return;
    }
    // Step the hand-turn state by the real time since the last frame.
    let (yaw, pitch, speed) = {
        let Ok(mut m) = MENU_SPIN.lock() else {
            return;
        };
        let now = std::time::Instant::now();
        let dt = m
            .last_draw
            .map_or(0.016, |l| now.duration_since(l).as_secs_f32())
            .clamp(0.0, 0.1);
        m.last_draw = Some(now);
        m.bounds = [bx, by, bw, bh];
        let held = m.held.is_some();
        if !held {
            let vel = m.vel;
            m.yaw += vel * dt;
            m.vel *= (-4.0 * dt).exp();
            if m.vel.abs() < 2.0 {
                m.vel = 0.0;
            }
            m.pitch += (0.0 - m.pitch) * (1.0 - (-3.0 * dt).exp());
            // A while after the last touch, ease back to the nearest front view.
            let rested = m
                .released
                .is_none_or(|r| now.duration_since(r).as_secs_f32() > 2.5);
            if rested && m.vel == 0.0 {
                let target = (m.yaw / 360.0).round() * 360.0;
                m.yaw += (target - m.yaw) * (1.0 - (-2.2 * dt).exp());
            }
        }
        let touched = held
            || m.vel != 0.0
            || m.released
                .is_some_and(|r| now.duration_since(r).as_secs_f32() < 1.2);
        // A turning model stands still otherwise: a nonzero speed is what
        // stops the idle animations, a touch interrupts them.
        let speed = if touched {
            m.vel.abs().max(45.0) * m.vel.signum().max(1.0) * if m.vel < 0.0 { -1.0 } else { 1.0 }
        } else {
            0.0
        };
        (-14.0 + (t * 0.5).sin() * 4.0 + m.yaw, m.pitch, speed)
    };
    let Some(()) = crate::skins::with_menu_player(|p| {
        let tw = HudBatch::text_width(atlas, &p.name);
        batch.text(
            atlas,
            &p.name,
            (bx + (bw - tw) / 2.0).floor(),
            by - 12.0,
            rgba(255, 255, 255, 255),
            true,
        );
        let mut ui = Ui::new(atlas, batch, (0.0, 0.0));
        let k = ui.batch.scale / ui.density;
        let skin = p
            .skin
            .as_ref()
            .map(|(rgba, slim, hash)| SkinPreviewTexture {
                hash: *hash,
                rgba: rgba.clone(),
                slim: *slim,
            });
        let cape = p.cape.as_ref().map(|(rgba, hash)| CapePreviewTexture {
            hash: *hash,
            rgba: rgba.clone(),
        });
        draw_player_3d(
            &mut ui,
            [bx * k, by * k, bw * k, bh * k],
            yaw,
            pitch,
            t,
            speed,
            2,
            3,
            skin.as_ref(),
            cape.as_ref(),
            p.uuid,
        );
        ui.finish();
    }) else {
        return;
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{HudAtlas, HudBatch};

    #[test]
    fn the_game_menu_draws_the_launchers_player() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut rgba = vec![0u8; 64 * 64 * 4];
        for px in rgba.chunks_mut(4) {
            px.copy_from_slice(&[200, 120, 60, 255]);
        }
        crate::skins::set_menu_player("Tester", 7, Some((&rgba, false, 1)), None);
        let mut batch = HudBatch::new([1280, 720]);
        let before = batch.vertices.len();
        draw_menu_player(&atlas, &mut batch, 427.0, 240.0, 0.5);
        // The name plus six faces for each of the twelve body boxes.
        assert!(batch.vertices.len() - before >= 12 * 6 * 4);
        assert!(!batch.patches.is_empty(), "the skin is uploaded");
        // Too narrow a menu leaves it out.
        let mut narrow = HudBatch::new([300, 400]);
        draw_menu_player(&atlas, &mut narrow, 100.0, 133.0, 0.0);
        assert!(narrow.vertices.is_empty());
    }

    #[test]
    fn animations_vary_and_never_repeat_back_to_back() {
        // Over ten minutes: several kinds appear, gaps are uneven, and two
        // neighbouring slots never play the same move.
        let mut kinds = std::collections::HashSet::new();
        let mut last = None;
        let mut idle_slots = 0;
        for n in 0..90u32 {
            match slot_move(n) {
                Some((kind, start, len)) => {
                    assert!(start + len < SLOT_SECS, "fits its slot");
                    assert_ne!(last, Some(kind), "slot {n} repeats {kind:?}");
                    kinds.insert(kind);
                    last = Some(kind);
                }
                None => {
                    idle_slots += 1;
                    last = None;
                }
            }
        }
        assert_eq!(kinds.len(), MOVES.len(), "every move is used");
        assert!(idle_slots > 5, "there are quiet stretches too");
    }

    #[test]
    fn a_move_starts_and_ends_standing() {
        // Find a slot with a move, check its first and last instants match idle.
        let n = (0..50u32).find(|&n| slot_move(n).is_some()).unwrap();
        let (_, start, len) = slot_move(n).unwrap();
        let t0 = n as f32 * SLOT_SECS + start;
        let idle = Pose::idle(t0);
        let begin = Pose::at(t0, 1.0);
        assert!((begin.lift - idle.lift).abs() < 1e-3);
        assert!(begin.r_arm.abs_diff_eq(idle.r_arm, 1e-3));
        let end = Pose::at(t0 + len - 1e-3, 1.0);
        let idle_end = Pose::idle(t0 + len - 1e-3);
        assert!(end.r_arm.abs_diff_eq(idle_end.r_arm, 1e-2));
        assert!(end.l_leg.abs_diff_eq(Mat3::IDENTITY, 1e-2));
        // A hand on the model holds it still.
        let mid = Pose::at(t0 + len / 2.0, 0.0);
        assert!(
            mid.r_arm
                .abs_diff_eq(Pose::idle(t0 + len / 2.0).r_arm, 1e-5)
        );
    }

    #[test]
    fn dragging_turns_the_menu_player_and_it_settles_facing_front() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        crate::skins::set_menu_player("Tester", DEFAULT_ALEX, None, None);
        let mut batch = HudBatch::new([1280, 720]);
        draw_menu_player(&atlas, &mut batch, 427.0, 240.0, 0.0);
        let [x, y, w, h] = MENU_SPIN.lock().unwrap().bounds;
        assert!(w > 0.0);
        assert!(!menu_player_press((x - 5.0, y)), "outside misses");
        assert!(menu_player_press((x + w / 2.0, y + h / 2.0)));
        menu_player_drag((x + w / 2.0 + 120.0, y + h / 2.0));
        assert!(MENU_SPIN.lock().unwrap().yaw > 100.0);
        menu_player_release();
        MENU_SPIN.lock().unwrap().vel = 0.0;
        MENU_SPIN.lock().unwrap().released = None;
        for _ in 0..80 {
            // Each frame arrives a tenth of a second after the last.
            MENU_SPIN.lock().unwrap().last_draw =
                Some(std::time::Instant::now() - std::time::Duration::from_millis(100));
            let mut b = HudBatch::new([1280, 720]);
            draw_menu_player(&atlas, &mut b, 427.0, 240.0, 1.0);
        }
        let yaw = MENU_SPIN.lock().unwrap().yaw;
        assert!(
            yaw.abs() < 5.0 || (yaw - 360.0).abs() < 5.0,
            "settled at {yaw}"
        );
    }
}
