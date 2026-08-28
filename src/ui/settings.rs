use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::types::{Mode, Skin, Speed};

use super::chrome;
use super::SETTINGS_ITEMS;

pub fn paint_settings(
    fb: &mut Framebuf,
    idx: usize,
    mode: Mode,
    skin: Skin,
    speed: Speed,
    crt: bool,
    particles: bool,
    shake: bool,
    t: f32,
) {
    chrome::backdrop(fb, t);
    chrome::screen_chrome(fb, "CONFIG", "ESC", "LEFT/RIGHT CYCLE", "ENTER BACK", CYAN);

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let start = if rows >= 24 {
        chrome::center(fb, 2, "CONFIGURE THE PIPE", CYAN, None, true);
        chrome::scan_rule(fb, 3, t, CYAN);
        5
    } else {
        chrome::scan_rule(fb, 2, t, CYAN);
        3
    };

    let vals = [
        mode.name().to_string(),
        skin.name().to_string(),
        speed.name().to_string(),
        onoff(crt),
        onoff(particles),
        onoff(shake),
    ];
    let idx = idx.min(SETTINGS_ITEMS.len().saturating_sub(1));
    let step = if rows >= 26 { 2 } else { 1 };

    for (i, name) in SETTINGS_ITEMS.iter().enumerate() {
        let row = start + i as i32 * step;
        if row >= rows - 3 {
            break;
        }
        let selected = i == idx;
        let prefix = if selected { "▸ " } else { "  " };
        let label = format!("{prefix}{name:<10}  ⟨ {} ⟩", vals[i]);
        let fg = if selected {
            CYAN_HOT.lerp(WHITE, 0.3 * (t * 5.0).sin().abs())
        } else {
            MUTED
        };
        let bg = if selected { Some(PANEL) } else { None };
        chrome::center(fb, row, &label, fg, bg, selected);
    }

    let hint_row = start + SETTINGS_ITEMS.len() as i32 * step + 1;
    if hint_row < rows - 2 {
        let hint = match SETTINGS_ITEMS[idx] {
            "MODE" => mode.tagline(),
            "SKIN" => "wire palette for the worm",
            "SPEED" => "step period · chill / normal / insane",
            "CRT" => "scanlines and phosphor",
            "PARTICLES" => "sparks, debris, rain",
            "SHAKE" => "impact punch on hits",
            _ => "",
        };
        chrome::center(fb, hint_row, hint, DIM.lerp(MUTED, 0.6), None, false);
    }

    if cols >= 80 && rows >= 22 {
        let pal = skin.palette();
        let swy = fb.px_h() - 8;
        let swx = fb.px_w() / 2 - 16;
        for i in 0..32 {
            let u = i as f32 / 32.0;
            fb.set_px(swx + i, swy, pal.body_a.lerp(pal.body_b, u));
            fb.set_px(swx + i, swy + 1, pal.glow);
        }
    }
}

fn onoff(v: bool) -> String {
    if v {
        "ON".into()
    } else {
        "OFF".into()
    }
}
