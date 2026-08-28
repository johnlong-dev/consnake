use crate::game::World;
use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::types::{Layout, PowerKind, Skin};

use super::chrome::{self, ch_len};

pub fn paint_hud(
    fb: &mut Framebuf,
    world: &World,
    layout: &Layout,
    skin: Skin,
    best: u64,
    muted: bool,
) {
    let pal = skin.palette();
    let w = fb.cols as i32;
    let hud_h = layout.hud_rows.max(2) as i32;
    let fy = fb.rows as i32 - layout.footer_rows.max(1) as i32;

    for r in 0..hud_h {
        chrome::fill_overlay(fb, 0, r, w, 1, ' ', WHITE, Some(VOID));
    }
    chrome::fill_overlay(fb, 0, fy, w, 1, ' ', WHITE, Some(VOID));

    chrome::put(fb, 0, 0, '▌', pal.accent, Some(VOID), false);
    chrome::put(fb, w - 1, 0, '▐', pal.accent, Some(VOID), false);
    chrome::put(fb, 0, 1, '▌', CYAN_DIM, Some(VOID), false);
    chrome::put(fb, w - 1, 1, '▐', CYAN_DIM, Some(VOID), false);

    let combo_col = if world.combo >= 8 {
        MAGENTA_HOT
    } else if world.combo >= 4 {
        GOLD
    } else if world.combo >= 2 {
        CYAN
    } else {
        DIM
    };

    paint_hud_top(fb, world, best, muted, combo_col);
    paint_hud_mid(fb, world, pal.accent, combo_col);
    paint_hud_foot(fb, world, fy);
}

fn paint_hud_top(
    fb: &mut Framebuf,
    world: &World,
    best: u64,
    muted: bool,
    combo_col: crate::types::Rgb,
) {
    let w = fb.cols as i32;
    chrome::puts(fb, 2, 0, "CON", MAGENTA, Some(VOID), true);
    chrome::puts(fb, 5, 0, "SNAKE", CYAN, Some(VOID), true);

    let mut x = 12;
    chrome::put(fb, x, 0, '│', DIM, Some(VOID), false);
    x += 2;
    chrome::puts(fb, x, 0, "SCORE", MUTED, Some(VOID), false);
    x += 6;
    let score = format!("{:06}", world.score);
    chrome::puts(fb, x, 0, &score, GOLD, Some(VOID), true);
    x += 6;

    let mut rx = w - 2;
    if muted {
        let m = "MUTE";
        rx -= ch_len(m);
        chrome::puts(fb, rx, 0, m, DIM, Some(VOID), false);
        rx -= 2;
    }

    let combo = if world.combo >= 2 {
        format!("COMBO x{}", world.combo)
    } else {
        "COMBO  —".into()
    };
    let cw = ch_len(&combo);
    rx -= cw;
    if rx > x + 1 {
        chrome::puts(fb, rx, 0, &combo, combo_col, Some(VOID), world.combo >= 2);
        if rx - 2 > x {
            chrome::put(fb, rx - 2, 0, '│', DIM, Some(VOID), false);
        }
    }

    let best_s = format!("BEST {:06}", best);
    let bw = ch_len(&best_s);
    if x + bw + 4 < rx - 2 {
        x += 1;
        chrome::put(fb, x, 0, '│', DIM, Some(VOID), false);
        x += 2;
        chrome::puts(fb, x, 0, &best_s, MUTED, Some(VOID), false);
    }
}

fn paint_hud_mid(
    fb: &mut Framebuf,
    world: &World,
    accent: crate::types::Rgb,
    combo_col: crate::types::Rgb,
) {
    let w = fb.cols as i32;
    let mut x = 2;
    chrome::puts(fb, x, 1, world.mode.name(), accent, Some(VOID), true);
    x += ch_len(world.mode.name()) + 2;

    chrome::puts(fb, x, 1, "LEN", DIM, Some(VOID), false);
    x += 4;
    chrome::puts(
        fb,
        x,
        1,
        &format!("{:03}", world.body.len()),
        WHITE,
        Some(VOID),
        false,
    );
    x += 4;

    let bar_w = if w >= 100 {
        22
    } else if w >= 80 {
        16
    } else {
        10
    };
    if x + bar_w + 4 < w - 2 {
        let bracket = if world.combo >= 2 {
            combo_col.lerp(DIM, 0.25)
        } else {
            DIM
        };
        chrome::put(fb, x, 1, '[', bracket, Some(VOID), false);
        let frac = if world.combo > 0 {
            (world.combo_t / 2.55).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let fill = (frac * bar_w as f32) as i32;
        for i in 0..bar_w {
            let on = i < fill;
            let heat = i as f32 / bar_w.max(1) as f32;
            let fg = if on {
                if heat < 0.34 {
                    CYAN
                } else if heat < 0.66 {
                    GOLD
                } else {
                    MAGENTA.lerp(RED, (heat - 0.66) / 0.34)
                }
            } else {
                DIM
            };
            chrome::put(
                fb,
                x + 1 + i,
                1,
                if on { '█' } else { '░' },
                if on { fg } else { DIM },
                Some(VOID),
                on,
            );
        }
        chrome::put(fb, x + 1 + bar_w, 1, ']', bracket, Some(VOID), false);
        x += bar_w + 4;
    }

    let compact = w < 84;
    for p in &world.active {
        if x >= w - 3 {
            break;
        }
        let name = if compact {
            format!("{} {:0.1}", power_tag(p.kind), p.t)
        } else {
            format!("{} {:0.1}s", p.kind.name(), p.t)
        };
        let nw = ch_len(&name);
        if x + nw >= w - 2 {
            break;
        }
        chrome::puts(fb, x, 1, &name, power_color(p.kind), Some(VOID), true);
        x += nw + 2;
    }
}

fn paint_hud_foot(fb: &mut Framebuf, world: &World, fy: i32) {
    let hint = match world.mode {
        crate::types::Mode::Classic => "WRAP WALLS  ·  CHAIN COMBOS  ·  P PAUSE",
        crate::types::Mode::Firewall => "SOLID WALLS  ·  DON'T CLIP  ·  P PAUSE",
        crate::types::Mode::Heist => "ROOM SHRINKS  ·  HUNT THE CORE  ·  P PAUSE",
        crate::types::Mode::Overload => "PORTALS + HUNTERS  ·  GHOST TO PHASE  ·  P PAUSE",
    };
    chrome::center(fb, fy, hint, DIM, Some(VOID), false);
    chrome::put(fb, 0, fy, '▌', CYAN_DIM, Some(VOID), false);
    chrome::put(fb, fb.cols as i32 - 1, fy, '▐', CYAN_DIM, Some(VOID), false);
}

fn power_tag(kind: PowerKind) -> &'static str {
    match kind {
        PowerKind::Ghost => "GH",
        PowerKind::Magnet => "MG",
        PowerKind::Overclock => "OC",
        PowerKind::Fork => "FK",
    }
}
