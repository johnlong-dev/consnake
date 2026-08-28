use crate::palette::*;
use crate::persist::Scoreboard;
use crate::render::buffer::Framebuf;
use crate::types::rank_for;

use super::chrome::{self, ch_len, clip_str};

pub fn paint_scores(fb: &mut Framebuf, board: &Scoreboard, t: f32) {
    chrome::backdrop(fb, t);
    chrome::screen_chrome(
        fb,
        "HALL OF WORMS",
        "ESC",
        "TOP BREACHES",
        "jack out",
        CYAN.lerp(GOLD, 0.35 + 0.2 * (t * 2.0).sin()),
    );

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    chrome::center(
        fb,
        2,
        if cols >= 40 {
            "▄  STOLEN PACKETS  ▄"
        } else {
            "STOLEN PACKETS"
        },
        CYAN.lerp(GOLD, 0.4 + 0.2 * (t * 2.0).sin()),
        None,
        true,
    );

    if board.entries.is_empty() {
        paint_empty(fb, t);
        return;
    }

    let show_rank = cols >= 62;
    let header = if show_rank {
        "#   TAG   SCORE    MODE      CMB  LEN  RANK"
    } else {
        "#   TAG   SCORE    MODE      CMB  LEN"
    };
    let hx = ((cols - ch_len(header)) / 2).max(2);
    chrome::puts(fb, hx, 3, header, MUTED, None, false);
    chrome::scan_rule(fb, 4, t, GOLD.lerp(CYAN, 0.4));

    let max_n = (rows - 7).clamp(3, 12) as usize;
    for (i, e) in board.entries.iter().take(max_n).enumerate() {
        let fg = if i == 0 {
            GOLD
        } else if i < 3 {
            CYAN
        } else {
            WHITE
        };
        let mark = if i == 0 {
            '◆'
        } else if i < 3 {
            '◇'
        } else {
            ' '
        };
        let line = if show_rank {
            format!(
                "{mark} {:>2}  {:<3}  {:06}  {:<8}  x{:<3} {:03}  {}",
                i + 1,
                clip_str(&e.name, 3),
                e.score,
                e.mode.name(),
                e.combo,
                e.length,
                rank_for(e.score)
            )
        } else {
            format!(
                "{mark} {:>2}  {:<3}  {:06}  {:<8}  x{:<3} {:03}",
                i + 1,
                clip_str(&e.name, 3),
                e.score,
                e.mode.name(),
                e.combo,
                e.length
            )
        };
        let row = 5 + i as i32;
        let bg = if i == 0 { Some(PANEL) } else { None };
        chrome::puts(fb, hx, row, &clip_str(&line, cols - hx - 2), fg, bg, i == 0);
    }
}

fn paint_empty(fb: &mut Framebuf, t: f32) {
    let cy = fb.rows as i32 / 2;
    chrome::center(fb, cy - 2, "NO PACKETS STOLEN YET", MUTED, None, true);
    chrome::center(
        fb,
        cy,
        "the grid is quiet",
        DIM.lerp(CYAN, 0.2 + 0.2 * (t * 1.6).sin()),
        None,
        false,
    );
    chrome::center(fb, cy + 1, "be the first worm to jack in", DIM, None, false);
    let cursor = if (t * 3.0).sin() > 0.0 { '_' } else { ' ' };
    chrome::center(
        fb,
        cy + 3,
        &format!("awaiting breach {cursor}"),
        CYAN_DIM,
        None,
        false,
    );
}
