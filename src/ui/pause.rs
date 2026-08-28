use crate::palette::*;
use crate::render::buffer::Framebuf;

use super::chrome;

pub fn paint_pause(fb: &mut Framebuf, t: f32) {
    fb.dim_rect(0, 0, fb.cols as i32, fb.rows as i32, 0.30);

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let pw = (cols - 6).clamp(28, 44);
    let ph = if rows >= 24 { 9 } else { 7 };
    let px = (cols - pw) / 2;
    let py = (rows - ph) / 2;
    let pulse = 0.55 + 0.45 * (t * 3.0).sin();
    let border = CYAN.lerp(WHITE, pulse * 0.35);

    chrome::titled_rect(fb, px, py, pw, ph, "HOLD", border, Some(VOID), true);
    chrome::corner_ticks(fb, px, py, pw, ph, border.lerp(MAGENTA, 0.25), Some(VOID));

    chrome::center(
        fb,
        py + 2,
        "◈  PAUSED  ◈",
        CYAN.lerp(WHITE, pulse),
        Some(VOID),
        true,
    );
    chrome::center(
        fb,
        py + 3,
        "signal held · grid frozen",
        MUTED,
        Some(VOID),
        false,
    );

    if ph >= 8 {
        chrome::scan_rule(fb, py + 4, t, CYAN_DIM);
        chrome::center(
            fb,
            py + 5,
            "ESC / P  RESUME",
            MUTED.lerp(CYAN, 0.25),
            Some(VOID),
            false,
        );
        chrome::center(
            fb,
            py + 6,
            "R  RESTART     Q  ABORT",
            DIM,
            Some(VOID),
            false,
        );
    } else {
        chrome::center(
            fb,
            py + 4,
            "ESC / P RESUME   R RESTART   Q ABORT",
            MUTED,
            Some(VOID),
            false,
        );
    }
}
