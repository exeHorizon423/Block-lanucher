//! Pixel-art voice chat icons (microphone, speaker, eye, plug, group) drawn
//! from small 16 x 16 bitmaps with plain rectangles, so the menu and the
//! in-game indicators look the same and need no texture. The artwork is
//! our own: white icons on black translucent plates, with a red slash
//! when muted.

use crate::hud::{HudAtlas, HudBatch, rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceIcon {
    Mic,
    Speaker,
    Eye,
    /// "Not connected" / "voice chat not installed".
    Plug,
    Group,
}

/// Muted, disabled: coral red.
pub const RED: u32 = 0xFF6363FF; // rgba(255, 99, 99)
/// The idle icon colour: light grey.
pub const LIGHT: u32 = 0xFFDCDCDC; // rgba(220, 220, 220)
/// Talking: bright white.
pub const GREEN: u32 = 0xFFFFFFFF;
/// Microphone open (not muted): green.
pub const MIC_ON: u32 = 0xFF64DC50; // rgba(80, 220, 100)
/// Microphone muted: red.
pub const MIC_OFF: u32 = 0xFF4646F0; // rgba(240, 70, 70)

const MIC: [&str; 16] = [
    "......####......",
    ".....######.....",
    ".....######.....",
    ".....######.....",
    ".....######.....",
    ".....######.....",
    "..#..######..#..",
    "..#..######..#..",
    "..##.######.##..",
    "...##.####.##...",
    "....########....",
    "......####......",
    ".......##.......",
    ".......##.......",
    ".....######.....",
    "................",
];

const SPEAKER: [&str; 16] = [
    "................",
    "................",
    ".......#........",
    "......##...#....",
    ".....###....#...",
    ".#####.#..#..#..",
    ".#####.#...#.#..",
    ".#####.#...#.#..",
    ".#####.#..#..#..",
    ".....###....#...",
    "......##...#....",
    ".......#........",
    "................",
    "................",
    "................",
    "................",
];

const EYE: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "....########....",
    "..##........##..",
    ".#....####....#.",
    "#....######....#",
    ".#....####....#.",
    "..##........##..",
    "....########....",
    "................",
    "................",
    "................",
    "................",
];

const PLUG: [&str; 16] = [
    "................",
    "................",
    "....##....##....",
    "....##....##....",
    "....##....##....",
    "..############..",
    "..############..",
    "..############..",
    "...##########...",
    "....########....",
    ".....######.....",
    "......####......",
    "......####......",
    ".......##.......",
    ".......##.......",
    "................",
];

const GROUP: [&str; 16] = [
    "................",
    "....####........",
    "...######..###..",
    "...######.#####.",
    "...######.#####.",
    "....####...###..",
    "..########.####.",
    ".##########.####",
    ".##########.....",
    ".##########.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

fn bitmap(icon: VoiceIcon) -> &'static [&'static str; 16] {
    match icon {
        VoiceIcon::Mic => &MIC,
        VoiceIcon::Speaker => &SPEAKER,
        VoiceIcon::Eye => &EYE,
        VoiceIcon::Plug => &PLUG,
        VoiceIcon::Group => &GROUP,
    }
}

/// Draws `icon` with its top-left at `(x, y)`. `off` adds the coral slash
/// ("muted" / "disabled"). `color` is the icon's own colour.
pub fn draw(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    icon: VoiceIcon,
    x: f32,
    y: f32,
    scale: f32,
    color: u32,
    off: bool,
) {
    let s = scale;
    for (row, line) in bitmap(icon).iter().enumerate() {
        let mut col = 0;
        let bytes = line.as_bytes();
        while col < 16 {
            if bytes[col] == b'#' {
                let start = col;
                while col < 16 && bytes[col] == b'#' {
                    col += 1;
                }
                batch.fill(
                    atlas,
                    x + start as f32 * s,
                    y + row as f32 * s,
                    (col - start) as f32 * s,
                    s,
                    color,
                );
            } else {
                col += 1;
            }
        }
    }
    if off {
        // A coral diagonal from the top right to the bottom left, over a
        // dark edge so it reads on any background.
        let shade = rgba(0, 0, 0, 170);
        for i in 0..14 {
            let d = i as f32;
            batch.fill(
                atlas,
                x + (15.0 - d) * s,
                y + (1.0 + d) * s,
                2.0 * s,
                2.0 * s,
                shade,
            );
        }
        for i in 0..14 {
            let d = i as f32;
            batch.fill(
                atlas,
                x + (14.0 - d) * s,
                y + (1.0 + d) * s,
                2.0 * s,
                2.0 * s,
                RED,
            );
        }
    }
}

/// The in-game badge: a black translucent plate with the microphone. Muted
/// (or voice off) shows the red slash and edge; talking turns white.
pub const BADGE: f32 = 20.0;

pub fn draw_badge(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    muted: bool,
    talking: bool,
) {
    batch.fill(atlas, x, y, BADGE, BADGE, rgba(0, 0, 0, 140));
    // Not muted is always green, muted always red; talking is brighter.
    let edge = if muted {
        MIC_OFF
    } else if talking {
        0xFF8CFF78
    } else {
        MIC_ON
    };
    batch.fill(atlas, x, y, BADGE, 1.0, edge);
    batch.fill(atlas, x, y + BADGE - 1.0, BADGE, 1.0, edge);
    batch.fill(atlas, x, y, 1.0, BADGE, edge);
    batch.fill(atlas, x + BADGE - 1.0, y, 1.0, BADGE, edge);
    let col = if muted {
        MIC_OFF
    } else if talking {
        0xFF8CFF78
    } else {
        MIC_ON
    };
    draw(
        batch,
        atlas,
        VoiceIcon::Mic,
        x + 2.0,
        y + 2.0,
        1.0,
        col,
        muted,
    );
}

/// Height of one head in the group column, with its gap.
pub const HEAD_STEP: f32 = 22.0;

/// Top-left of the group heads column for a saved fractional position,
/// kept fully on screen for `count` heads.
pub fn heads_origin(fx: f32, fy: f32, w: f32, h: f32, count: usize) -> (f32, f32) {
    let col_h = HEAD_STEP * count.max(1) as f32;
    let x = (fx * w).clamp(2.0, (w - 20.0).max(2.0));
    let y = (fy * h).clamp(2.0, (h - col_h).max(2.0));
    (x, y)
}

/// Top-left of the microphone badge for a saved fractional position.
pub fn badge_origin(fx: f32, fy: f32, w: f32, h: f32) -> (f32, f32) {
    (
        (fx * w).clamp(0.0, (w - BADGE).max(0.0)),
        (fy * h).clamp(0.0, (h - BADGE).max(0.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_positions_stay_on_screen() {
        let (x, y) = heads_origin(1.0, 1.0, 400.0, 200.0, 4);
        assert!(x <= 380.0 && y <= 200.0 - 88.0);
        let (x, y) = badge_origin(2.0, -1.0, 400.0, 200.0);
        assert!(x <= 380.0 && y == 0.0);
    }

    #[test]
    fn every_bitmap_is_16_by_16() {
        for icon in [
            VoiceIcon::Mic,
            VoiceIcon::Speaker,
            VoiceIcon::Eye,
            VoiceIcon::Plug,
            VoiceIcon::Group,
        ] {
            let map = bitmap(icon);
            for line in map {
                assert_eq!(line.len(), 16, "{icon:?}: {line}");
                assert!(line.bytes().all(|b| b == b'#' || b == b'.'));
            }
            assert!(map.iter().any(|l| l.contains('#')));
        }
    }
}
