use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, Print, SetBackgroundColor, SetForegroundColor},
};

use crate::types::Rgb;

const HALF: char = '▀';

#[derive(Clone, Copy, Debug)]
pub struct Overlay {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
    pub bold: bool,
}

/// Dual-resolution frame: each terminal cell is two stacked pixels via ▀.
pub struct Framebuf {
    pub cols: u16,
    pub rows: u16,
    pub top: Vec<Rgb>,
    pub bot: Vec<Rgb>,
    pub overlay: Vec<Option<Overlay>>,
}

impl Framebuf {
    pub fn new(cols: u16, rows: u16) -> Self {
        let n = cols as usize * rows as usize;
        Self {
            cols,
            rows,
            top: vec![Rgb::new(0, 0, 0); n],
            bot: vec![Rgb::new(0, 0, 0); n],
            overlay: vec![None; n],
        }
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        *self = Self::new(cols, rows);
    }

    pub fn px_w(&self) -> i32 {
        self.cols as i32
    }

    pub fn px_h(&self) -> i32 {
        self.rows as i32 * 2
    }

    #[inline]
    fn idx(&self, col: i32, row: i32) -> Option<usize> {
        if col < 0 || row < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
            None
        } else {
            Some(row as usize * self.cols as usize + col as usize)
        }
    }

    pub fn clear(&mut self, c: Rgb) {
        self.top.fill(c);
        self.bot.fill(c);
        self.overlay.fill(None);
    }

    pub fn clear_overlay(&mut self) {
        self.overlay.fill(None);
    }

    pub fn get_px(&self, x: i32, y: i32) -> Rgb {
        let col = x;
        let row = y.div_euclid(2);
        let Some(i) = self.idx(col, row) else {
            return Rgb::new(0, 0, 0);
        };
        if y.rem_euclid(2) == 0 {
            self.top[i]
        } else {
            self.bot[i]
        }
    }

    pub fn set_px(&mut self, x: i32, y: i32, c: Rgb) {
        let col = x;
        let row = y.div_euclid(2);
        let Some(i) = self.idx(col, row) else {
            return;
        };
        if y.rem_euclid(2) == 0 {
            self.top[i] = c;
        } else {
            self.bot[i] = c;
        }
    }

    pub fn add_px(&mut self, x: i32, y: i32, c: Rgb) {
        let col = x;
        let row = y.div_euclid(2);
        let Some(i) = self.idx(col, row) else {
            return;
        };
        if y.rem_euclid(2) == 0 {
            self.top[i] = self.top[i].add(c);
        } else {
            self.bot[i] = self.bot[i].add(c);
        }
    }

    pub fn mix_px(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if a <= 0.0 {
            return;
        }
        let cur = self.get_px(x, y);
        self.set_px(x, y, cur.lerp(c, a.clamp(0.0, 1.0)));
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set_px(xx, yy, c);
            }
        }
    }

    pub fn fill_rect_mix(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: f32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.mix_px(xx, yy, c, a);
            }
        }
    }

    /// Bresenham line in pixel space.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let mut x = x0;
        let mut y = y0;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set_px(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn thick_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, c: Rgb) {
        let steps = ((x1 - x0).hypot(y1 - y0) as i32).max(1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = x0 + (x1 - x0) * t;
            let y = y0 + (y1 - y0) * t;
            self.stamp_disk(x, y, radius, c);
        }
    }

    pub fn stamp_disk(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let r2 = r * r;
        let minx = (cx - r).floor() as i32;
        let maxx = (cx + r).ceil() as i32;
        let miny = (cy - r).floor() as i32;
        let maxy = (cy + r).ceil() as i32;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.set_px(x, y, c);
                }
            }
        }
    }

    /// Soft additive glow kernel (squared falloff, no sqrt).
    pub fn stamp_glow(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, intensity: f32) {
        if r <= 0.0 || intensity <= 0.0 {
            return;
        }
        let r = r.min(20.0);
        let minx = (cx - r).floor() as i32;
        let maxx = (cx + r).ceil() as i32;
        let miny = (cy - r).floor() as i32;
        let maxy = (cy + r).ceil() as i32;
        let r2 = r * r;
        let inv = 1.0 / r2;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let nd = 1.0 - d2 * inv;
                    let a = nd * nd * intensity;
                    if a > 0.02 {
                        self.add_px(x, y, c.scale(a));
                    }
                }
            }
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let steps = (r * 8.0).max(8.0) as i32;
        for i in 0..steps {
            let a = i as f32 / steps as f32 * std::f32::consts::TAU;
            self.set_px(
                (cx + a.cos() * r).round() as i32,
                (cy + a.sin() * r).round() as i32,
                c,
            );
        }
    }

    /// Anti-aliased disk mixed into the buffer. `a == 1` is opaque in the interior.
    pub fn stamp_disk_aa(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        if r <= 0.0 || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let r_out = r + 0.65;
        let r_in = (r - 0.45).max(0.0);
        let minx = (cx - r_out).floor() as i32;
        let maxx = (cx + r_out).ceil() as i32;
        let miny = (cy - r_out).floor() as i32;
        let maxy = (cy + r_out).ceil() as i32;
        let r_in2 = r_in * r_in;
        let r_out2 = r_out * r_out;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 > r_out2 {
                    continue;
                }
                if d2 <= r_in2 {
                    self.mix_px(x, y, c, a);
                } else {
                    let d = d2.sqrt();
                    let e = (r_out - d) / (r_out - r_in + 1e-4);
                    self.mix_px(x, y, c, a * e.clamp(0.0, 1.0));
                }
            }
        }
    }

    pub fn add_disk(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        if r <= 0.0 {
            return;
        }
        let r2 = r * r;
        let minx = (cx - r).floor() as i32;
        let maxx = (cx + r).ceil() as i32;
        let miny = (cy - r).floor() as i32;
        let maxy = (cy + r).ceil() as i32;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.add_px(x, y, c);
                }
            }
        }
    }

    /// Rounded capsule (line + disk caps) with edge AA. Long jumps stamp only the ends.
    pub fn stamp_capsule(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: Rgb, a: f32) {
        if r <= 0.0 || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let dx = x1 - x0;
        let dy = y1 - y0;
        if dx.abs() > 96.0 || dy.abs() > 96.0 {
            self.stamp_disk_aa(x0, y0, r, c, a);
            self.stamp_disk_aa(x1, y1, r, c, a);
            return;
        }
        let pad = r + 0.7;
        let minx = (x0.min(x1) - pad).floor() as i32;
        let maxx = (x0.max(x1) + pad).ceil() as i32;
        let miny = (y0.min(y1) - pad).floor() as i32;
        let maxy = (y0.max(y1) + pad).ceil() as i32;
        let l2 = dx * dx + dy * dy;
        let r_in = (r - 0.45).max(0.0);
        let r_out = r + 0.65;
        let r_in2 = r_in * r_in;
        let r_out2 = r_out * r_out;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let px = x as f32 - x0;
                let py = y as f32 - y0;
                let t = if l2 < 1e-6 {
                    0.0
                } else {
                    ((px * dx + py * dy) / l2).clamp(0.0, 1.0)
                };
                let qx = px - dx * t;
                let qy = py - dy * t;
                let d2 = qx * qx + qy * qy;
                if d2 > r_out2 {
                    continue;
                }
                if d2 <= r_in2 {
                    self.mix_px(x, y, c, a);
                } else {
                    let d = d2.sqrt();
                    let e = (r_out - d) / (r_out - r_in + 1e-4);
                    self.mix_px(x, y, c, a * e.clamp(0.0, 1.0));
                }
            }
        }
    }

    /// Anti-aliased ring (annulus).
    pub fn ring_aa(&mut self, cx: f32, cy: f32, r: f32, thickness: f32, c: Rgb, a: f32) {
        if r <= 0.0 || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let half = thickness.max(0.55) * 0.5;
        let r0 = (r - half).max(0.0);
        let r1 = r + half;
        let pad = 0.7;
        let minx = (cx - r1 - pad).floor() as i32;
        let maxx = (cx + r1 + pad).ceil() as i32;
        let miny = (cy - r1 - pad).floor() as i32;
        let maxy = (cy + r1 + pad).ceil() as i32;
        let r0i = (r0 - pad).max(0.0);
        let r0i2 = r0i * r0i;
        let r1o = r1 + pad;
        let r1o2 = r1o * r1o;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 < r0i2 || d2 > r1o2 {
                    continue;
                }
                let d = d2.sqrt();
                let mut w = 1.0;
                if d < r0 {
                    w = (d - r0i) / (r0 - r0i + 1e-4);
                } else if d > r1 {
                    w = (r1o - d) / (r1o - r1 + 1e-4);
                }
                if w > 0.02 {
                    self.mix_px(x, y, c, a * w.clamp(0.0, 1.0));
                }
            }
        }
    }

    /// Manhattan diamond, optionally rotated, with edge AA.
    pub fn stamp_diamond(&mut self, cx: f32, cy: f32, r: f32, angle: f32, c: Rgb, a: f32) {
        if r <= 0.0 || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let (sn, cs) = (angle.sin(), angle.cos());
        let pad = r + 0.75;
        let minx = (cx - pad).floor() as i32;
        let maxx = (cx + pad).ceil() as i32;
        let miny = (cy - pad).floor() as i32;
        let maxy = (cy + pad).ceil() as i32;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let rx = dx * cs + dy * sn;
                let ry = -dx * sn + dy * cs;
                let d = rx.abs() + ry.abs();
                if d <= r {
                    self.mix_px(x, y, c, a);
                } else if d < r + 0.7 {
                    self.mix_px(x, y, c, a * (r + 0.7 - d));
                }
            }
        }
    }

    pub fn put(&mut self, col: i32, row: i32, ov: Overlay) {
        if let Some(i) = self.idx(col, row) {
            self.overlay[i] = Some(ov);
        }
    }

    pub fn put_str(&mut self, col: i32, row: i32, s: &str, fg: Rgb, bg: Option<Rgb>, bold: bool) {
        let mut x = col;
        for ch in s.chars() {
            self.put(x, row, Overlay { ch, fg, bg, bold });
            x += 1;
        }
    }

    pub fn put_str_centered(&mut self, row: i32, s: &str, fg: Rgb, bg: Option<Rgb>, bold: bool) {
        let w = s.chars().count() as i32;
        let col = (self.cols as i32 - w) / 2;
        self.put_str(col, row, s, fg, bg, bold);
    }

    pub fn dim_rect(&mut self, col: i32, row: i32, w: i32, h: i32, factor: f32) {
        for r in row..row + h {
            for c in col..col + w {
                if let Some(i) = self.idx(c, r) {
                    self.top[i] = self.top[i].scale(factor);
                    self.bot[i] = self.bot[i].scale(factor);
                }
            }
        }
    }

    pub fn apply_scanlines(&mut self) {
        let w = self.cols as usize;
        let h = self.rows as usize;
        for r in 0..h {
            let mul_top = if (r * 2) % 4 == 2 { 0.82 } else { 1.0 };
            let mul_bot = 0.78;
            for c in 0..w {
                let i = r * w + c;
                if mul_top < 1.0 {
                    self.top[i] = self.top[i].scale(mul_top);
                }
                self.bot[i] = self.bot[i].scale(mul_bot);
            }
        }
    }

    pub fn vignette(&mut self, strength: f32) {
        let pw = self.px_w();
        let ph = self.px_h();
        if pw <= 0 || ph <= 0 {
            return;
        }
        let cx = pw as f32 * 0.5;
        let cy = ph as f32 * 0.5;
        let maxd2 = cx * cx + cy * cy;
        let inner2 = (0.45 * 0.45) * maxd2;
        let maxd = maxd2.sqrt();
        let skip = if pw.saturating_mul(ph) > 80_000 { 2 } else { 1 };
        let mut y = 0;
        while y < ph {
            let dy = y as f32 - cy;
            let mut x = 0;
            while x < pw {
                let dx = x as f32 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 >= inner2 {
                    let d = d2.sqrt() / maxd;
                    let a = (d - 0.45).max(0.0) / 0.55;
                    let m = 1.0 - a * a * strength;
                    if m < 0.99 {
                        if skip == 1 {
                            let c = self.get_px(x, y).scale(m);
                            self.set_px(x, y, c);
                        } else {
                            let x1 = (x + 1).min(pw - 1);
                            let y1 = (y + 1).min(ph - 1);
                            for yy in y..=y1 {
                                for xx in x..=x1 {
                                    let c = self.get_px(xx, yy).scale(m);
                                    self.set_px(xx, yy, c);
                                }
                            }
                        }
                    }
                }
                x += skip;
            }
            y += skip;
        }
    }

    pub fn glitch_rows(&mut self, t: f32, amount: f32) {
        if amount <= 0.01 {
            return;
        }
        let rows = self.rows as i32;
        let cols = self.cols as i32;
        let n = ((amount * 8.0).ceil() as i32).max(1);
        for k in 0..n {
            let seed = ((t * 17.0 + k as f32 * 9.1).sin() * 10000.0).abs();
            let r = (seed as i32).rem_euclid(rows);
            let shift = (((t * 31.0 + k as f32).sin()) * amount * 8.0) as i32;
            if shift == 0 {
                continue;
            }
            let mut tmp_top = vec![Rgb::new(0, 0, 0); cols as usize];
            let mut tmp_bot = vec![Rgb::new(0, 0, 0); cols as usize];
            for c in 0..cols {
                let i = self.idx(c, r).unwrap();
                tmp_top[c as usize] = self.top[i];
                tmp_bot[c as usize] = self.bot[i];
            }
            for c in 0..cols {
                let src = (c - shift).rem_euclid(cols) as usize;
                let i = self.idx(c, r).unwrap();
                self.top[i] = tmp_top[src];
                self.bot[i] = tmp_bot[src];
            }
        }
    }

    /// Flatten pixels + overlay into an RGB24 buffer (width = cols, height = rows*2).
    /// Block-drawing overlay chars keep their shape; other glyphs become fg/bg cells.
    pub fn raster_rgb(&self) -> (u32, u32, Vec<u8>) {
        let w = self.cols as usize;
        let h = self.rows as usize * 2;
        let mut out = vec![0u8; w * h * 3];
        let put = |out: &mut [u8], x: usize, y: usize, c: Rgb| {
            let i = (y * w + x) * 3;
            out[i] = c.r;
            out[i + 1] = c.g;
            out[i + 2] = c.b;
        };
        for row in 0..self.rows as usize {
            for col in 0..w {
                let i = row * w + col;
                let mut top = self.top[i];
                let mut bot = self.bot[i];
                if let Some(ov) = self.overlay[i] {
                    let bg = ov.bg.unwrap_or(bot);
                    match ov.ch {
                        ' ' => {
                            top = ov.bg.unwrap_or(top);
                            bot = ov.bg.unwrap_or(bot);
                        }
                        '█' => {
                            top = ov.fg;
                            bot = ov.fg;
                        }
                        '▀' => {
                            top = ov.fg;
                            bot = bg;
                        }
                        '▄' => {
                            top = bg;
                            bot = ov.fg;
                        }
                        '▓' => {
                            let c = ov.fg.lerp(bg, 0.22);
                            top = c;
                            bot = c;
                        }
                        '▒' => {
                            let c = ov.fg.lerp(bg, 0.45);
                            top = c;
                            bot = c;
                        }
                        '░' => {
                            let c = ov.fg.lerp(bg, 0.7);
                            top = c;
                            bot = c;
                        }
                        '═' | '━' | '─' => {
                            top = bg;
                            bot = ov.fg;
                        }
                        _ => {
                            top = ov.fg;
                            bot = bg;
                        }
                    }
                }
                put(&mut out, col, row * 2, top);
                put(&mut out, col, row * 2 + 1, bot);
            }
        }
        (w as u32, h as u32, out)
    }

    pub fn chroma_split(&mut self, px: i32) {
        if px == 0 {
            return;
        }
        let w = self.px_w();
        let h = self.px_h();
        let copy_top = self.top.clone();
        let copy_bot = self.bot.clone();
        let cols = self.cols as usize;
        for y in 0..h {
            for x in 0..w {
                let xr = (x + px).clamp(0, w - 1);
                let xb = (x - px).clamp(0, w - 1);
                let r = sample(&copy_top, &copy_bot, cols, xr, y).r;
                let b = sample(&copy_top, &copy_bot, cols, xb, y).b;
                let mut c = self.get_px(x, y);
                c.r = r;
                c.b = b;
                self.set_px(x, y, c);
            }
        }
    }
}

fn sample(top: &[Rgb], bot: &[Rgb], cols: usize, x: i32, y: i32) -> Rgb {
    let col = x as usize;
    let row = (y.div_euclid(2)) as usize;
    let i = row * cols + col;
    if y.rem_euclid(2) == 0 {
        top[i]
    } else {
        bot[i]
    }
}

#[derive(Clone)]
pub struct PrevFrame {
    ch: Vec<char>,
    fg: Vec<(u8, u8, u8)>,
    bg: Vec<(u8, u8, u8)>,
    cols: u16,
    rows: u16,
}

impl PrevFrame {
    pub fn new() -> Self {
        Self {
            ch: Vec::new(),
            fg: Vec::new(),
            bg: Vec::new(),
            cols: 0,
            rows: 0,
        }
    }

    fn resize(&mut self, cols: u16, rows: u16) {
        if self.cols == cols && self.rows == rows {
            return;
        }
        let n = cols as usize * rows as usize;
        self.ch = vec!['\0'; n];
        self.fg = vec![(0, 0, 0); n];
        self.bg = vec![(0, 0, 0); n];
        self.cols = cols;
        self.rows = rows;
    }
}

pub struct Presenter {
    prev: PrevFrame,
    pub force_full: bool,
}

impl Presenter {
    pub fn new() -> Self {
        Self {
            prev: PrevFrame::new(),
            force_full: true,
        }
    }

    pub fn present<W: Write>(&mut self, out: &mut W, fb: &Framebuf) -> io::Result<()> {
        self.prev.resize(fb.cols, fb.rows);
        let n = fb.cols as usize * fb.rows as usize;
        let mut last_fg: Option<(u8, u8, u8)> = None;
        let mut last_bg: Option<(u8, u8, u8)> = None;
        let mut cursor: Option<(u16, u16)> = None;

        for i in 0..n {
            let col = (i % fb.cols as usize) as u16;
            let row = (i / fb.cols as usize) as u16;
            let (ch, fg, bg) = if let Some(ov) = fb.overlay[i] {
                let bg = ov.bg.unwrap_or(fb.bot[i]);
                (ov.ch, ov.fg, bg)
            } else {
                (HALF, fb.top[i], fb.bot[i])
            };
            let fgt = (fg.r, fg.g, fg.b);
            let bgt = (bg.r, bg.g, bg.b);
            if !self.force_full
                && self.prev.ch[i] == ch
                && self.prev.fg[i] == fgt
                && self.prev.bg[i] == bgt
            {
                continue;
            }
            self.prev.ch[i] = ch;
            self.prev.fg[i] = fgt;
            self.prev.bg[i] = bgt;

            if cursor != Some((col, row)) {
                queue!(out, MoveTo(col, row))?;
            }
            if last_fg != Some(fgt) {
                queue!(
                    out,
                    SetForegroundColor(Color::Rgb {
                        r: fgt.0,
                        g: fgt.1,
                        b: fgt.2
                    })
                )?;
                last_fg = Some(fgt);
            }
            if last_bg != Some(bgt) {
                queue!(
                    out,
                    SetBackgroundColor(Color::Rgb {
                        r: bgt.0,
                        g: bgt.1,
                        b: bgt.2
                    })
                )?;
                last_bg = Some(bgt);
            }
            queue!(out, Print(ch))?;
            cursor = Some((col + 1, row));
            if cursor.unwrap().0 >= fb.cols {
                cursor = None;
            }
        }
        self.force_full = false;
        out.flush()?;
        Ok(())
    }
}
