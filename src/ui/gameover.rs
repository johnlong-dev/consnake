use crate::game::World;
use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::types::rank_for;

use super::chrome::{self, ch_len};

pub fn paint_gameover(
    fb: &mut Framebuf,
    world: &World,
    initials: &str,
    entering: bool,
    t: f32,
    placed: usize,
    name_slot: usize,
) {
    fb.dim_rect(0, 0, fb.cols as i32, fb.rows as i32, 0.24);

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let pw = (cols - 4).clamp(30, 56);
    let ph = if entering {
        if rows >= 26 {
            16
        } else {
            13
        }
    } else if rows >= 24 {
        12
    } else {
        10
    };
    let ph = ph.min(rows - 2).max(8);
    let px = (cols - pw) / 2;
    let py = (rows - ph) / 2;
    let pulse = 0.4 + 0.6 * (t * 5.0).sin().abs();
    let border = RED.lerp(MAGENTA, pulse * 0.5);

    chrome::titled_rect(fb, px, py, pw, ph, "SYS.FAULT", border, Some(VOID), true);
    chrome::corner_ticks(fb, px, py, pw, ph, MAGENTA_DIM, Some(VOID));

    let title = glitch_lost(t);
    chrome::center(
        fb,
        py + 1,
        &title,
        RED.lerp(MAGENTA, 0.35 + 0.25 * pulse),
        Some(VOID),
        true,
    );

    let reason = world.death.map(|d| d.label()).unwrap_or("CONNECTION LOST");
    chrome::center(fb, py + 2, reason, MUTED, Some(VOID), false);

    chrome::scan_rule(fb, py + 3, t, RED.lerp(DIM, 0.5));

    chrome::center(
        fb,
        py + 4,
        &format!(
            "SCORE {:06}    LEN {:03}    PEAK x{}",
            world.score,
            world.body.len(),
            world.combo_peak
        ),
        GOLD,
        Some(VOID),
        true,
    );
    chrome::center(
        fb,
        py + 5,
        &format!(
            "RANK  {}    BOARD #{}    {}",
            rank_for(world.score),
            placed.max(1),
            world.mode.name()
        ),
        CYAN,
        Some(VOID),
        false,
    );

    if entering {
        chrome::center(
            fb,
            py + 7,
            "TAG YOUR RUN  ·  UP/DOWN  LEFT/RIGHT  ENTER",
            MUTED,
            Some(VOID),
            false,
        );
        paint_initials(fb, py + 8, initials, name_slot, t, ph >= 13);
    } else {
        chrome::center(
            fb,
            py + ph - 3,
            "R  RECONNECT      ENTER  TITLE      Q  DISCONNECT",
            MUTED,
            Some(VOID),
            false,
        );
    }
}

fn glitch_lost(t: f32) -> String {
    let burst_id = (t * 11.0).floor();
    let h = chrome::hash01(burst_id, 1.7);
    if h < 0.72 {
        "CONNECTION LOST".into()
    } else if h < 0.82 {
        "C0NNECTION LOST".into()
    } else if h < 0.90 {
        "C0NN3CT10N L0ST".into()
    } else if h < 0.96 {
        "C0N N3CT10N L0ST".into()
    } else {
        "C0NN#CT10N L0ST".into()
    }
}

fn paint_initials(
    fb: &mut Framebuf,
    y: i32,
    initials: &str,
    name_slot: usize,
    t: f32,
    roomy: bool,
) {
    let mut chars: Vec<char> = initials.chars().collect();
    while chars.len() < 3 {
        chars.push('A');
    }
    chars.truncate(3);
    let slot = name_slot.min(2);
    let pulse = 0.5 + 0.5 * (t * 6.0).sin().abs();

    if roomy {
        let box_w = 5;
        let gap = 2;
        let total = 3 * box_w + 2 * gap;
        let start = (fb.cols as i32 - total) / 2;
        for i in 0..3 {
            let selected = i == slot;
            let x = start + i as i32 * (box_w + gap);
            let border = if selected {
                CYAN.lerp(GOLD, pulse)
            } else {
                DIM
            };
            let bg = if selected { Some(PANEL) } else { Some(VOID) };
            if selected {
                chrome::drect(fb, x, y, box_w, 3, border, bg);
            } else {
                chrome::rect(fb, x, y, box_w, 3, border, bg);
            }
            let ch_fg = if selected {
                GOLD.lerp(WHITE, pulse)
            } else {
                MUTED
            };
            chrome::put(fb, x + 2, y + 1, chars[i], ch_fg, bg, selected);
        }
        let caret_x = start + slot as i32 * (box_w + gap) + 2;
        let caret = if (t * 6.0).sin() > 0.0 { '▲' } else { ' ' };
        chrome::put(fb, caret_x, y + 3, caret, CYAN, Some(VOID), true);
    } else {
        let mut parts = Vec::new();
        for i in 0..3 {
            if i == slot {
                parts.push(format!("[{}]", chars[i]));
            } else {
                parts.push(format!(" {} ", chars[i]));
            }
        }
        let block = parts.join(" ");
        let total = ch_len(&block);
        let start = (fb.cols as i32 - total) / 2;
        let mut x = start;
        for i in 0..3 {
            let selected = i == slot;
            let s = if selected {
                format!("[{}]", chars[i])
            } else {
                format!(" {} ", chars[i])
            };
            let fg = if selected {
                GOLD.lerp(WHITE, pulse)
            } else {
                MUTED
            };
            let bg = if selected { Some(PANEL) } else { Some(VOID) };
            chrome::puts(fb, x, y, &s, fg, bg, selected);
            x += ch_len(&s) + 1;
        }
        let caret_x = start + slot as i32 * 4 + 1;
        let caret = if (t * 6.0).sin() > 0.0 { '▲' } else { ' ' };
        chrome::put(fb, caret_x, y + 1, caret, CYAN, Some(VOID), true);
    }
}
