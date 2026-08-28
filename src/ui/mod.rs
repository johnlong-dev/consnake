mod boot;
mod chrome;
mod gameover;
mod help;
mod hud;
mod pause;
mod scores;
mod settings;
mod title;

use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::render::font;
use crate::types::Rgb;

pub const TITLE_ITEMS: [&str; 7] = [
    "BREACH",
    "MODE",
    "SKIN",
    "CONFIG",
    "SCORES",
    "HELP",
    "DISCONNECT",
];

pub const SETTINGS_ITEMS: [&str; 6] = ["MODE", "SKIN", "SPEED", "CRT", "PARTICLES", "SHAKE"];

pub use boot::paint_boot;
pub use gameover::paint_gameover;
pub use help::paint_help;
pub use hud::paint_hud;
pub use pause::paint_pause;
pub use scores::paint_scores;
pub use settings::paint_settings;
pub use title::paint_title;

pub fn paint_too_small(fb: &mut Framebuf) {
    chrome::backdrop(fb, 0.55);
    chrome::screen_chrome(fb, "VIEWPORT", "LOCKED", "STRETCH THE WINDOW", "", RED);
    let cy = fb.rows as i32 / 2;
    if fb.px_w() >= font::text_width("CONSNAKE", 1) {
        paint_pixel_logo(fb, (cy * 2 - 12).max(2), RED.lerp(CYAN, 0.25));
    }
    chrome::center(fb, cy, "TERMINAL TOO SMALL", RED, None, true);
    if cy + 2 < fb.rows as i32 - 1 {
        chrome::center(
            fb,
            cy + 2,
            "NEED AT LEAST 64 x 20  ·  STRETCH THE WINDOW",
            MUTED,
            None,
            false,
        );
    }
    if cy + 4 < fb.rows as i32 - 1 {
        chrome::center(
            fb,
            cy + 4,
            &format!("{} x {}", fb.cols, fb.rows),
            DIM,
            None,
            false,
        );
    }
}

pub fn paint_pixel_logo(fb: &mut Framebuf, y: i32, color: Rgb) {
    let s = "CONSNAKE";
    let w = font::text_width(s, 1);
    let x = (fb.px_w() - w) / 2;
    font::blit(fb, x, y, s, color, 1);
}
