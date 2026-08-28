use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::types::Rgb;

use super::chrome;

pub fn paint_help(fb: &mut Framebuf) {
    chrome::backdrop(fb, 0.35);
    chrome::screen_chrome(
        fb,
        "FIELD MANUAL",
        "ESC",
        "CONSNAKE",
        "DON'T GET CAUGHT",
        CYAN,
    );

    if fb.cols >= 88 && fb.rows >= 24 {
        paint_wide(fb);
    } else if fb.rows >= 28 {
        paint_full(fb);
    } else {
        paint_packed(fb);
    }
}

fn paint_packed(fb: &mut Framebuf) {
    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let x = 3;
    let max = (cols - 5).max(8);
    let lines: [(&str, Rgb, bool); 17] = [
        ("STEERING", CYAN, true),
        ("MOVE    WASD  ·  ARROWS  ·  HJKL", WHITE, false),
        (
            "PAUSE   P / ESC     RESTART  R     MUTE MUSIC  M     QUIT  Q",
            WHITE,
            false,
        ),
        ("PACKETS", GREEN, true),
        ("BYTE +10   CLUSTER +30   CORE +80   VOLT +20", GREEN, false),
        (
            "CORE they flee. chase them.   VOLT is a speed snack",
            GREEN,
            false,
        ),
        ("IMPLANTS", GOLD, true),
        ("GHOST      phase through yourself", GOLD, false),
        ("MAGNET     packets drift toward you", GOLD, false),
        ("OVERCLOCK  the world slows. you don't.", GOLD, false),
        ("FORK       score x2 while it lasts", GOLD, false),
        ("PROTOCOLS", MAGENTA, true),
        (
            "CLASSIC wrap walls  ·  FIREWALL solid walls, 2x score",
            MAGENTA,
            false,
        ),
        ("HEIST      shrinking room, 3x, hunt cores", MAGENTA, false),
        ("OVERLOAD   portals + hunters, 4x", MAGENTA, false),
        ("Chain eats within 2.5s to build COMBO.", WHITE, false),
        (
            "Combo multiplies every packet. Don't drop it.",
            WHITE,
            false,
        ),
    ];
    let mut y = 2;
    for (s, fg, bold) in lines {
        if y >= rows - 2 {
            break;
        }
        if s == "STEERING" || s == "PACKETS" || s == "IMPLANTS" || s == "PROTOCOLS" {
            chrome::puts(fb, x, y, "▸ ", fg, None, true);
            chrome::puts(fb, x + 2, y, s, fg, None, true);
        } else {
            chrome::puts(fb, x, y, &chrome::clip_str(s, max), fg, None, bold);
        }
        y += 1;
    }
}

fn paint_full(fb: &mut Framebuf) {
    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let x = 4;
    let max = cols - 6;
    let mut y = 2;

    let section = |fb: &mut Framebuf, y: &mut i32, title: &str, fg: Rgb| {
        if *y >= rows - 2 {
            return;
        }
        chrome::scan_rule(fb, *y, (*y as f32) * 0.17, fg);
        *y += 1;
        if *y >= rows - 2 {
            return;
        }
        chrome::puts(fb, x, *y, "▸ ", fg, None, true);
        chrome::puts(fb, x + 2, *y, title, fg, None, true);
        *y += 1;
    };
    let line = |fb: &mut Framebuf, y: &mut i32, s: &str, fg: Rgb| {
        if *y >= rows - 2 {
            return;
        }
        chrome::puts(fb, x, *y, &chrome::clip_str(s, max), fg, None, false);
        *y += 1;
    };

    section(fb, &mut y, "STEERING", CYAN);
    line(fb, &mut y, "MOVE        WASD  ·  ARROWS  ·  HJKL", WHITE);
    line(fb, &mut y, "PAUSE       P / ESC", WHITE);
    line(fb, &mut y, "RESTART     R", WHITE);
    line(fb, &mut y, "MUTE        M", WHITE);
    line(fb, &mut y, "QUIT        Q", WHITE);

    section(fb, &mut y, "PACKETS", GREEN);
    line(fb, &mut y, "BYTE        +10   standard packets", GREEN);
    line(fb, &mut y, "CLUSTER     +30   gold triple-node", GREEN);
    line(
        fb,
        &mut y,
        "CORE        +80   they flee. chase them.",
        GREEN,
    );
    line(fb, &mut y, "VOLT        +20   speed snack", GREEN);

    section(fb, &mut y, "IMPLANTS", GOLD);
    line(fb, &mut y, "GHOST       phase through yourself", GOLD);
    line(fb, &mut y, "MAGNET      packets drift toward you", GOLD);
    line(fb, &mut y, "OVERCLOCK   the world slows. you don't.", GOLD);
    line(fb, &mut y, "FORK        score x2 while it lasts", GOLD);

    section(fb, &mut y, "PROTOCOLS", MAGENTA);
    line(fb, &mut y, "CLASSIC     wrap walls", MAGENTA);
    line(fb, &mut y, "FIREWALL    solid walls, 2x score", MAGENTA);
    line(
        fb,
        &mut y,
        "HEIST       shrinking room, 3x, hunt cores",
        MAGENTA,
    );
    line(fb, &mut y, "OVERLOAD    portals + hunters, 4x", MAGENTA);

    if y + 1 < rows - 2 {
        y += 1;
        line(fb, &mut y, "Chain eats within 2.5s to build COMBO.", WHITE);
        line(
            fb,
            &mut y,
            "Combo multiplies every packet. Don't drop it.",
            WHITE,
        );
    }
}

fn paint_wide(fb: &mut Framebuf) {
    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let left = 4;
    let right = cols / 2 + 1;
    let lw = (right - left - 2).max(20);
    let rw = (cols - 3 - right).max(20);

    chrome::puts(fb, left, 2, "STEERING", CYAN, None, true);
    chrome::puts(fb, right, 2, "PACKETS", GREEN, None, true);
    rule_seg(fb, left, 3, lw, CYAN);
    rule_seg(fb, right, 3, rw, GREEN);

    kv(fb, left, 4, "MOVE", "WASD  ·  ARROWS  ·  HJKL", WHITE);
    kv(fb, left, 5, "PAUSE", "P / ESC", WHITE);
    kv(fb, left, 6, "RESTART", "R", WHITE);
    kv(fb, left, 7, "MUTE", "M", WHITE);
    kv(fb, left, 8, "QUIT", "Q", WHITE);

    kv(fb, right, 4, "BYTE", "+10   standard packets", GREEN);
    kv(fb, right, 5, "CLUSTER", "+30   gold triple-node", GREEN);
    kv(fb, right, 6, "CORE", "+80   they flee. chase them.", GREEN);
    kv(fb, right, 7, "VOLT", "+20   speed snack", GREEN);

    chrome::puts(fb, left, 10, "IMPLANTS", GOLD, None, true);
    chrome::puts(fb, right, 10, "PROTOCOLS", MAGENTA, None, true);
    rule_seg(fb, left, 11, lw, GOLD);
    rule_seg(fb, right, 11, rw, MAGENTA);

    kv(fb, left, 12, "GHOST", "phase through yourself", GOLD);
    kv(fb, left, 13, "MAGNET", "packets drift toward you", GOLD);
    kv(
        fb,
        left,
        14,
        "OVERCLOCK",
        "the world slows. you don't.",
        GOLD,
    );
    kv(fb, left, 15, "FORK", "score x2 while it lasts", GOLD);

    kv(fb, right, 12, "CLASSIC", "wrap walls", MAGENTA);
    kv(fb, right, 13, "FIREWALL", "solid walls, 2x score", MAGENTA);
    kv(
        fb,
        right,
        14,
        "HEIST",
        "shrinking room, 3x, hunt cores",
        MAGENTA,
    );
    kv(fb, right, 15, "OVERLOAD", "portals + hunters, 4x", MAGENTA);

    if rows >= 22 {
        chrome::scan_rule(fb, 17, 0.8, CYAN);
        chrome::puts(
            fb,
            left,
            18,
            "Chain eats within 2.5s to build COMBO.",
            WHITE,
            None,
            false,
        );
        chrome::puts(
            fb,
            left,
            19,
            "Combo multiplies every packet. Don't drop it.",
            WHITE,
            None,
            false,
        );
    }
}

fn rule_seg(fb: &mut Framebuf, x: i32, y: i32, w: i32, fg: Rgb) {
    chrome::hline(fb, x, y, w.min(36), '─', fg.lerp(DIM, 0.45), None);
}

fn kv(fb: &mut Framebuf, x: i32, y: i32, key: &str, val: &str, fg: Rgb) {
    chrome::puts(fb, x, y, key, fg, None, true);
    chrome::puts(fb, x + 11, y, val, WHITE, None, false);
}
