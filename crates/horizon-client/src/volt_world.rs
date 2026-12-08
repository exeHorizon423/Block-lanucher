//! VOLT Launcher, Bypass UI Edition: the launcher's world scene, block widgets
//! and home screen. Everything here is drawn from plain rectangles through
//! [`Ui`], so it is original art, needs no game files, and renders on the host
//! for previews and tests as well as on the phone.

use crate::ui_theme::{Face, Ui, color::hex, color::lerp};

/// A destination on the home screen or hotbar. The Android launcher maps each
/// one to an existing launcher action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Home,
    Play,
    Account,
    Instances,
    Wardrobe,
    Mods,
    Packs,
    Shaders,
    Controls,
    Mouse,
    Settings,
    Worlds,
}

/// A tappable rectangle `[x, y, w, h]` in dp.
pub type Target = ([f32; 4], Hot);

/// What the big button offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayState {
    Ready,
    Download,
    Retry,
    /// Overall install progress, 0..=1.
    Installing(f32),
}

/// The data the home screen shows.
pub struct HomeView<'a> {
    pub player: &'a str,
    pub account_kind: &'a str,
    pub profile: u32,
    pub played: &'a str,
    pub play: PlayState,
    pub error: Option<&'a str>,
}

pub const GOLD: u32 = 0xf2b632;
const TEXT: u32 = 0xf2f4f3;
const MUTED: u32 = 0xb6bdb9;
const PANEL_EDGE: u32 = 0x070808;

fn rgb(c: u32) -> u32 {
    hex(c, 255)
}

fn fill(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, color: u32) {
    ui.rounded(x, y, w, h, 0.0, color);
}

fn noise(column: i32, seed: u32) -> f32 {
    let mut x = (column as u32).wrapping_mul(0x9e37_79b9) ^ seed;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    (x & 0xff) as f32 / 255.0
}

// ---------------------------------------------------------------- the world

/// Sky and weather choices the launcher's settings expose.
#[derive(Clone, Copy)]
pub struct Scene {
    /// Night sky, or a calmer green dusk.
    pub night: bool,
    /// Show the rift gate standing on the hills.
    pub gate: bool,
    /// The player's accent colour (`0xRRGGBB`).
    pub accent: u32,
    /// Darken the world so dense pages stay readable (0..=255).
    pub shade: u8,
}

/// The animated voxel world behind every launcher screen.
pub fn draw_scene(ui: &mut Ui, w: f32, h: f32, t: f32, scene: Scene) {
    let accent = rgb(scene.accent);
    let (top, mid, low) = if scene.night {
        (0x070909, 0x0f1512, 0x1c2b22)
    } else {
        (0x1c242b, 0x38504a, 0x6f9a85)
    };
    const BANDS: usize = 28;
    for i in 0..BANDS {
        let f = i as f32 / (BANDS - 1) as f32;
        let color = if f < 0.55 {
            lerp(rgb(top), rgb(mid), f / 0.55)
        } else {
            lerp(rgb(mid), rgb(low), (f - 0.55) / 0.45)
        };
        let band = h / BANDS as f32;
        fill(ui, 0.0, i as f32 * band, w, band + 1.0, color);
    }

    // Square stars.
    for i in 0..70u32 {
        let x = w * noise(i as i32, 0x51a7);
        let y = h * 0.6 * noise(i as i32, 0x90d1);
        let twinkle = 0.55 + 0.45 * (t * (0.6 + (i % 5) as f32 * 0.3) + i as f32).sin();
        let size = if i % 11 == 0 { 3.0 } else { 1.6 };
        fill(
            ui,
            x,
            y,
            size,
            size,
            hex(0xe6f5ea, (170.0 * twinkle).max(0.0) as u8),
        );
    }

    // Aurora: columns of thin light that sway slowly.
    let step = (w / 40.0).max(10.0);
    let mut x = 0.0;
    let mut i = 0;
    while x < w {
        let wave = (x * 0.012 + t * 0.35).sin() * 0.5 + (x * 0.031 - t * 0.2).sin() * 0.3;
        let y = h * (0.17 + 0.07 * wave);
        let alpha = 16.0 + 14.0 * noise(i, 0xa0a0);
        fill(
            ui,
            x,
            y,
            step,
            h * 0.045,
            (accent & 0x00ff_ffff) | ((alpha as u32) << 24),
        );
        fill(
            ui,
            x,
            y + h * 0.045,
            step,
            h * 0.03,
            hex(0x77d7a7, (alpha * 0.45) as u8),
        );
        x += step;
        i += 1;
    }

    // A square moon with a stepped halo.
    let (mx, my, m) = (w * 0.30, h * 0.12, (h * 0.075).max(24.0));
    for (grow, a) in [(0.55, 10), (0.30, 18), (0.12, 34)] {
        let g = m * grow;
        fill(
            ui,
            mx - g,
            my - g,
            m + 2.0 * g,
            m + 2.0 * g,
            hex(0xcaead2, a),
        );
    }
    fill(ui, mx, my, m, m, rgb(0xecf7ef));
    let p = m / 5.0;
    for (cx, cy) in [(1.0, 1.0), (3.0, 2.0), (2.0, 3.0), (2.0, 1.0)] {
        fill(ui, mx + cx * p, my + cy * p, p, p, rgb(0xc8decd));
    }

    // Floating islands, bobbing.
    for (k, (fx, fy, cols)) in [(0.13, 0.33, 6), (0.83, 0.22, 8), (0.60, 0.13, 4)]
        .into_iter()
        .enumerate()
    {
        let bs = (w / 90.0).max(7.0);
        let x = w * fx;
        let y = h * fy + (t * 0.6 + k as f32 * 2.1).sin() * 4.0;
        for c in 0..cols {
            let edge = c.min(cols - 1 - c);
            let depth = 1 + edge.min(2) + (noise(c, 77 + k as u32) * 2.0) as i32;
            let bx = x + c as f32 * bs;
            fill(ui, bx, y, bs + 0.5, bs * 0.45, rgb(0x689774));
            for d in 0..depth {
                let shade = if (c + d) % 2 == 0 { 0x293c2e } else { 0x223427 };
                fill(
                    ui,
                    bx,
                    y + bs * 0.45 + d as f32 * bs,
                    bs + 0.5,
                    bs + 0.5,
                    rgb(shade),
                );
            }
        }
        // A crystal on each island.
        let cx = x + bs * (cols / 2) as f32;
        fill(ui, cx, y - bs * 1.4, bs * 0.6, bs * 1.4, accent);
        fill(
            ui,
            cx + bs * 0.6,
            y - bs * 0.8,
            bs * 0.4,
            bs * 0.8,
            rgb(0xc9e9d1),
        );
    }

    // Two far ridges of blocks.
    let bs = (w / 44.0).max(10.0);
    for (speed, base, amp, color, seed) in [
        (0.8, 0.62, 5.0, 0x28412e, 0x11u32),
        (1.8, 0.72, 4.0, 0x1c2e20, 0x29u32),
    ] {
        let scroll: f32 = t * speed;
        let first = (scroll / bs).floor() as i32;
        let frac = scroll - first as f32 * bs;
        for i in 0..(w / bs) as i32 + 2 {
            let n = (noise(first + i, seed) + noise(first + i + 1, seed)) * 0.5;
            let y = h * base - (n * amp).round() * bs;
            let x = i as f32 * bs - frac;
            fill(ui, x, y, bs + 0.5, h - y, rgb(color));
            fill(ui, x, y, bs + 0.5, 2.0, hex(0x8dbe99, 70));
        }
    }

    // The rift gate: a dark stone frame around a moving green field.
    if scene.gate {
        let g = (h / 28.0).max(12.0);
        let (cols, rows) = (6, 8);
        let gx = w * 0.64;
        let gy = h * 0.76 - rows as f32 * g;
        for (grow, a) in [(1.6, 14), (0.8, 24)] {
            let e = g * grow;
            fill(
                ui,
                gx - e,
                gy - e,
                cols as f32 * g + 2.0 * e,
                rows as f32 * g + 2.0 * e,
                (accent & 0x00ff_ffff) | (a << 24),
            );
        }
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (gx + c as f32 * g, gy + r as f32 * g);
                if r == 0 || r == rows - 1 || c == 0 || c == cols - 1 {
                    fill(ui, x, y, g, g, rgb(0x0c130e));
                    fill(ui, x + 1.5, y + 1.5, g - 3.0, g - 3.0, rgb(0x19271d));
                    fill(
                        ui,
                        x + g * 0.3,
                        y + g * 0.3,
                        g * 0.22,
                        g * 0.22,
                        rgb(0x314937),
                    );
                } else {
                    let wave = ((r as f32 * 0.9 + c as f32 * 1.3 - t * 2.4).sin() + 1.0) * 0.5;
                    fill(ui, x, y, g, g, lerp(rgb(0x346640), accent, wave));
                    fill(
                        ui,
                        x + g * 0.5,
                        y,
                        g * 0.5,
                        g * 0.5,
                        hex(0xdff2e4, (60.0 * wave) as u8),
                    );
                }
            }
        }
    }

    // Foreground: grass-topped blocks and square trees.
    let fs = (w / 30.0).max(18.0);
    for i in 0..(w / fs) as i32 + 1 {
        let n = (noise(i, 0xbeef) + noise(i + 1, 0xbeef)) * 0.5;
        let y = h * 0.86 - (n * 2.4).round() * fs * 0.7;
        let x = i as f32 * fs;
        if i % 7 == 2 {
            fill(
                ui,
                x + fs * 0.36,
                y - fs * 1.4,
                fs * 0.28,
                fs * 1.4,
                rgb(0x212f25),
            );
            fill(
                ui,
                x - fs * 0.4,
                y - fs * 2.2,
                fs * 1.8,
                fs * 0.9,
                rgb(0x395c42),
            );
            fill(ui, x, y - fs * 2.9, fs, fs * 0.8, rgb(0x467351));
        }
        let mut d = 0;
        while y + (d as f32) * fs < h {
            let by = y + d as f32 * fs;
            let shade = if (i + d) % 2 == 0 { 0x162319 } else { 0x131d15 };
            fill(ui, x, by, fs + 0.5, fs + 0.5, rgb(shade));
            for s in 0..3 {
                let sx = noise(i * 31 + d * 7 + s, 0x1234) * (fs - 4.0);
                let sy = noise(i * 17 + d * 11 + s, 0x4321) * (fs - 4.0);
                fill(ui, x + sx, by + sy, 3.0, 3.0, rgb(0x273a2c));
            }
            d += 1;
        }
        fill(ui, x, y, fs + 0.5, fs * 0.22, rgb(0x669d74));
        fill(ui, x, y, fs + 0.5, 2.0, rgb(0x9dcea9));
        for s in 0..3 {
            let sx = s as f32 * fs / 3.0;
            let drip = noise(i * 5 + s, 0x77) * fs * 0.2;
            fill(ui, x + sx, y + fs * 0.22, fs / 3.0, drip, rgb(0x4f7d5b));
        }
    }

    // Rising motes.
    for i in 0..26 {
        let speed = 8.0 + 14.0 * noise(i, 0x600d);
        let x = w * noise(i, 0xf00d) + (t * 0.7 + i as f32).sin() * 8.0;
        let y = h - (t * speed + h * noise(i, 0xcafe)) % h;
        let size = 2.0 + (i % 3) as f32;
        fill(ui, x, y, size, size, hex(0xbde4c7, 120));
    }

    if scene.shade > 0 {
        fill(ui, 0.0, 0.0, w, h, hex(0x070c08, scene.shade));
    }
}

// ------------------------------------------------------------ block widgets

/// A bevelled block: dark outline, lit top and left, shaded bottom.
pub fn block(ui: &mut Ui, r: [f32; 4], face: u32, light: u32, dark: u32) {
    let [x, y, w, h] = r;
    fill(ui, x, y, w, h, rgb(PANEL_EDGE));
    fill(ui, x + 2.0, y + 2.0, w - 4.0, h - 4.0, face);
    fill(ui, x + 2.0, y + 2.0, w - 4.0, 2.0, light);
    fill(ui, x + 2.0, y + 4.0, 2.0, h - 8.0, light);
    fill(ui, x + 2.0, y + h - 5.0, w - 4.0, 3.0, dark);
    fill(ui, x + w - 4.0, y + 4.0, 2.0, h - 9.0, dark);
}

/// Original 8×8 pixel icons, one byte per row.
fn icon_rows(hot: Hot) -> [u8; 8] {
    match hot {
        Hot::Home => [0x18, 0x3c, 0x7e, 0xff, 0x66, 0x66, 0x6e, 0x6e],
        Hot::Play => [0x60, 0x78, 0x7c, 0x7f, 0x7f, 0x7c, 0x78, 0x60],
        Hot::Account | Hot::Wardrobe => [0x3c, 0x3c, 0x3c, 0x18, 0x7e, 0xff, 0xff, 0xc3],
        Hot::Instances => [0x18, 0x66, 0x81, 0xe7, 0x99, 0x99, 0x66, 0x18],
        Hot::Mods => [0x30, 0x30, 0x78, 0xfe, 0xff, 0x7e, 0x78, 0x78],
        Hot::Packs => [0xff, 0x99, 0xff, 0x81, 0xbd, 0x81, 0x81, 0xff],
        Hot::Shaders => [0x18, 0x99, 0x7e, 0x3c, 0x3c, 0x7e, 0x99, 0x18],
        Hot::Controls => [0x00, 0x7e, 0xdb, 0x81, 0xdb, 0xff, 0xc3, 0x00],
        Hot::Mouse => [0x3c, 0x5a, 0x5a, 0x7e, 0x42, 0x42, 0x42, 0x3c],
        Hot::Settings => [0x18, 0xdb, 0x7e, 0x66, 0x66, 0x7e, 0xdb, 0x18],
        Hot::Worlds => [0x3c, 0x6a, 0xf5, 0xf1, 0x8f, 0xcf, 0x66, 0x3c],
    }
}

/// Draw `hot`'s icon in a square of `size` dp centred on `(cx, cy)`.
pub fn icon(ui: &mut Ui, hot: Hot, cx: f32, cy: f32, size: f32, color: u32) {
    icon_bits(ui, icon_rows(hot), cx, cy, size, color);
}

/// The lightning bolt of the VOLT mark.
const BOLT: [u8; 8] = [0x1c, 0x38, 0x70, 0xfe, 0x1c, 0x38, 0x60, 0x40];

fn icon_bits(ui: &mut Ui, rows: [u8; 8], cx: f32, cy: f32, size: f32, color: u32) {
    let p = size / 8.0;
    for (row, bits) in rows.into_iter().enumerate() {
        for col in 0..8 {
            if bits & (0x80 >> col) != 0 {
                fill(
                    ui,
                    cx - size / 2.0 + col as f32 * p,
                    cy - size / 2.0 + row as f32 * p,
                    p,
                    p,
                    color,
                );
            }
        }
    }
}

fn centered(ui: &mut Ui, face: Face, size: f32, r: [f32; 4], color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, (r[2] - 6.0).max(4.0));
    let w = ui.measure(face, size, &fitted);
    let line = (size * 1.45).round();
    ui.text(
        face,
        size,
        r[0] + (r[2] - w) / 2.0,
        r[1] + (r[3] - line) / 2.0,
        color,
        &fitted,
    );
}

/// VOLT's block lettering for the wordmark and the big button: 5×7 cells,
/// one byte per row. Only the letters those words need.
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        'N' => [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c],
        'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'V' => [0x11, 0x11, 0x11, 0x0a, 0x0a, 0x04, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
        'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        'G' => [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f],
        'H' => [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'I' => [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e],
        'M' => [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11],
        'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        _ => [0; 7],
    }
}

/// Width of `text` in block lettering with cells `p` dp wide.
fn block_width(text: &str, p: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 - 1.0) * p
}

fn block_text(ui: &mut Ui, text: &str, x: f32, y: f32, p: f32, color: u32) {
    for (i, ch) in text.chars().enumerate() {
        for (row, bits) in glyph(ch).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    let gx = x + (i * 6 + col) as f32 * p;
                    fill(ui, gx, y + row as f32 * p, p, p, color);
                }
            }
        }
    }
}

fn left(ui: &mut Ui, face: Face, size: f32, x: f32, y: f32, width: f32, color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, width.max(4.0));
    ui.text(face, size, x, y, color, &fitted);
}

// ------------------------------------------------------------ pixel widgets

/// The deep gold-black every VOLT surface is mixed from.
const INK: u32 = 0x1a1409;

/// `color` (`0xRRGGBB`) at `alpha`.
fn tint(color: u32, alpha: u32) -> u32 {
    (rgb(color) & 0x00ff_ffff) | (alpha.min(255) << 24)
}

/// Fill a rectangle with its four corners cut by `p` dp: pixel-art rounding.
fn notched(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, p: f32, color: u32) {
    if w <= 2.0 * p || h <= 2.0 * p {
        fill(ui, x, y, w, h, color);
        return;
    }
    fill(ui, x + p, y, w - 2.0 * p, h, color);
    fill(ui, x, y + p, p, h - 2.0 * p, color);
    fill(ui, x + w - p, y + p, p, h - 2.0 * p, color);
}

/// VOLT's reusable pixel surface: a glow, a stepped pixel border, a dark
/// translucent violet face with a lit top and shaded bottom edge, and a
/// sparse pixel texture. `lit` (0..=1) raises the face towards the accent;
/// `glow` (0..=1) is the halo. Every button, card and bar uses it, so the
/// look needs no image assets.
pub fn pixel_surface(ui: &mut Ui, r: [f32; 4], accent: u32, lit: f32, glow: f32) {
    let [x, y, w, h] = r;
    let p = 3.0;
    if glow > 0.0 {
        for k in (1..=3).rev() {
            let g = k as f32 * 2.0;
            let alpha = (glow * 52.0 / k as f32) as u32;
            notched(
                ui,
                x - g,
                y - g,
                w + 2.0 * g,
                h + 2.0 * g,
                p + g,
                tint(accent, alpha),
            );
        }
    }
    let edge = lerp(rgb(accent), rgb(0xffffff), 0.18 + 0.30 * lit);
    let face = lerp(rgb(INK), rgb(accent), 0.12 + 0.45 * lit);
    let alpha = 205 + (40.0 * lit) as u32;
    notched(
        ui,
        x + 2.0,
        y + 2.0,
        w - 4.0,
        h - 4.0,
        p,
        (face & 0x00ff_ffff) | (alpha << 24),
    );
    // Stepped border.
    fill(ui, x + p, y, w - 2.0 * p, 2.0, edge);
    fill(ui, x + p, y + h - 2.0, w - 2.0 * p, 2.0, edge);
    fill(ui, x, y + p, 2.0, h - 2.0 * p, edge);
    fill(ui, x + w - 2.0, y + p, 2.0, h - 2.0 * p, edge);
    for (cx, cy) in [
        (x + 1.0, y + 1.0),
        (x + w - 3.0, y + 1.0),
        (x + 1.0, y + h - 3.0),
        (x + w - 3.0, y + h - 3.0),
    ] {
        fill(ui, cx, cy, 2.0, 2.0, edge);
    }
    // Lit top, shaded bottom.
    let light = lerp(rgb(accent), rgb(0xffffff), 0.55);
    fill(
        ui,
        x + p + 2.0,
        y + 2.0,
        w - 2.0 * p - 4.0,
        2.0,
        (light & 0x00ff_ffff) | ((70 + (70.0 * lit) as u32) << 24),
    );
    fill(
        ui,
        x + p + 2.0,
        y + h - 4.0,
        w - 2.0 * p - 4.0,
        2.0,
        hex(0x000000, 96),
    );
    // Pixel texture, different on every surface.
    let seed = 0x9a1 ^ (x as u32).wrapping_mul(31) ^ (y as u32).wrapping_mul(17);
    let dots = ((w * h / 700.0) as i32).clamp(4, 24);
    for i in 0..dots {
        let gx = x + 6.0 + noise(i, seed) * (w - 14.0);
        let gy = y + 6.0 + noise(i, seed ^ 0x3b7) * (h - 14.0);
        fill(
            ui,
            (gx / 2.0).floor() * 2.0,
            (gy / 2.0).floor() * 2.0,
            2.0,
            2.0,
            (light & 0x00ff_ffff) | (26 << 24),
        );
    }
}

/// One menu button: the pixel surface, a pixel icon and a short label.
pub fn pixel_button(ui: &mut Ui, r: [f32; 4], hot: Hot, label: &str, accent: u32) {
    pixel_surface(ui, r, accent, 0.0, 0.0);
    let [x, y, w, h] = r;
    let size = 13.0;
    let with_icon = w >= 104.0;
    let icon_w = if with_icon { 24.0 } else { 0.0 };
    let fitted = ui.fit_text(
        Face::LauncherMedium,
        size,
        label,
        (w - 20.0 - icon_w).max(8.0),
    );
    let text_w = ui.measure(Face::LauncherMedium, size, &fitted);
    let start = x + (w - icon_w - text_w) / 2.0;
    if with_icon {
        icon(
            ui,
            hot,
            start + 8.0,
            y + h / 2.0,
            16.0,
            lerp(rgb(accent), rgb(0xffffff), 0.65),
        );
    }
    let line = (size * 1.45).round();
    ui.text(
        Face::LauncherMedium,
        size,
        start + icon_w,
        y + (h - line) / 2.0,
        rgb(TEXT),
        &fitted,
    );
}

// ------------------------------------------------------------------ hotbar

/// The hotbar: the launcher's secondary navigation under every page.
pub const HOTBAR: [(Hot, &str); 8] = [
    (Hot::Home, "Menu"),
    (Hot::Mods, "Mods"),
    (Hot::Packs, "Packs"),
    (Hot::Shaders, "Shaders"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Mouse"),
    (Hot::Account, "Accounts"),
    (Hot::Settings, "Settings"),
];

/// Height of the hotbar in dp.
pub const HOTBAR_H: f32 = 60.0;

/// Draw the hotbar centred in `width` with its top at `y`.
pub fn hotbar(ui: &mut Ui, width: f32, y: f32, selected: Hot, accent: u32, out: &mut Vec<Target>) {
    let slot = ((width - 20.0) / HOTBAR.len() as f32).min(78.0);
    let total = slot * HOTBAR.len() as f32 + 8.0;
    let x = (width - total) / 2.0;
    pixel_surface(ui, [x, y, total, HOTBAR_H], accent, 0.0, 0.0);
    for (i, (hot, label)) in HOTBAR.into_iter().enumerate() {
        let r = [x + 4.0 + i as f32 * slot, y + 4.0, slot, HOTBAR_H - 8.0];
        let on = hot == selected;
        if on {
            pixel_surface(ui, [r[0] + 1.0, r[1], r[2] - 2.0, r[3]], accent, 1.0, 0.0);
        }
        let labelled = slot >= 54.0;
        let color = if on { rgb(TEXT) } else { rgb(MUTED) };
        let cy = r[1] + if labelled { 19.0 } else { r[3] / 2.0 };
        icon(
            ui,
            hot,
            r[0] + slot / 2.0,
            cy,
            20.0_f32.min(slot - 14.0),
            color,
        );
        if labelled {
            centered(
                ui,
                Face::LauncherMedium,
                10.5,
                [r[0], r[1] + 33.0, slot, 15.0],
                color,
                label,
            );
        }
        out.push((r, hot));
    }
}

// -------------------------------------------------------------------- home

fn brand(ui: &mut Ui, x: f32, y: f32, accent: u32) {
    pixel_surface(ui, [x, y, 46.0, 46.0], accent, 0.85, 0.5);
    icon_bits(ui, BOLT, x + 23.0, y + 23.0, 26.0, rgb(0xffffff));
    // The launcher's name on two lines in the block font, with the shadow
    // the menu's other titles have.
    for (i, word) in ["BLOCK", "LAUNCHER"].into_iter().enumerate() {
        let size = if i == 0 { 2.6 } else { 1.9 };
        let dy = if i == 0 { 2.0 } else { 26.0 };
        block_text(ui, word, x + 60.0, y + dy + 2.0, size, tint(INK, 255));
        block_text(ui, word, x + 58.0, y + dy, size, rgb(TEXT));
    }
}

fn player_card(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, out: &mut Vec<Target>) {
    pixel_surface(ui, r, accent, 0.0, 0.0);
    let head = [r[0] + 7.0, r[1] + 7.0, r[3] - 14.0, r[3] - 14.0];
    pixel_surface(ui, head, accent, 0.8, 0.0);
    let initial = view
        .player
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned());
    centered(ui, Face::Display, 18.0, head, rgb(0xffffff), &initial);
    let x = head[0] + head[2] + 10.0;
    let width = r[0] + r[2] - x - 8.0;
    left(
        ui,
        Face::LauncherMedium,
        15.0,
        x,
        r[1] + 6.0,
        width,
        rgb(TEXT),
        view.player,
    );
    let kind = format!("{} account", view.account_kind);
    left(
        ui,
        Face::LauncherRegular,
        11.0,
        x,
        r[1] + 29.0,
        width,
        lerp(rgb(accent), rgb(0xffffff), 0.6),
        &kind,
    );
    out.push((r, Hot::Account));
}

/// The big button: VOLT's block lettering on a glowing pixel surface, or the
/// install progress while the game files download.
fn play_button(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, t: f32) {
    let [x, y, w, h] = r;
    if let PlayState::Installing(fraction) = view.play {
        let fraction = fraction.clamp(0.0, 1.0);
        pixel_surface(ui, r, accent, 0.3, 0.3);
        let text = format!("INSTALLING  {:.0}%", fraction * 100.0);
        centered(
            ui,
            Face::Display,
            17.0,
            [x, y + 6.0, w, 28.0],
            rgb(TEXT),
            &text,
        );
        // Progress as a row of pixel cells.
        let cells = 20;
        let cell = (w - 28.0) / cells as f32;
        for i in 0..cells {
            let done = (i as f32) < fraction * cells as f32;
            fill(
                ui,
                x + 14.0 + i as f32 * cell,
                y + h - 20.0,
                cell - 2.0,
                9.0,
                if done { rgb(accent) } else { tint(INK, 255) },
            );
        }
        return;
    }
    let pulse = (t * 2.0).sin() * 0.5 + 0.5;
    pixel_surface(ui, r, accent, 0.75, 0.55 + 0.45 * pulse);
    let label = match view.play {
        PlayState::Ready => "PLAY",
        PlayState::Download => "DOWNLOAD",
        PlayState::Retry => "RETRY",
        PlayState::Installing(_) => unreachable!("drawn above"),
    };
    let p = if w >= 260.0 { 4.0 } else { 3.0 };
    let tw = block_width(label, p);
    let start = x + (w - tw - 36.0) / 2.0;
    let text_y = y + (h - 7.0 * p) / 2.0;
    icon(
        ui,
        Hot::Play,
        start + 12.0,
        y + h / 2.0,
        24.0,
        rgb(0xffffff),
    );
    block_text(ui, label, start + 38.0, text_y + 2.0, p, tint(INK, 255));
    block_text(ui, label, start + 36.0, text_y, p, rgb(0xffffff));
}

/// The main menu, in the order the launcher shows it under Play.
pub const MENU: [(Hot, &str); 10] = [
    (Hot::Worlds, "Worlds"),
    (Hot::Instances, "Create Profile"),
    (Hot::Mods, "Mods"),
    (Hot::Wardrobe, "Skins"),
    (Hot::Shaders, "Shaders"),
    (Hot::Packs, "Resource Packs"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Virtual Mouse"),
    (Hot::Account, "Accounts"),
    (Hot::Settings, "Settings"),
];

/// Darken the part of the picture the menu sits on so text stays readable,
/// leaving the rest of the wallpaper untouched.
fn scrim(ui: &mut Ui, w: f32, h: f32, portrait: bool) {
    const BANDS: usize = 12;
    for i in 0..BANDS {
        let f = i as f32 / BANDS as f32;
        let alpha = (150.0 * (1.0 - f) * (1.0 - f)) as u32;
        if portrait {
            let band = h * 0.7 / BANDS as f32;
            fill(
                ui,
                0.0,
                h - (i as f32 + 1.0) * band,
                w,
                band + 1.0,
                tint(INK, alpha),
            );
        } else {
            let band = w * 0.5 / BANDS as f32;
            fill(ui, i as f32 * band, 0.0, band + 1.0, h, tint(INK, alpha));
        }
    }
    for i in 0..6 {
        let f = i as f32 / 6.0;
        fill(
            ui,
            0.0,
            i as f32 * 12.0,
            w,
            13.0,
            tint(INK, (110.0 * (1.0 - f)) as u32),
        );
    }
}

/// The player's name on a small pixel plate, centred over the 3D model.
fn name_plate(ui: &mut Ui, r: [f32; 4], name: &str, accent: u32) {
    let text = ui.fit_text(Face::LauncherMedium, 14.0, name, r[2] - 16.0);
    let tw = (text.chars().count() as f32 * 8.0 + 20.0).clamp(60.0, r[2]);
    let plate = [r[0] + (r[2] - tw) / 2.0, r[1], tw, r[3]];
    pixel_surface(ui, plate, accent, 0.0, 0.15);
    centered(ui, Face::LauncherMedium, 14.0, plate, rgb(0xffffff), &text);
}

/// Where the home screen put its controls.
pub struct HomeLayout {
    /// Where the 3D player model is drawn: beside the menu, or above it on a narrow screen.
    pub avatar: Option<[f32; 4]>,
    pub targets: Vec<Target>,
}

/// Draw the main menu over the wallpaper (or the voxel world when there is
/// none): the brand and account chip on top, then Play and the ten menu
/// buttons in one column of the screen.
pub fn home(ui: &mut Ui, w: f32, h: f32, t: f32, accent: u32, view: &HomeView) -> HomeLayout {
    let mut out = Vec::new();
    let m = 12.0;
    let g = 6.0;
    let portrait = w < 620.0;

    scrim(ui, w, h, portrait);
    brand(ui, m, m, accent);
    let card_w = if portrait {
        (w - 190.0 - 2.0 * m).clamp(150.0, 230.0)
    } else {
        238.0
    };
    player_card(
        ui,
        [w - m - card_w, m, card_w, 52.0],
        view,
        accent,
        &mut out,
    );

    let mw = if portrait {
        w - 2.0 * m
    } else {
        (w * 0.40).clamp(280.0, 400.0)
    };
    let top = m + 62.0;
    let bottom = h - m;
    let note_h = 16.0;
    let avail = bottom - top - note_h;
    let ph = (avail * 0.19).clamp(46.0, 64.0);
    let rh = ((avail - ph - 5.0 * g) / 5.0).clamp(30.0, 46.0);
    let block_h = ph + 5.0 * g + 5.0 * rh;
    let y0 = if portrait {
        bottom - note_h - block_h
    } else {
        top
    };

    let play = [m, y0, mw, ph];
    play_button(ui, play, view, accent, t);
    let cw = (mw - g) / 2.0;
    for (i, (hot, label)) in MENU.into_iter().enumerate() {
        let r = [
            m + (i % 2) as f32 * (cw + g),
            y0 + ph + g + (i / 2) as f32 * (rh + g),
            cw,
            rh,
        ];
        pixel_button(ui, r, hot, label, accent);
        out.push((r, hot));
    }
    if !matches!(view.play, PlayState::Installing(_)) {
        // First, so it wins any overlap.
        out.insert(0, (play, Hot::Play));
    }
    let note = format!("Native build 26.3  \u{2022}  {} played", view.played);
    centered(
        ui,
        Face::LauncherRegular,
        11.0,
        [m, y0 + block_h + 1.0, mw, note_h],
        rgb(MUTED),
        &note,
    );

    if let Some(error) = view.error
        && !matches!(view.play, PlayState::Installing(_))
    {
        let (ex, ey, ew) = if portrait {
            (m, y0 - 52.0, w - 2.0 * m)
        } else {
            // Under the menu, clear of the player model on the right.
            (m, (y0 + block_h + note_h + 6.0).min(bottom - 42.0), mw)
        };
        let r = [ex, ey, ew, 42.0];
        pixel_surface(ui, r, 0xd05050, 0.0, 0.0);
        centered(ui, Face::LauncherRegular, 12.0, r, rgb(0xffb4b4), error);
    }

    // The player model takes the free space beside (or above) the menu, with
    // the player's name on a plate above it.
    let tag_h = 26.0;
    let avatar = if portrait {
        let free = y0 - 8.0 - top - tag_h - if view.error.is_some() { 52.0 } else { 0.0 };
        let ah = free.min(460.0);
        let aw = (ah * 0.55).min(w - 2.0 * m);
        (ah >= 120.0).then_some([(w - aw) / 2.0, top + tag_h, aw, ah])
    } else {
        let aw = (w * 0.22).clamp(150.0, 280.0);
        let room = h - top - m - tag_h;
        let ah = room.min(aw * 2.0);
        Some([w - m - aw - 10.0, top + tag_h + (room - ah) / 2.0, aw, ah])
    };
    if let Some([ax, ay, aw, _]) = avatar {
        name_plate(
            ui,
            [ax, ay - tag_h + 2.0, aw, tag_h - 6.0],
            view.player,
            accent,
        );
    }

    HomeLayout {
        avatar,
        targets: out,
    }
}

// ------------------------------------------------------------ first-run setup

/// The first-run question about a custom background, over a dimmed launcher.
/// Returns the rectangles of "Select Custom Background" and "I'm not
/// interested", in that order.
pub fn background_setup(ui: &mut Ui, w: f32, h: f32, accent: u32) -> [[f32; 4]; 2] {
    fill(ui, 0.0, 0.0, w, h, tint(INK, 215));
    let cw = (w - 32.0).clamp(240.0, 440.0);
    let ch = 214.0;
    let card = [(w - cw) / 2.0, (h - ch) / 2.0, cw, ch];
    pixel_surface(ui, card, accent, 0.1, 0.35);
    let title = ui.fit_text(
        Face::Display,
        18.0,
        "Do you support a custom background?",
        cw - 32.0,
    );
    centered(
        ui,
        Face::Display,
        18.0,
        [card[0], card[1] + 20.0, cw, 28.0],
        rgb(TEXT),
        &title,
    );
    centered(
        ui,
        Face::LauncherRegular,
        12.0,
        [card[0], card[1] + 52.0, cw, 18.0],
        rgb(MUTED),
        "You can change it later in Settings.",
    );
    let bw = cw - 40.0;
    let pick = [card[0] + 20.0, card[1] + 88.0, bw, 46.0];
    let skip = [card[0] + 20.0, card[1] + 146.0, bw, 46.0];
    pixel_surface(ui, pick, accent, 0.8, 0.5);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        pick,
        rgb(0xffffff),
        "Select Custom Background",
    );
    pixel_surface(ui, skip, accent, 0.0, 0.0);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        skip,
        rgb(TEXT),
        "I'm not interested",
    );
    [pick, skip]
}

/// First entry into the launcher: say plainly what this game is. Returns the
/// OK button.
pub fn edition_notice(ui: &mut Ui, w: f32, h: f32, accent: u32) -> [f32; 4] {
    fill(ui, 0.0, 0.0, w, h, tint(INK, 225));
    let cw = (w - 32.0).clamp(260.0, 460.0);
    let ch = 262.0;
    let card = [(w - cw) / 2.0, (h - ch) / 2.0, cw, ch];
    pixel_surface(ui, card, accent, 0.1, 0.35);
    centered(
        ui,
        Face::Display,
        18.0,
        [card[0], card[1] + 18.0, cw, 28.0],
        rgb(TEXT),
        "Important notice",
    );
    let lines = [
        "This is NOT the real Minecraft Java Edition.",
        "This is Minecraft RUST Edition.",
        "Only the names and the screen layout were",
        "changed to feel like Java Edition.",
        "The game itself runs on the Rust engine.",
    ];
    for (i, line) in lines.iter().enumerate() {
        let strong = i < 2;
        let face = if strong {
            Face::LauncherMedium
        } else {
            Face::LauncherRegular
        };
        let size = if strong { 14.0 } else { 12.5 };
        let text = ui.fit_text(face, size, line, cw - 24.0);
        centered(
            ui,
            face,
            size,
            [
                card[0] + 12.0,
                card[1] + 62.0 + i as f32 * 22.0,
                cw - 24.0,
                20.0,
            ],
            rgb(if strong { 0xffffff } else { MUTED }),
            &text,
        );
    }
    let ok = [card[0] + 20.0, card[1] + ch - 66.0, cw - 40.0, 46.0];
    pixel_surface(ui, ok, accent, 0.8, 0.5);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        ok,
        rgb(0xffffff),
        "OK, I understand",
    );
    ok
}

// ------------------------------------------------------------ launch screen

/// The least time the launch screen stays up, so the animation always reads.
pub const LAUNCH_MIN_SECS: f32 = 1.6;

/// How far the launch has come, 0..=1. It follows the clock up to the
/// minimum time but holds back at 85% until the game engine is really ready,
/// so the bar never claims more than the launcher knows.
pub fn launch_progress(elapsed: f32, engine_ready: bool) -> f32 {
    let t = (elapsed / LAUNCH_MIN_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t) * (1.0 - t);
    if engine_ready { eased } else { eased.min(0.85) }
}

/// A pixel-art rocket with a flickering exhaust, a glow and smoke, centred on
/// `cx` with its nose at `y`. A few dozen rectangles, no texture.
fn rocket(ui: &mut Ui, cx: f32, y: f32, t: f32, px: f32, fade: f32) {
    let a = |v: f32| (v * fade).clamp(0.0, 255.0) as u32;
    let x0 = (cx - 3.5 * px + (t * 0.9).sin() * 5.0).floor();
    let y0 = (y + (t * 2.0).sin() * 3.0).floor();
    let pulse = (t * 6.0).sin() * 0.5 + 0.5;
    for k in 0..4 {
        let r = 10.0 + k as f32 * 9.0 + pulse * 3.0;
        notched(
            ui,
            x0 + 3.5 * px - r,
            y0 + 13.0 * px - r * 0.5,
            r * 2.0,
            r * 1.4,
            3.0,
            tint(0xff9628, a(46.0 - k as f32 * 10.0)),
        );
    }
    for i in 0..8 {
        let age = (t * 0.9 + i as f32 / 8.0).fract();
        let size = (3.0 + age * 9.0).floor();
        let drift = ((i * 7 % 5) as f32 - 2.0) * age * 5.0;
        fill(
            ui,
            (x0 + 3.5 * px - size / 2.0 + drift).floor(),
            (y0 + 14.0 * px + age * 38.0).floor(),
            size,
            size,
            tint(0xc8c8cd, a((1.0 - age) * 110.0)),
        );
    }
    let flick = |phase: f32| 0.7 + 0.3 * (t * 17.0 + phase).sin().abs();
    for (col, len, phase) in [(2.0, 4.0, 0.0), (3.0, 6.0, 1.3), (4.0, 4.0, 2.1)] {
        let l = (len * flick(phase)).round();
        fill(
            ui,
            x0 + col * px,
            y0 + 12.0 * px,
            px,
            l * px * 0.8,
            tint(0xffbe28, a(255.0)),
        );
        fill(
            ui,
            x0 + col * px + 1.0,
            y0 + 12.0 * px,
            px - 2.0,
            l * px * 0.45,
            tint(0xfff5be, a(255.0)),
        );
    }
    const BODY: [&str; 12] = [
        "...R...", "..RRR..", "..WWW..", "..WBW..", "..WWW..", "..WWW..", ".RWWWR.", "RRWWWRR",
        "R.WWW.R", "..WWW..", "..GGG..", "..G.G..",
    ];
    for (row, line) in BODY.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let c = match ch {
                b'R' => 0xe03030,
                b'W' => 0xf0f0f4,
                b'B' => 0x4fc3f7,
                b'G' => 0x787882,
                _ => continue,
            };
            let c = if ch == b'W' && col == 4 { 0xbec0cd } else { c };
            fill(
                ui,
                x0 + col as f32 * px,
                y0 + row as f32 * px,
                px,
                px,
                tint(c, a(255.0)),
            );
        }
    }
}

/// The launch screen over the whole launcher: a fade to violet-black, rising
/// pixel particles, a pulsing glow, the two titles and a pixel progress bar.
/// Cheap by design: about 40 rectangles of particles and one bar.
pub fn launch_overlay(
    ui: &mut Ui,
    w: f32,
    h: f32,
    elapsed: f32,
    progress: f32,
    engine_ready: bool,
    accent: u32,
) {
    let fade = (elapsed / 0.3).clamp(0.0, 1.0);
    fill(ui, 0.0, 0.0, w, h, tint(INK, (fade * 244.0) as u32));
    // A soft glow behind the titles.
    let pulse = (elapsed * 2.4).sin() * 0.5 + 0.5;
    let (cx, cy) = (w / 2.0, h * 0.42);
    for k in 0..5 {
        let r = 70.0 + k as f32 * 34.0 + 10.0 * pulse;
        let alpha = ((18.0 - k as f32 * 3.0) * fade) as u32;
        notched(
            ui,
            cx - r * 1.6,
            cy - r * 0.55,
            r * 3.2,
            r * 1.1,
            8.0,
            tint(accent, alpha),
        );
    }
    // Purple pixel particles drifting up.
    for i in 0..36 {
        let speed = 0.10 + noise(i, 0x51) * 0.22;
        let phase = noise(i, 0x77);
        let y = h * (1.0 - (elapsed * speed + phase).fract());
        let x = w * noise(i, 0xa3) + (elapsed * 1.7 + i as f32).sin() * 6.0;
        let size = if i % 5 == 0 { 6.0 } else { 3.0 };
        let twinkle = 0.45 + 0.55 * (elapsed * 3.0 + i as f32 * 1.9).sin().abs();
        let colour = lerp(rgb(accent), rgb(0xffffff), noise(i, 0x19) * 0.5);
        fill(
            ui,
            (x / 3.0).floor() * 3.0,
            (y / 3.0).floor() * 3.0,
            size,
            size,
            (colour & 0x00ff_ffff) | (((150.0 * twinkle * fade) as u32) << 24),
        );
    }
    rocket(ui, cx, (cy - 175.0).max(8.0), elapsed, 4.0, fade);
    // Titles in block lettering.
    let title = "PLEASE WAIT";
    let p = ((w - 40.0) / (title.chars().count() as f32 * 6.0)).clamp(1.5, 4.0);
    let tx = (w - block_width(title, p)) / 2.0;
    let ty = cy - 7.0 * p - 6.0;
    let slide = (1.0 - fade) * 12.0;
    block_text(
        ui,
        title,
        tx + p * 0.5,
        ty + p * 0.5 + slide,
        p,
        tint(accent, (210.0 * fade) as u32),
    );
    block_text(
        ui,
        title,
        tx,
        ty + slide,
        p,
        tint(0xffffff, (255.0 * fade) as u32),
    );
    let sub = "RUST EDITION RUNNING";
    let sp = (p * 0.55).max(1.5);
    let sx = (w - block_width(sub, sp)) / 2.0;
    block_text(
        ui,
        sub,
        sx,
        ty + 7.0 * p + 14.0 + slide,
        sp,
        (lerp(rgb(accent), rgb(0xffffff), 0.55) & 0x00ff_ffff) | (((255.0 * fade) as u32) << 24),
    );
    // Progress bar: a pixel frame with cells filling left to right.
    let bw = (w - 64.0).clamp(160.0, 420.0);
    let bar = [(w - bw) / 2.0, cy + 7.0 * p + 40.0, bw, 22.0];
    pixel_surface(ui, bar, accent, 0.0, 0.25 * fade);
    let cells = 24;
    let cell = (bar[2] - 12.0) / cells as f32;
    let progress = progress.clamp(0.0, 1.0);
    for i in 0..cells {
        let lit = (i as f32 + 0.5) / cells as f32 <= progress;
        let sheen = ((elapsed * 14.0 - i as f32).rem_euclid(cells as f32) < 2.0) as u32;
        let colour = if lit {
            lerp(rgb(accent), rgb(0xffffff), 0.25 * sheen as f32)
        } else {
            tint(accent, 36)
        };
        fill(
            ui,
            bar[0] + 6.0 + i as f32 * cell,
            bar[1] + 6.0,
            cell - 2.0,
            bar[3] - 12.0,
            colour,
        );
    }
    let status = format!(
        "Please wait, Minecraft Rust Edition is running...  {:.0}%",
        progress * 100.0
    );
    let _ = engine_ready;
    centered(
        ui,
        Face::LauncherRegular,
        12.0,
        [bar[0], bar[1] + bar[3] + 8.0, bar[2], 18.0],
        rgb(MUTED),
        &status,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{HudAtlas, HudBatch};

    fn view(play: PlayState) -> HomeView<'static> {
        HomeView {
            player: "Steve",
            account_kind: "Offline",
            profile: 0,
            played: "0 h",
            play,
            error: None,
        }
    }

    fn layout(size: [u32; 2], play: PlayState) -> (HomeLayout, f32, f32) {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut batch = HudBatch::new(size);
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        (home(&mut ui, w, h, 0.0, GOLD, &view(play)), w, h)
    }

    /// Landscape phones, a tablet, a small screen and portrait.
    const SIZES: [[u32; 2]; 5] = [
        [2400, 1080],
        [1600, 720],
        [2560, 1600],
        [1280, 720],
        [1080, 2400],
    ];

    #[test]
    fn every_destination_is_on_screen_and_none_overlap() {
        let all = [
            Hot::Play,
            Hot::Account,
            Hot::Instances,
            Hot::Mods,
            Hot::Wardrobe,
            Hot::Packs,
            Hot::Shaders,
            Hot::Controls,
            Hot::Mouse,
            Hot::Settings,
            Hot::Worlds,
        ];
        for size in SIZES {
            let (layout, w, h) = layout(size, PlayState::Ready);
            for hot in all {
                assert!(
                    layout.targets.iter().any(|(_, x)| *x == hot),
                    "{size:?} lacks {hot:?}"
                );
            }
            // Play, the account chip and exactly the ten menu entries: no more.
            assert_eq!(layout.targets.len(), 2 + MENU.len(), "{size:?}");
            for (i, (a, ah)) in layout.targets.iter().enumerate() {
                assert!(
                    a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= w + 0.5 && a[1] + a[3] <= h + 0.5,
                    "{size:?} {ah:?} off screen: {a:?} in {w}x{h}"
                );
                for (b, bh) in &layout.targets[i + 1..] {
                    let overlap = a[0] < b[0] + b[2] - 0.5
                        && b[0] < a[0] + a[2] - 0.5
                        && a[1] < b[1] + b[3] - 0.5
                        && b[1] < a[1] + a[3] - 0.5;
                    assert!(!overlap, "{size:?} {ah:?} {a:?} overlaps {bh:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn play_cannot_be_tapped_while_installing() {
        let (layout, ..) = layout([2400, 1080], PlayState::Installing(0.4));
        assert!(layout.targets.iter().all(|(_, hot)| *hot != Hot::Play));
    }

    #[test]
    fn launch_progress_is_monotone_and_waits_for_the_engine() {
        let mut last = 0.0;
        for i in 0..=40 {
            let p = launch_progress(i as f32 * 0.05, true);
            assert!(p >= last && p <= 1.0);
            last = p;
        }
        assert_eq!(launch_progress(LAUNCH_MIN_SECS, true), 1.0);
        assert!(launch_progress(10.0, false) <= 0.85);
    }

    #[test]
    fn launch_overlay_draws_at_every_size() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            for t in [0.0, 0.4, 1.0, 2.0] {
                launch_overlay(&mut ui, w, h, t, launch_progress(t, true), true, GOLD);
            }
            assert!(!ui.batch_mut().vertices.is_empty());
        }
    }

    #[test]
    fn background_setup_has_two_buttons_on_screen() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let [pick, skip] = background_setup(&mut ui, w, h, GOLD);
            for r in [pick, skip] {
                assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= w && r[1] + r[3] <= h);
            }
            assert!(pick[1] + pick[3] <= skip[1], "buttons overlap at {size:?}");
        }
    }

    #[test]
    fn edition_notice_button_is_on_screen() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let ok = edition_notice(&mut ui, w, h, GOLD);
            assert!(ok[0] >= 0.0 && ok[1] >= 0.0 && ok[0] + ok[2] <= w && ok[1] + ok[3] <= h);
        }
    }
}
