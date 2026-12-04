//! Pixel-art voice chat icons (microphone, speaker, eye, plug, group) drawn
//! from small 16 x 16 bitmaps with plain rectangles, so the menu and the
//! in-game indicators look the same and need no texture. The artwork is
//! our own: a lilac / mint / coral palette on translucent plates.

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
/// The idle icon colour: soft lilac.
pub const LIGHT: u32 = 0xFFFDB5C4; // rgba(196, 181, 253)
/// Talking: mint.
pub const GREEN: u32 = 0xFFD4EA5E; // rgba(94, 234, 212)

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

/// The in-game badge: a translucent plate with the microphone. Muted (or
/// voice off) shows the coral slash; talking glows mint.
pub const BADGE: f32 = 20.0;

pub fn draw_badge(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    muted: bool,
    talking: bool,
) {
    batch.fill(atlas, x, y, BADGE, BADGE, rgba(10, 10, 16, 120));
    let edge = if muted {
        RED
    } else if talking {
        GREEN
    } else {
        rgba(196, 181, 253, 90)
    };
    batch.fill(atlas, x, y, BADGE, 1.0, edge);
    batch.fill(atlas, x, y + BADGE - 1.0, BADGE, 1.0, edge);
    batch.fill(atlas, x, y, 1.0, BADGE, edge);
    batch.fill(atlas, x + BADGE - 1.0, y, 1.0, BADGE, edge);
    let col = if talking && !muted { GREEN } else { LIGHT };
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

#[cfg(test)]
mod tests {
    use super::*;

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
