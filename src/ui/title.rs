use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::types::{Mode, Skin};

use super::chrome;
use super::TITLE_ITEMS;

const LOGO: [&str; 6] = [
    r"  ██████╗ ██████╗ ███╗   ██╗███████╗███╗   ██╗ █████╗ ██╗  ██╗███████╗",
    r" ██╔════╝██╔═══██╗████╗  ██║██╔════╝████╗  ██║██╔══██╗██║ ██╔╝██╔════╝",
    r" ██║     ██║   ██║██╔██╗ ██║███████╗██╔██╗ ██║███████║█████╔╝ █████╗  ",
    r" ██║     ██║   ██║██║╚██╗██║╚════██║██║╚██╗██║██╔══██║██╔═██╗ ██╔══╝  ",
    r" ╚██████╗╚██████╔╝██║ ╚████║███████║██║ ╚████║██║  ██║██║  ██╗███████╗",
    r"  ╚═════╝ ╚═════╝ ╚═╝  ╚═══╝╚══════╝╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝",
];

const LOGO_SM: [&str; 3] = [
    r"╔═╗╔═╗╔╗╔ ╔═╗╔╗╔╔═╗╦╔═╔═╗",
    r"║  ║ ║║║║ ╚═╗║║║╠═╣╠╩╗║╣ ",
    r"╚═╝╚═╝╝╚╝ ╚═╝╝╚╝╩ ╩╩ ╩╚═╝",
];

pub fn paint_title(fb: &mut Framebuf, t: f32, menu_idx: usize, mode: Mode, skin: Skin, best: u64) {
    // Demo snake is already in the pixel layer — dim, never wipe.
    fb.dim_rect(0, 0, fb.cols as i32, fb.rows as i32, 0.40);
    chrome::pixel_scan(fb, t, 1.0);
    fb.vignette(0.28);
    if chrome::hash01((t * 9.0).floor(), 4.4) > 0.94 {
        fb.glitch_rows(t, 0.12);
    }

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    chrome::screen_chrome(
        fb,
        "CONSNAKE",
        "v2.0.26",
        &format!("BEST {:06}", best),
        if cols >= 72 {
            "WASD / ARROWS   ENTER   M MUTE MUSIC   Q QUIT"
        } else {
            "WASD  ENTER  Q"
        },
        CYAN.lerp(MAGENTA, 0.12 + 0.08 * (t * 1.4).sin()),
    );

    let use_big = cols >= 74;
    let logo: &[&str] = if use_big { &LOGO } else { &LOGO_SM };
    let logo_top = if rows >= 28 { 3 } else { 2 };

    for (i, line) in logo.iter().enumerate() {
        let wave = (t * 3.0 + i as f32 * 0.45).sin() * 0.5 + 0.5;
        let burst = chrome::hash01((t * 7.5).floor(), i as f32) > 0.84;
        let fg = if burst && i % 2 == 0 {
            MAGENTA.lerp(CYAN_HOT, wave)
        } else {
            CYAN.lerp(MAGENTA, wave * 0.55).lerp(WHITE, 0.15 * wave)
        };
        let jitter = if (t * 9.0 + i as f32).sin() > 0.92 {
            1
        } else {
            0
        };
        let glitched = chrome::glitch_chars(line, t, i as f32, 0.38);
        chrome::center(
            fb,
            logo_top + i as i32,
            &chrome::shift(&glitched, jitter),
            fg,
            None,
            true,
        );
    }

    let tag_row = logo_top + logo.len() as i32 + 1;
    let tag = if cols >= 64 {
        "BREACH THE GRID  ·  ♫ GRID BREACH  ·  DON'T GET CAUGHT"
    } else if cols >= 50 {
        "BREACH THE GRID  ·  DON'T GET CAUGHT"
    } else {
        "♫ GRID BREACH"
    };
    chrome::center(
        fb,
        tag_row,
        tag,
        MUTED.lerp(CYAN, 0.35 + 0.25 * (t * 2.0).sin()),
        None,
        false,
    );

    let sep_row = tag_row + 1;
    if sep_row + 1 < rows - 2 {
        chrome::scan_rule(fb, sep_row, t, CYAN);
    }

    let step = if rows >= 32 { 2 } else { 1 };
    let menu_top = sep_row + 1;
    let menu_idx = menu_idx.min(TITLE_ITEMS.len().saturating_sub(1));

    for (i, item) in TITLE_ITEMS.iter().enumerate() {
        let row = menu_top + i as i32 * step;
        if row >= rows - 2 {
            break;
        }
        let selected = i == menu_idx;
        let mut label = (*item).to_string();
        if *item == "MODE" {
            label = format!("MODE    ⟨ {:<8} ⟩", mode.name());
        } else if *item == "SKIN" {
            label = format!("SKIN    ⟨ {:<8} ⟩", skin.name());
        }
        if selected {
            let pulse = 0.55 + 0.45 * (t * 6.0).sin();
            let fg = if *item == "DISCONNECT" {
                RED.lerp(MAGENTA, pulse)
            } else if *item == "BREACH" {
                GOLD.lerp(CYAN_HOT, pulse)
            } else {
                CYAN_HOT.lerp(MAGENTA, 0.3 * pulse)
            };
            let text = format!("▸ {label} ◂");
            chrome::center(fb, row, &text, fg, Some(PANEL), true);
        } else {
            chrome::center(fb, row, &format!("  {label}  "), MUTED, None, false);
        }
    }

    let hint_row = menu_top + TITLE_ITEMS.len() as i32 * step + 1;
    if rows >= 26 && hint_row < rows - 2 {
        let hint = match TITLE_ITEMS[menu_idx] {
            "BREACH" => "jack in · steal the packets · don't get caught",
            "MODE" => mode.tagline(),
            "SKIN" => "wire palette for the worm",
            "CONFIG" => "crt · particles · shake · speed",
            "SCORES" => "the hall of worms",
            "HELP" => "field manual · controls · implants",
            "DISCONNECT" => "kill the link",
            _ => "",
        };
        chrome::center(fb, hint_row, hint, DIM.lerp(MUTED, 0.5), None, false);
    }

    let pal = skin.palette();
    let swy = fb.px_h() - 7;
    let swx = fb.px_w() / 2 - 12;
    for i in 0..24 {
        let u = i as f32 / 24.0;
        fb.set_px(swx + i, swy, pal.body_a.lerp(pal.body_b, u));
        fb.set_px(swx + i, swy + 1, pal.glow);
        fb.set_px(
            swx + i,
            swy + 2,
            pal.head
                .scale(0.55 + 0.45 * (t * 4.0 + u * 3.0).sin().abs()),
        );
    }
}
