use crate::palette::*;
use crate::render::buffer::{Framebuf, Overlay};
use crate::types::Rgb;

pub fn ch_len(s: &str) -> i32 {
    s.chars().count() as i32
}

pub fn hash01(t: f32, salt: f32) -> f32 {
    let x = (t * 12.9898 + salt * 78.233).sin() * 43758.5453;
    x.fract().abs()
}

pub fn clip_str(s: &str, max: i32) -> String {
    if max <= 0 {
        return String::new();
    }
    let max = max as usize;
    let n = s.chars().count();
    if n <= max {
        s.to_string()
    } else {
        s.chars().take(max).collect()
    }
}

pub fn put(fb: &mut Framebuf, x: i32, y: i32, ch: char, fg: Rgb, bg: Option<Rgb>, bold: bool) {
    fb.put(x, y, Overlay { ch, fg, bg, bold });
}

pub fn puts(fb: &mut Framebuf, x: i32, y: i32, s: &str, fg: Rgb, bg: Option<Rgb>, bold: bool) {
    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    if y < 0 || y >= rows {
        return;
    }
    let mut xi = x;
    for ch in s.chars() {
        if xi >= 0 && xi < cols {
            put(fb, xi, y, ch, fg, bg, bold);
        }
        xi += 1;
        if xi >= cols {
            break;
        }
    }
}

pub fn center(fb: &mut Framebuf, y: i32, s: &str, fg: Rgb, bg: Option<Rgb>, bold: bool) {
    let w = ch_len(s);
    let x = (fb.cols as i32 - w) / 2;
    puts(fb, x, y, s, fg, bg, bold);
}

pub fn hline(fb: &mut Framebuf, x: i32, y: i32, w: i32, ch: char, fg: Rgb, bg: Option<Rgb>) {
    for i in 0..w {
        put(fb, x + i, y, ch, fg, bg, false);
    }
}

pub fn vline(fb: &mut Framebuf, x: i32, y: i32, h: i32, ch: char, fg: Rgb, bg: Option<Rgb>) {
    for i in 0..h {
        put(fb, x, y + i, ch, fg, bg, false);
    }
}

pub fn fill_overlay(
    fb: &mut Framebuf,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    ch: char,
    fg: Rgb,
    bg: Option<Rgb>,
) {
    for row in y..y + h {
        for col in x..x + w {
            put(fb, col, row, ch, fg, bg, false);
        }
    }
}

pub fn rect(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, fg: Rgb, bg: Option<Rgb>) {
    if w < 2 || h < 2 {
        return;
    }
    if bg.is_some() {
        fill_overlay(fb, x, y, w, h, ' ', WHITE, bg);
    }
    put(fb, x, y, '┌', fg, bg, false);
    put(fb, x + w - 1, y, '┐', fg, bg, false);
    put(fb, x, y + h - 1, '└', fg, bg, false);
    put(fb, x + w - 1, y + h - 1, '┘', fg, bg, false);
    hline(fb, x + 1, y, w - 2, '─', fg, bg);
    hline(fb, x + 1, y + h - 1, w - 2, '─', fg, bg);
    vline(fb, x, y + 1, h - 2, '│', fg, bg);
    vline(fb, x + w - 1, y + 1, h - 2, '│', fg, bg);
}

pub fn drect(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, fg: Rgb, bg: Option<Rgb>) {
    if w < 2 || h < 2 {
        return;
    }
    if bg.is_some() {
        fill_overlay(fb, x, y, w, h, ' ', WHITE, bg);
    }
    put(fb, x, y, '╔', fg, bg, false);
    put(fb, x + w - 1, y, '╗', fg, bg, false);
    put(fb, x, y + h - 1, '╚', fg, bg, false);
    put(fb, x + w - 1, y + h - 1, '╝', fg, bg, false);
    hline(fb, x + 1, y, w - 2, '═', fg, bg);
    hline(fb, x + 1, y + h - 1, w - 2, '═', fg, bg);
    vline(fb, x, y + 1, h - 2, '║', fg, bg);
    vline(fb, x + w - 1, y + 1, h - 2, '║', fg, bg);
}

pub fn titled_rect(
    fb: &mut Framebuf,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    title: &str,
    fg: Rgb,
    bg: Option<Rgb>,
    double: bool,
) {
    if double {
        drect(fb, x, y, w, h, fg, bg);
    } else {
        rect(fb, x, y, w, h, fg, bg);
    }
    if title.is_empty() || w < 8 {
        return;
    }
    let tag = format!("┤ {title} ├");
    let tw = ch_len(&tag);
    if tw + 2 >= w {
        return;
    }
    let tx = x + (w - tw) / 2;
    puts(fb, tx, y, &tag, fg, bg, true);
}

/// Inward corner ticks so a panel reads as machined chrome, not a student box.
pub fn corner_ticks(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, fg: Rgb, bg: Option<Rgb>) {
    if w < 6 || h < 4 {
        return;
    }
    put(fb, x + 2, y, '┬', fg, bg, false);
    put(fb, x + w - 3, y, '┬', fg, bg, false);
    put(fb, x + 2, y + h - 1, '┴', fg, bg, false);
    put(fb, x + w - 3, y + h - 1, '┴', fg, bg, false);
    put(fb, x, y + 1, '├', fg, bg, false);
    put(fb, x + w - 1, y + 1, '┤', fg, bg, false);
    put(fb, x, y + h - 2, '├', fg, bg, false);
    put(fb, x + w - 1, y + h - 2, '┤', fg, bg, false);
}

fn stamp_tag(fb: &mut Framebuf, x: i32, y: i32, text: &str, fg: Rgb, bg: Option<Rgb>, bold: bool) {
    if text.is_empty() {
        return;
    }
    puts(fb, x, y, text, fg, bg, bold);
}

fn bar_tags(left: &str, right: &str) -> (String, String) {
    let l = if left.is_empty() {
        String::new()
    } else {
        format!("┤ {left} ├")
    };
    let r = if right.is_empty() {
        String::new()
    } else {
        format!("┤ {right} ├")
    };
    (l, r)
}

fn paint_rule(
    fb: &mut Framebuf,
    y: i32,
    left_ch: char,
    right_ch: char,
    rule: char,
    left: &str,
    right: &str,
    fg: Rgb,
) {
    let w = fb.cols as i32;
    if w < 4 {
        return;
    }
    let dim = fg.lerp(DIM, 0.55);
    put(fb, 0, y, left_ch, fg, None, false);
    put(fb, w - 1, y, right_ch, fg, None, false);
    hline(fb, 1, y, w - 2, rule, dim, None);
    let (l, r) = bar_tags(left, right);
    let lw = ch_len(&l);
    let rw = ch_len(&r);
    if lw + rw + 2 >= w {
        stamp_tag(fb, 1, y, &clip_str(&l, w - 2), fg, None, true);
        return;
    }
    if lw > 0 {
        stamp_tag(fb, 1, y, &l, fg, None, true);
    }
    if rw > 0 {
        stamp_tag(fb, w - 1 - rw, y, &r, fg, None, true);
    }
}

pub fn screen_chrome(
    fb: &mut Framebuf,
    top_left: &str,
    top_right: &str,
    bot_left: &str,
    bot_right: &str,
    fg: Rgb,
) {
    let w = fb.cols as i32;
    let h = fb.rows as i32;
    if w < 8 || h < 4 {
        return;
    }
    paint_rule(fb, 0, '┌', '┐', '─', top_left, top_right, fg);
    paint_rule(fb, h - 1, '└', '┘', '─', bot_left, bot_right, fg);
    let edge = fg.lerp(DIM, 0.45);
    vline(fb, 0, 1, h - 2, '│', edge, None);
    vline(fb, w - 1, 1, h - 2, '│', edge, None);
    put(fb, 0, 1, '├', edge, None, false);
    put(fb, w - 1, 1, '┤', edge, None, false);
    put(fb, 0, h - 2, '├', edge, None, false);
    put(fb, w - 1, h - 2, '┤', edge, None, false);
}

pub fn scan_rule(fb: &mut Framebuf, y: i32, t: f32, accent: Rgb) {
    let w = fb.cols as i32;
    if w < 6 {
        return;
    }
    hline(fb, 1, y, w - 2, '─', DIM, None);
    let span = (w - 4).max(1) as f32;
    let tx = 2 + (((t * 0.35).sin() * 0.5 + 0.5) * span) as i32;
    put(fb, tx, y, '─', accent, None, true);
    put(
        fb,
        tx.saturating_sub(1),
        y,
        '─',
        accent.lerp(DIM, 0.4),
        None,
        false,
    );
    put(
        fb,
        (tx + 1).min(w - 2),
        y,
        '─',
        accent.lerp(DIM, 0.4),
        None,
        false,
    );
}

/// Pixel-layer CRT sweep. Does not write overlays, so a live playfield can show through.
pub fn pixel_scan(fb: &mut Framebuf, t: f32, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let w = fb.px_w();
    let h = fb.px_h();
    if w <= 0 || h <= 0 {
        return;
    }
    for y in 0..h {
        if y % 8 == 0 {
            let c = CYAN_DIM.scale(0.16 * amount);
            for x in 0..w {
                fb.add_px(x, y, c);
            }
        }
    }
    let sy = ((t * 16.0) as i32).rem_euclid(h);
    let c = CYAN.scale(0.12 * amount);
    let m = MAGENTA.scale(0.05 * amount);
    for x in 0..w {
        fb.add_px(x, sy, c);
        if sy + 1 < h {
            fb.add_px(x, sy + 1, m);
        }
    }
}

pub fn backdrop(fb: &mut Framebuf, t: f32) {
    fb.clear(VOID);
    let w = fb.px_w();
    let h = fb.px_h();
    if w <= 0 || h <= 0 {
        return;
    }
    for y in 0..h {
        for x in 0..w {
            if x % 10 == 0 || y % 8 == 0 {
                fb.set_px(x, y, GRID_DIM);
            } else if y % 2 == 1 {
                fb.set_px(x, y, DEEP);
            }
        }
    }
    pixel_scan(fb, t, 1.0);
    for y in (0..h).step_by(5) {
        for x in (0..w).step_by(7) {
            if hash01(x as f32 * 0.17 + t * 0.4, y as f32 * 0.31) > 0.93 {
                fb.add_px(x, y, CYAN_DIM.scale(0.35));
            }
        }
    }
    fb.vignette(0.42);
}

pub fn progress_bar(fb: &mut Framebuf, x: i32, y: i32, w: i32, filled: f32, t: f32) {
    let n = w.max(4);
    put(fb, x, y, '[', MUTED, None, false);
    let f = (filled.clamp(0.0, 1.0) * n as f32) as i32;
    for i in 0..n {
        let on = i < f;
        let ch = if on { '█' } else { '░' };
        let fg = if on {
            crate::palette::neon_hue(i as f32 / n as f32 * 0.42 + t * 0.08)
        } else {
            DIM
        };
        put(fb, x + 1 + i, y, ch, fg, None, on);
    }
    put(fb, x + 1 + n, y, ']', MUTED, None, false);
}

fn glitch_sub(ch: char, h: f32) -> char {
    match ch {
        '█' => ['▓', '▒', '▄', '▀', '░'][(h * 5.0) as usize % 5],
        '╗' | '╝' | '╔' | '╚' | '║' | '═' | '┌' | '┐' | '└' | '┘' | '─' | '│' =>
        {
            let alt = ['/', '\\', '#', '│', '─', '░', '▓', '+', ch];
            alt[(h * 9.0) as usize % 9]
        }
        'A'..='Z' => {
            let alt = ['0', '1', '3', '4', '7', 'X', '#', '/', ch];
            alt[(h * 9.0) as usize % 9]
        }
        '0'..='9' => {
            if h > 0.55 {
                '0'
            } else {
                ch
            }
        }
        _ => ch,
    }
}

/// Occasional character substitutions. Burst is held for a few frames.
pub fn glitch_chars(s: &str, t: f32, salt: f32, amount: f32) -> String {
    let burst_id = (t * 7.5).floor();
    let burst = hash01(burst_id, 2.2 + salt) > 0.84;
    if !burst {
        return s.to_string();
    }
    s.chars()
        .enumerate()
        .map(|(i, ch)| {
            if ch == ' ' {
                return ch;
            }
            let h = hash01(burst_id + 0.17, salt + i as f32 * 3.1);
            if h > amount {
                ch
            } else {
                glitch_sub(ch, h)
            }
        })
        .collect()
}

pub fn shift(s: &str, n: i32) -> String {
    if n <= 0 {
        s.to_string()
    } else {
        format!("{}{s}", " ".repeat(n as usize))
    }
}
