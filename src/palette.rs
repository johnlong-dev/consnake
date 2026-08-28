use crate::types::{Rgb, Skin};

pub const VOID: Rgb = Rgb::new(5, 6, 11);
pub const DEEP: Rgb = Rgb::new(9, 12, 22);
pub const PANEL: Rgb = Rgb::new(14, 18, 34);
pub const GRID: Rgb = Rgb::new(24, 32, 58);
pub const GRID_DIM: Rgb = Rgb::new(16, 22, 40);

pub const CYAN: Rgb = Rgb::new(0, 246, 255);
pub const CYAN_HOT: Rgb = Rgb::new(180, 255, 255);
pub const CYAN_DIM: Rgb = Rgb::new(0, 80, 96);

pub const MAGENTA: Rgb = Rgb::new(255, 43, 214);
pub const MAGENTA_HOT: Rgb = Rgb::new(255, 180, 240);
pub const MAGENTA_DIM: Rgb = Rgb::new(90, 16, 72);

pub const GREEN: Rgb = Rgb::new(184, 255, 60);
pub const GREEN_DIM: Rgb = Rgb::new(32, 72, 18);

pub const GOLD: Rgb = Rgb::new(255, 209, 102);
pub const GOLD_DIM: Rgb = Rgb::new(92, 64, 16);

pub const RED: Rgb = Rgb::new(255, 51, 102);
pub const RED_DIM: Rgb = Rgb::new(80, 12, 28);

pub const ORANGE: Rgb = Rgb::new(255, 122, 36);
pub const ICE: Rgb = Rgb::new(200, 230, 255);
pub const WHITE: Rgb = Rgb::new(232, 244, 255);
pub const MUTED: Rgb = Rgb::new(107, 122, 153);
pub const DIM: Rgb = Rgb::new(48, 56, 78);

#[derive(Clone, Copy, Debug)]
pub struct SkinPalette {
    pub head: Rgb,
    pub head_hot: Rgb,
    pub body_a: Rgb,
    pub body_b: Rgb,
    pub trail: Rgb,
    pub glow: Rgb,
    pub eye: Rgb,
    pub accent: Rgb,
}

impl Skin {
    pub fn palette(self) -> SkinPalette {
        match self {
            Skin::Cyanwire => SkinPalette {
                head: CYAN_HOT,
                head_hot: WHITE,
                body_a: CYAN,
                body_b: Rgb::new(0, 140, 200),
                trail: CYAN_DIM,
                glow: Rgb::new(0, 90, 110),
                eye: MAGENTA,
                accent: CYAN,
            },
            Skin::Venom => SkinPalette {
                head: MAGENTA_HOT,
                head_hot: WHITE,
                body_a: MAGENTA,
                body_b: Rgb::new(180, 20, 160),
                trail: MAGENTA_DIM,
                glow: Rgb::new(90, 0, 70),
                eye: CYAN,
                accent: MAGENTA,
            },
            Skin::Matrix => SkinPalette {
                head: Rgb::new(220, 255, 180),
                head_hot: WHITE,
                body_a: GREEN,
                body_b: Rgb::new(40, 160, 50),
                trail: GREEN_DIM,
                glow: Rgb::new(20, 70, 20),
                eye: GOLD,
                accent: GREEN,
            },
            Skin::Solar => SkinPalette {
                head: Rgb::new(255, 240, 180),
                head_hot: WHITE,
                body_a: GOLD,
                body_b: ORANGE,
                trail: GOLD_DIM,
                glow: Rgb::new(100, 40, 0),
                eye: RED,
                accent: GOLD,
            },
            Skin::Ghost => SkinPalette {
                head: WHITE,
                head_hot: ICE,
                body_a: ICE,
                body_b: Rgb::new(120, 160, 210),
                trail: Rgb::new(40, 56, 80),
                glow: Rgb::new(50, 70, 100),
                eye: CYAN,
                accent: ICE,
            },
        }
    }
}

pub fn food_color(kind: crate::types::FoodKind, pulse: f32) -> Rgb {
    use crate::types::FoodKind::*;
    let t = 0.55 + 0.45 * pulse;
    match kind {
        Byte => CYAN.scale(t).add(CYAN_HOT.scale(0.25 * pulse)),
        Cluster => GOLD.scale(t).add(WHITE.scale(0.2 * pulse)),
        Core => MAGENTA.scale(t).add(MAGENTA_HOT.scale(0.35 * pulse)),
        Volt => GREEN.scale(t).add(WHITE.scale(0.2 * pulse)),
    }
}

pub fn power_color(kind: crate::types::PowerKind) -> Rgb {
    match kind {
        crate::types::PowerKind::Ghost => ICE,
        crate::types::PowerKind::Magnet => GOLD,
        crate::types::PowerKind::Overclock => MAGENTA,
        crate::types::PowerKind::Fork => GREEN,
    }
}

/// Rainbow hue 0..1 → neon rgb.
pub fn neon_hue(h: f32) -> Rgb {
    let h = ((h % 1.0) + 1.0) % 1.0;
    let s = 0.95;
    let v = 1.0;
    hsv(h, s, v)
}

pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let h = ((h % 1.0) + 1.0) % 1.0 * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Rgb::new((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn scanline_mul(y: i32) -> f32 {
    if y % 4 == 3 {
        0.72
    } else if y % 2 == 1 {
        0.90
    } else {
        1.0
    }
}
