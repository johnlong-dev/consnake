use std::f32::consts::{PI, TAU};

use crate::game::World;
use crate::palette::*;
use crate::render::buffer::Framebuf;
use crate::render::effects::{fire_rgb, ice_flicker, PostFx};
use crate::render::particles::ParticleSystem;
use crate::types::*;

/// Paint the living grid: circuit floor, neon snake tube, food, portals, hunters.
pub fn paint_world(
    fb: &mut Framebuf,
    world: &World,
    layout: &Layout,
    skin: Skin,
    fx: &PostFx,
    particles: &ParticleSystem,
    t: f32,
    crt: bool,
) {
    let pal = skin.palette();
    let ox = fx.shake_x.round() as i32;
    let oy = fx.shake_y.round() as i32;

    paint_backdrop(fb, t, pal.glow);
    paint_board(fb, layout, world, t, ox, oy);
    paint_portals(fb, layout, world, t, ox, oy);
    paint_food(fb, layout, world, t, ox, oy);
    paint_powers(fb, layout, world, t, ox, oy);
    paint_hunters(fb, layout, world, t, ox, oy);
    paint_snake(fb, layout, world, pal, t, ox, oy);
    particles.draw(fb);
    fx.apply_screen(fb, t, crt);
}

fn paint_backdrop(fb: &mut Framebuf, t: f32, glow: Rgb) {
    let w = fb.px_w();
    let h = fb.px_h();
    if w <= 0 || h <= 0 {
        return;
    }
    let step = if w.saturating_mul(h) > 80_000 { 2 } else { 1 };
    let mut y = 0;
    while y < h {
        let gy = y as f32 / h as f32;
        let wash = 0.5 + 0.5 * (gy * 2.4 + t * 0.18).sin();
        let row = DEEP.lerp(VOID, gy * 0.75).lerp(glow, 0.028 * wash);
        let mut x = 0;
        while x < w {
            let n = hash_noise(x, y, t * 0.28);
            let mut c = row;
            if n > 0.986 {
                c = c.add(WHITE.scale(((n - 0.986) * 18.0).min(0.55)));
            } else {
                c = c.lerp(glow, n * 0.038);
            }
            if step == 1 {
                fb.set_px(x, y, c);
            } else {
                fb.set_px(x, y, c);
                if x + 1 < w {
                    fb.set_px(x + 1, y, c);
                }
                if y + 1 < h {
                    fb.set_px(x, y + 1, c);
                    if x + 1 < w {
                        fb.set_px(x + 1, y + 1, c);
                    }
                }
            }
            x += step;
        }
        y += step;
    }
    for k in 0..6 {
        let y = ((t * (7.5 + k as f32 * 1.6) + k as f32 * 19.0) as i32).rem_euclid(h.max(1));
        let col = CYAN_DIM.lerp(MAGENTA_DIM, k as f32 / 6.0).scale(0.42);
        for x in 0..w {
            if hash_noise(x, y, t + k as f32) > 0.64 {
                fb.add_px(x, y, col);
            }
        }
    }
}

fn paint_board(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px;
    let inset = world.inset;
    let heist = world.mode == Mode::Heist;
    let firewall = world.mode == Mode::Firewall;
    let danger = if heist {
        (world.shrink_t / 14.0).clamp(0.0, 1.0)
    } else if firewall {
        0.42 + 0.18 * (t * 2.1).sin()
    } else {
        0.0
    };
    let heat_f = 2.4 + danger * 9.0;

    for gy in 0..world.rows {
        for gx in 0..world.cols {
            let inside =
                gx >= inset && gy >= inset && gx < world.cols - inset && gy < world.rows - inset;
            let (px, py) = layout.cell_origin(Cell::new(gx, gy));
            let px = px + ox;
            let py = py + oy;
            if !inside {
                paint_wall_cell(
                    fb, px, py, cell, gx, gy, world.cols, world.rows, inset, t, heat_f, danger,
                );
                continue;
            }
            let base = if (gx + gy) % 2 == 0 { PANEL } else { DEEP };
            fb.fill_rect(px, py, cell, cell, base);
            let gc = GRID.scale(0.50);
            fb.set_px(px + cell / 2, py + cell / 2, gc);
            // sparse L-traces
            let n = hash_noise(gx, gy, 1.7);
            if n > 0.74 {
                let mid_x = px + cell / 2;
                let mid_y = py + cell / 2;
                let tr = GRID_DIM.lerp(CYAN_DIM, 0.35).scale(0.85);
                match ((n * 17.0) as i32) & 3 {
                    0 => fb.line(mid_x, mid_y, px + cell - 1, mid_y, tr),
                    1 => fb.line(mid_x, mid_y, mid_x, py + cell - 1, tr),
                    2 => fb.line(px, mid_y, mid_x, mid_y, tr),
                    _ => fb.line(mid_x, py, mid_x, mid_y, tr),
                }
            }
        }
    }

    paint_traces(fb, layout, world, t, ox, oy);

    let (x0, y0) = (
        layout.px_x + inset * cell + ox,
        layout.px_y + inset * cell + oy,
    );
    let w = (world.cols - inset * 2) * cell;
    let h = (world.rows - inset * 2) * cell;
    if w <= 2 || h <= 2 {
        return;
    }
    let pulse = 0.55 + 0.45 * (t * 2.4).sin();
    let frame = if firewall || heist {
        fire_rgb(0.35 + 0.65 * danger * pulse).lerp(RED, 0.25)
    } else {
        CYAN.lerp(MAGENTA, 0.28 + 0.22 * pulse).scale(0.9)
    };
    let hot = frame.lerp(WHITE, 0.25 + 0.2 * pulse);

    frame_rect(fb, x0 - 1, y0 - 1, w + 2, h + 2, frame);
    frame_rect(fb, x0, y0, w, h, frame.scale(0.55));
    if firewall || heist {
        frame_rect(
            fb,
            x0 - 2,
            y0 - 2,
            w + 4,
            h + 4,
            RED.scale(0.45 + 0.3 * danger),
        );
    }

    corner_ticks(fb, x0 - 1, y0 - 1, w + 2, h + 2, (cell + 2).max(4), hot);
    frame_hash_ticks(fb, x0, y0, w, h, cell, frame.scale(0.7));

    let corners = [
        (x0 as f32, y0 as f32),
        ((x0 + w) as f32, y0 as f32),
        (x0 as f32, (y0 + h) as f32),
        ((x0 + w) as f32, (y0 + h) as f32),
    ];
    for &(cx, cy) in &corners {
        fb.stamp_glow(cx, cy, 9.0, frame, 0.32 + 0.18 * pulse);
    }

    if heist || firewall {
        let perim = ((w + h) * 2).max(1) as f32;
        for k in 0..3 {
            let s = (t * (28.0 + k as f32 * 6.0) + k as f32 * perim * 0.33).rem_euclid(perim);
            let (sx, sy) = perimeter_point(x0, y0, w, h, s);
            let spark = fire_rgb(0.7 + 0.3 * pulse).lerp(WHITE, 0.35);
            fb.stamp_glow(sx, sy, 6.5, spark, 0.55 + 0.3 * danger);
            fb.add_px(sx.round() as i32, sy.round() as i32, WHITE);
        }
        if danger > 0.72 {
            let a = (danger - 0.72) / 0.28 * (0.08 + 0.06 * pulse);
            fb.fill_rect_mix(x0, y0, 2, h, RED, a);
            fb.fill_rect_mix(x0 + w - 2, y0, 2, h, RED, a);
            fb.fill_rect_mix(x0, y0, w, 2, RED, a);
            fb.fill_rect_mix(x0, y0 + h - 2, w, 2, RED, a);
        }
    }
}

fn paint_wall_cell(
    fb: &mut Framebuf,
    px: i32,
    py: i32,
    cell: i32,
    gx: i32,
    gy: i32,
    cols: i32,
    rows: i32,
    inset: i32,
    t: f32,
    heat_f: f32,
    danger: f32,
) {
    let inner_l = gx == inset - 1;
    let inner_r = gx == cols - inset;
    let inner_t = gy == inset - 1;
    let inner_b = gy == rows - inset;
    let inner_edge = inner_l || inner_r || inner_t || inner_b;
    let stripe = ((gx + gy) & 1) == 0;
    let heat = 0.5 + 0.5 * (t * heat_f + gx as f32 * 0.45 + gy as f32 * 0.31).sin();
    let ember = hash_noise(gx * 3, gy * 5, t * 0.8);
    let edge = if inner_edge { 0.28 } else { 0.0 };
    let mut col = if stripe {
        RED.scale(0.16 + 0.22 * heat + 0.18 * danger + edge)
    } else {
        ORANGE
            .scale(0.14 + 0.18 * heat + 0.12 * danger + edge * 0.6)
            .add(RED.scale(0.10))
    };
    col = col.add(VOID.scale(0.55));
    if ember > 0.93 {
        col = col.add(GOLD.scale((ember - 0.93) * 6.0));
    }
    if inner_edge {
        col = col.lerp(GOLD, 0.12 + 0.18 * heat * danger);
    }
    fb.fill_rect(px, py, cell, cell, col);
    if stripe {
        for i in 0..cell {
            fb.mix_px(
                px + i,
                py + i,
                RED.lerp(GOLD, heat),
                0.18 + 0.15 * danger + if inner_edge { 0.2 } else { 0.0 },
            );
        }
    }
    let hot = GOLD.lerp(WHITE, heat.clamp(0.0, 1.0) * 0.5);
    let a = 0.42 + 0.3 * danger;
    if inner_l {
        fb.fill_rect_mix(px + cell - 1, py, 1, cell, hot, a);
    }
    if inner_r {
        fb.fill_rect_mix(px, py, 1, cell, hot, a);
    }
    if inner_t {
        fb.fill_rect_mix(px, py + cell - 1, cell, 1, hot, a);
    }
    if inner_b {
        fb.fill_rect_mix(px, py, cell, 1, hot, a);
    }
    if hash_noise(gx, gy, (t * 9.0).floor()) > 0.96 {
        fb.add_px(px + cell / 2, py + 1, GOLD.scale(0.7));
    }
}

fn paint_traces(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px;
    let inset = world.inset;
    let inner_w = world.cols - inset * 2;
    let inner_h = world.rows - inset * 2;
    if inner_w < 3 || inner_h < 3 {
        return;
    }
    let x0 = layout.px_x + inset * cell + ox;
    let y0 = layout.px_y + inset * cell + oy;
    for k in 0..5 {
        let horiz = k % 2 == 0;
        let dim = CYAN_DIM.lerp(MAGENTA_DIM, k as f32 / 5.0).scale(0.55);
        let hot = CYAN.lerp(MAGENTA, (k as f32 * 0.19 + t * 0.07) % 1.0);
        if horiz {
            let gy = inset + 1 + ((hash_noise(k, 11, 0.0) * (inner_h - 2) as f32) as i32).max(0);
            let y = layout.px_y + gy * cell + cell / 2 + oy;
            let x1 = x0 + inner_w * cell;
            for x in x0..x1 {
                if (x + k * 3) % 3 != 1 {
                    fb.mix_px(x, y, dim, 0.28);
                }
            }
            let pulse = (t * (11.0 + k as f32 * 1.7) + k as f32 * 8.0).rem_euclid(inner_w as f32);
            let px = x0 as f32 + pulse * cell as f32 + cell as f32 * 0.5;
            fb.stamp_glow(px, y as f32, 5.5, hot, 0.55);
            fb.add_px(px.round() as i32, y, WHITE);
            fb.add_px(px.round() as i32 - 2, y, hot.scale(0.5));
        } else {
            let gx = inset + 1 + ((hash_noise(k, 23, 0.0) * (inner_w - 2) as f32) as i32).max(0);
            let x = layout.px_x + gx * cell + cell / 2 + ox;
            let y1 = y0 + inner_h * cell;
            for y in y0..y1 {
                if (y + k * 5) % 3 != 1 {
                    fb.mix_px(x, y, dim, 0.26);
                }
            }
            let pulse = (t * (9.0 + k as f32 * 1.4) + k as f32 * 5.0).rem_euclid(inner_h as f32);
            let py = y0 as f32 + pulse * cell as f32 + cell as f32 * 0.5;
            fb.stamp_glow(x as f32, py, 5.5, hot, 0.5);
            fb.add_px(x, py.round() as i32, WHITE);
        }
    }
    // slow row scan
    let scan = ((t * 5.5) as i32).rem_euclid(inner_h.max(1));
    let sy = y0 + scan * cell;
    fb.fill_rect_mix(x0, sy, inner_w * cell, 1, CYAN, 0.06);
}

fn frame_rect(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    fb.line(x, y, x + w, y, c);
    fb.line(x, y + h, x + w, y + h, c);
    fb.line(x, y, x, y + h, c);
    fb.line(x + w, y, x + w, y + h, c);
}

fn corner_ticks(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, len: i32, c: Rgb) {
    let len = len.max(3);
    fb.line(x, y, x + len, y, c);
    fb.line(x, y, x, y + len, c);
    fb.line(x + w, y, x + w - len, y, c);
    fb.line(x + w, y, x + w, y + len, c);
    fb.line(x, y + h, x + len, y + h, c);
    fb.line(x, y + h, x, y + h - len, c);
    fb.line(x + w, y + h, x + w - len, y + h, c);
    fb.line(x + w, y + h, x + w, y + h - len, c);
}

fn frame_hash_ticks(fb: &mut Framebuf, x: i32, y: i32, w: i32, h: i32, spacing: i32, c: Rgb) {
    let sp = spacing.max(3);
    let tick = 2;
    let mut i = sp;
    while i < w {
        fb.line(x + i, y, x + i, y + tick, c);
        fb.line(x + i, y + h, x + i, y + h - tick, c);
        i += sp;
    }
    i = sp;
    while i < h {
        fb.line(x, y + i, x + tick, y + i, c);
        fb.line(x + w, y + i, x + w - tick, y + i, c);
        i += sp;
    }
}

fn perimeter_point(x: i32, y: i32, w: i32, h: i32, s: f32) -> (f32, f32) {
    let wf = w as f32;
    let hf = h as f32;
    let per = (wf + hf) * 2.0;
    let mut s = ((s % per) + per) % per;
    if s <= wf {
        return (x as f32 + s, y as f32);
    }
    s -= wf;
    if s <= hf {
        return (x as f32 + wf, y as f32 + s);
    }
    s -= hf;
    if s <= wf {
        return (x as f32 + wf - s, y as f32 + hf);
    }
    s -= wf;
    (x as f32, y as f32 + hf - s)
}

fn paint_food(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px as f32;
    for f in &world.foods {
        let (mut x, mut y) = layout.cell_to_px(f.pos);
        x += ox as f32;
        y += oy as f32;
        let pulse = 0.5 + 0.5 * (t * 5.0 + f.pos.x as f32).sin();
        let col = food_color(f.kind, pulse);
        let appear = smoothstep((f.age / 0.34).clamp(0.0, 1.0));
        let base_r = match f.kind {
            FoodKind::Byte => cell * 0.22,
            FoodKind::Cluster => cell * 0.30,
            FoodKind::Core => cell * (0.28 + 0.08 * pulse),
            FoodKind::Volt => cell * 0.24,
        };
        let r = base_r * (0.15 + 0.85 * appear);
        if f.age < 0.55 {
            let u = (f.age / 0.55).clamp(0.0, 1.0);
            let ring_r = r + (1.0 - u) * cell * 1.15;
            fb.ring_aa(x, y, ring_r, 1.05, col, (1.0 - u) * 0.85);
        }
        fb.stamp_glow(
            x,
            y,
            (r * 2.8).min(11.0),
            col,
            (0.38 + 0.22 * pulse) * appear,
        );
        match f.kind {
            FoodKind::Byte => {
                fb.stamp_diamond(x, y, r * 1.35, 0.0, col, appear);
                fb.stamp_disk_aa(x, y, (r * 0.35).max(0.6), WHITE, appear);
            }
            FoodKind::Cluster => {
                fb.stamp_disk_aa(x, y, r * 0.32, col.lerp(WHITE, 0.3), appear);
                for k in 0..3 {
                    let a = t * 2.7 + k as f32 * (TAU / 3.0);
                    let nx = x + a.cos() * r * 0.88;
                    let ny = y + a.sin() * r * 0.88;
                    fb.stamp_capsule(x, y, nx, ny, 0.55, col.scale(0.7), 0.55 * appear);
                    fb.stamp_disk_aa(nx, ny, r * 0.48, col, appear);
                    fb.stamp_glow(nx, ny, r * 1.5, col, 0.22 * appear);
                }
            }
            FoodKind::Core => {
                let rot = t * 1.65 + f.age * 0.4 + f.pos.x as f32 * 0.2;
                fb.stamp_diamond(x, y, r * 1.7, rot, col, appear);
                fb.stamp_diamond(
                    x,
                    y,
                    r * 0.85,
                    rot + PI * 0.25,
                    WHITE.lerp(col, 0.35),
                    appear,
                );
                fb.stamp_disk_aa(x, y, r * 0.22, WHITE, appear);
                fb.ring_aa(
                    x,
                    y,
                    r * 1.85 + 0.6 * pulse,
                    0.7,
                    MAGENTA_HOT,
                    0.35 * appear,
                );
            }
            FoodKind::Volt => {
                fb.stamp_disk_aa(x, y, r, col, appear);
                fb.line(
                    x.round() as i32,
                    (y - r * 1.5).round() as i32,
                    x.round() as i32,
                    (y + r * 1.5).round() as i32,
                    WHITE.fade(appear),
                );
                volt_crackle(fb, x, y, r * 1.8, t, f.pos, col.lerp(WHITE, 0.4), appear);
            }
        }
    }
}

fn volt_crackle(
    fb: &mut Framebuf,
    x: f32,
    y: f32,
    reach: f32,
    t: f32,
    pos: Cell,
    col: Rgb,
    a: f32,
) {
    let tick = (t * 20.0).floor();
    for k in 0..4 {
        let h0 = hash_noise(pos.x + k * 9, pos.y, tick);
        if h0 < 0.38 {
            continue;
        }
        let mut px = x;
        let mut py = y;
        let mut ang = h0 * TAU;
        for seg in 0..3 {
            let j = hash_noise(pos.x, pos.y + seg + k, tick) - 0.5;
            ang += j * 1.55;
            let nx = px + ang.cos() * reach * 0.42;
            let ny = py + ang.sin() * reach * 0.42;
            fb.line(
                px.round() as i32,
                py.round() as i32,
                nx.round() as i32,
                ny.round() as i32,
                col.fade(a * (0.7 - seg as f32 * 0.18)),
            );
            px = nx;
            py = ny;
        }
    }
}

fn paint_powers(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px as f32;
    for p in &world.powers {
        let (mut x, mut y) = layout.cell_to_px(p.pos);
        x += ox as f32;
        y += oy as f32;
        let col = power_color(p.kind);
        let blink = if p.life < 3.0 {
            if (t * 10.0).sin() > 0.0 {
                1.0
            } else {
                0.15
            }
        } else {
            1.0
        };
        if blink < 0.2 {
            continue;
        }
        let appear = smoothstep((p.age / 0.28).clamp(0.0, 1.0));
        let a = blink * appear;
        fb.stamp_glow(x, y, cell * 1.05, col, 0.55 * a);
        fb.ring_aa(
            x,
            y,
            cell * 0.36 + 0.5 * (t * 6.0).sin(),
            0.85,
            col,
            0.8 * a,
        );
        match p.kind {
            PowerKind::Ghost => {
                fb.circle(x, y, cell * 0.28, ICE.fade(a));
                fb.stamp_disk_aa(x, y, 1.1, WHITE, a);
            }
            PowerKind::Magnet => {
                for k in 0..4 {
                    let ang = t * 3.2 + k as f32 * (TAU / 4.0);
                    fb.stamp_disk_aa(
                        x + ang.cos() * cell * 0.28,
                        y + ang.sin() * cell * 0.22,
                        0.9,
                        GOLD,
                        a,
                    );
                }
                fb.stamp_disk_aa(x, y, 1.15, WHITE, a);
            }
            PowerKind::Overclock => {
                let s = cell * 0.28;
                fb.line(
                    (x - s * 0.2).round() as i32,
                    (y - s).round() as i32,
                    (x + s * 0.35).round() as i32,
                    y.round() as i32,
                    MAGENTA_HOT.fade(a),
                );
                fb.line(
                    (x + s * 0.35).round() as i32,
                    y.round() as i32,
                    (x - s * 0.25).round() as i32,
                    (y + s).round() as i32,
                    WHITE.fade(a),
                );
            }
            PowerKind::Fork => {
                let s = cell * 0.32;
                fb.line(
                    x.round() as i32,
                    (y + s * 0.6).round() as i32,
                    x.round() as i32,
                    y.round() as i32,
                    GREEN.fade(a),
                );
                fb.line(
                    x.round() as i32,
                    y.round() as i32,
                    (x - s * 0.55).round() as i32,
                    (y - s * 0.55).round() as i32,
                    GREEN.fade(a),
                );
                fb.line(
                    x.round() as i32,
                    y.round() as i32,
                    (x + s * 0.55).round() as i32,
                    (y - s * 0.55).round() as i32,
                    GREEN.fade(a),
                );
            }
        }
    }
}

fn paint_portals(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px as f32;
    for p in &world.portals {
        let (mut ax, mut ay) = layout.cell_to_px(p.a);
        let (mut bx, mut by) = layout.cell_to_px(p.b);
        ax += ox as f32;
        ay += oy as f32;
        bx += ox as f32;
        by += oy as f32;
        portal_link(fb, ax, ay, bx, by, p.hue, t, cell);
        for (x, y, phase) in [(ax, ay, 0.0), (bx, by, 1.0)] {
            paint_portal_mouth(fb, x, y, cell, p.hue, t, phase);
        }
    }
}

fn paint_portal_mouth(fb: &mut Framebuf, x: f32, y: f32, cell: f32, hue: f32, t: f32, phase: f32) {
    let col = neon_hue(hue + t * 0.16 + phase * 0.05);
    let r = cell * (0.34 + 0.09 * (t * 6.0 + phase * 2.0).sin());
    fb.stamp_glow(x, y, (r * 2.2).min(12.0), col, 0.7);
    fb.ring_aa(x, y, r, 1.1, col, 0.9);
    fb.ring_aa(x, y, r * 0.62, 0.7, col.lerp(WHITE, 0.35), 0.55);
    // event horizon
    fb.stamp_disk_aa(x, y, r * 0.38, VOID, 0.88);
    fb.stamp_disk_aa(x, y, r * 0.16, col.scale(0.35), 0.7);
    // swirl
    for i in 0..16 {
        let u = i as f32 / 16.0;
        let a = t * 4.2 + u * TAU * 1.7 + phase * 2.1;
        let rr = r * (0.22 + 0.78 * u);
        let px = x + a.cos() * rr;
        let py = y + a.sin() * rr;
        fb.mix_px(
            px.round() as i32,
            py.round() as i32,
            neon_hue(hue + u * 0.2 + t * 0.1),
            0.55,
        );
    }
}

fn portal_link(fb: &mut Framebuf, ax: f32, ay: f32, bx: f32, by: f32, hue: f32, t: f32, cell: f32) {
    let dx = bx - ax;
    let dy = by - ay;
    let len = dx.hypot(dy);
    if len < cell * 0.5 || len > 220.0 {
        return;
    }
    let px = -dy / len;
    let py = dx / len;
    let bend = (12.0 + cell * 1.4) * (t * 1.35 + hue * 4.0).sin();
    let c1x = (ax + bx) * 0.5 + px * bend;
    let c1y = (ay + by) * 0.5 + py * bend;
    let steps = (len * 0.65).clamp(18.0, 42.0) as i32;
    let dash_phase = (t * 9.0) as i32;
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let a = 1.0 - u;
        let x = a * a * ax + 2.0 * a * u * c1x + u * u * bx;
        let y = a * a * ay + 2.0 * a * u * c1y + u * u * by;
        if ((i + dash_phase) & 1) == 0 {
            continue;
        }
        let c = neon_hue(hue + u * 0.18 + t * 0.05).scale(0.55);
        fb.add_px(x.round() as i32, y.round() as i32, c);
        if i % 5 == 0 {
            fb.stamp_glow(x, y, 3.2, c, 0.22);
        }
    }
}

fn paint_hunters(fb: &mut Framebuf, layout: &Layout, world: &World, t: f32, ox: i32, oy: i32) {
    let cell = layout.cell_px as f32;
    let (hhx, hhy) = world.visual_head();
    let head_x = layout.px_x as f32 + (hhx + 0.5) * cell + ox as f32;
    let head_y = layout.px_y as f32 + (hhy + 0.5) * cell + oy as f32;
    for h in &world.hunters {
        let a = if world.alive {
            (h.step_accum / h.period).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let dx = h.pos.x - h.prev.x;
        let dy = h.pos.y - h.prev.y;
        let (gx, gy) = if dx.abs() > 1 || dy.abs() > 1 {
            (h.pos.x as f32, h.pos.y as f32)
        } else {
            (
                h.prev.x as f32 + dx as f32 * a,
                h.prev.y as f32 + dy as f32 * a,
            )
        };
        let x = layout.px_x as f32 + (gx + 0.5) * cell + ox as f32;
        let y = layout.px_y as f32 + (gy + 0.5) * cell + oy as f32;
        let dist = (x - head_x).hypot(y - head_y) / cell.max(1.0);
        let lunge = h.period < world.step_period * 0.78;
        let freq = (4.5 + 14.0 / (1.0 + dist)) * if lunge { 1.85 } else { 1.0 };
        let pulse = 0.5 + 0.5 * (t * freq).sin();
        let (fdx, fdy) = h.dir.delta();
        let mut fx = fdx as f32;
        let mut fy = fdy as f32;
        let fl = fx.hypot(fy).max(1.0);
        fx /= fl;
        fy /= fl;
        let ang = fy.atan2(fx);

        hunt_cone(fb, x, y, head_x, head_y, cell, pulse, dist);
        if lunge {
            fb.stamp_glow(x, y, cell * 1.15, ORANGE, 0.4 + 0.2 * pulse);
        }
        fb.stamp_glow(x, y, cell * (0.85 + 0.25 * pulse), RED, 0.45 + 0.25 * pulse);
        fb.stamp_diamond(x, y, cell * 0.38, ang, RED.lerp(ORANGE, 0.25 * pulse), 0.95);
        fb.stamp_diamond(x, y, cell * 0.16, ang, RED.lerp(WHITE, 0.4 * pulse), 0.9);
        fb.stamp_disk_aa(x, y, 0.7, WHITE, 0.85);

        let open = 0.45 + 0.55 * pulse;
        let px = -fy;
        let py = fx;
        let jx = x + fx * cell * 0.58;
        let jy = y + fy * cell * 0.58;
        let wx = px * cell * 0.34 * open;
        let wy = py * cell * 0.34 * open;
        let jaw = RED.lerp(WHITE, 0.2 * pulse);
        fb.stamp_capsule(x + wx, y + wy, jx, jy, 0.7, jaw, 0.9);
        fb.stamp_capsule(x - wx, y - wy, jx, jy, 0.7, jaw, 0.9);

        if dist < 6.5 && world.alive {
            dashed_aim(
                fb,
                x,
                y,
                head_x,
                head_y,
                t,
                (1.0 - dist / 6.5).clamp(0.0, 1.0),
            );
        }
    }
}

fn hunt_cone(
    fb: &mut Framebuf,
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
    cell: f32,
    pulse: f32,
    dist: f32,
) {
    let dx = tx - x;
    let dy = ty - y;
    let len = dx.hypot(dy).max(1.0);
    let fx = dx / len;
    let fy = dy / len;
    let px = -fy;
    let py = fx;
    let reach = (cell * 2.6).min(len * 0.85);
    let alpha = (0.22 + 0.18 * pulse) * (1.2 / (1.0 + dist * 0.15));
    for i in 1..=7 {
        let u = i as f32 / 7.0;
        let cx = x + fx * reach * u;
        let cy = y + fy * reach * u;
        let w = u * cell * 0.62;
        let a = alpha * (1.0 - u);
        fb.mix_px(
            (cx + px * w).round() as i32,
            (cy + py * w).round() as i32,
            RED,
            a,
        );
        fb.mix_px(
            (cx - px * w).round() as i32,
            (cy - py * w).round() as i32,
            RED,
            a,
        );
        fb.mix_px(
            cx.round() as i32,
            cy.round() as i32,
            RED.scale(0.6),
            a * 0.5,
        );
    }
}

fn dashed_aim(fb: &mut Framebuf, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, a: f32) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = dx.hypot(dy).max(1.0);
    let steps = (len * 0.55).clamp(8.0, 28.0) as i32;
    let phase = (t * 14.0) as i32;
    let c = RED.scale(0.45 * a);
    for i in 0..=steps {
        if ((i + phase) & 1) == 0 {
            continue;
        }
        let u = i as f32 / steps as f32;
        fb.add_px(
            (x0 + dx * u).round() as i32,
            (y0 + dy * u).round() as i32,
            c,
        );
    }
}

fn paint_snake(
    fb: &mut Framebuf,
    layout: &Layout,
    world: &World,
    pal: crate::palette::SkinPalette,
    t: f32,
    ox: i32,
    oy: i32,
) {
    let n = world.body.len();
    if n == 0 {
        return;
    }
    let cell = layout.cell_px as f32;
    let ghost = world.has_power(PowerKind::Ghost);
    let fork = world.has_power(PowerKind::Fork);
    let overclock = world.has_power(PowerKind::Overclock);
    let magnet = world.has_power(PowerKind::Magnet);
    let combo = world.combo;
    let alpha = if world.alive { world.step_alpha } else { 1.0 };

    if overclock && world.alive {
        for k in 1..=4 {
            let fa = (alpha * (1.0 - k as f32 / 5.0)).clamp(0.0, 1.0);
            let gpts = snake_pts(world, layout, ox, oy, fa);
            let fade = 0.22 / k as f32;
            draw_tube(
                fb, &gpts, cell, pal, t, MAGENTA, fade, false, 0, false, 0.72,
            );
        }
    }

    let mut pts = snake_pts(world, layout, ox, oy, alpha);
    let (hx0, hy0) = pts[0];
    let mut seg_a = vec![1.0f32; n];
    let mut seg_scale = vec![1.0f32; n];

    if !world.alive {
        death_rings(fb, hx0, hy0, world, t, pal);
        for i in 0..n {
            let d = segment_death(i, n, world.death_t, world.death);
            pts[i].0 += d.ox;
            pts[i].1 += d.oy;
            seg_a[i] = d.alpha;
            seg_scale[i] = d.scale;
            if d.local > 0.08 {
                death_bits(fb, pts[i].0, pts[i].1, d.local, i, pal, world.death, cell);
            }
        }
    }

    if world.alive {
        head_afterimages(fb, &pts, cell, pal, combo);
    }

    if combo >= 4 {
        let fringe_a = if combo >= 8 { 0.42 } else { 0.28 };
        draw_tube(
            fb, &pts, cell, pal, t, pal.body_a, fringe_a, true, combo, ghost, 1.22,
        );
    }

    // glow pass — every other vertex to keep kernels cheap
    let glow_step = if n > 28 { 2 } else { 1 };
    let bloom = if combo >= 8 { 1.35 } else { 1.0 };
    for i in (0..n).step_by(glow_step) {
        if seg_a[i] < 0.05 {
            continue;
        }
        let (x, y) = pts[i];
        let u = i as f32 / n.max(1) as f32;
        let gcol = if ghost {
            pal.glow.lerp(ICE, 0.55)
        } else if combo >= 4 {
            neon_hue(t * 0.22 + u * 0.4)
                .scale(0.45)
                .add(pal.glow.scale(0.4))
        } else {
            pal.glow
        };
        let rad = (cell * (0.72 - 0.22 * u) * bloom).min(11.0);
        fb.stamp_glow(x, y, rad, gcol, 0.22 * (1.0 - u * 0.45) * seg_a[i]);
    }

    draw_tube_full(
        fb, &pts, &seg_a, &seg_scale, cell, pal, t, ghost, combo, world,
    );

    // traveling specular + data packets
    if world.alive || world.death_t < 0.45 {
        let max_seg = cell * 1.75;
        let total = poly_len(&pts, max_seg);
        if total > 1.0 {
            let spec_d = (t * 26.0).rem_euclid(total);
            if let Some((sx, sy)) = sample_poly(&pts, spec_d, max_seg) {
                fb.stamp_glow(sx, sy, cell * 0.55, pal.head_hot, 0.55);
                fb.stamp_disk_aa(sx, sy, 0.85, WHITE, 0.85);
            }
            for k in 0..3 {
                let d = (t * 18.0 + k as f32 * total / 3.0).rem_euclid(total);
                if let Some((px, py)) = sample_poly(&pts, d, max_seg) {
                    fb.add_px(px.round() as i32, py.round() as i32, pal.head_hot);
                }
            }
        }
    }

    if combo >= 8 && world.alive {
        combo_arcs(fb, &pts, cell, t, n);
    }

    let (hx, hy) = pts[0];
    let head_a = seg_a[0];
    if head_a > 0.04 {
        paint_head(
            fb,
            world,
            &pts,
            hx,
            hy,
            cell,
            pal,
            t,
            ghost,
            fork,
            magnet,
            combo,
            head_a,
            seg_scale[0],
        );
    }
}

fn snake_pts(world: &World, layout: &Layout, ox: i32, oy: i32, alpha: f32) -> Vec<(f32, f32)> {
    let cell = layout.cell_px as f32;
    let n = world.body.len();
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let (gx, gy) = visual_segment_alpha(world, i, alpha);
        pts.push((
            layout.px_x as f32 + (gx + 0.5) * cell + ox as f32,
            layout.px_y as f32 + (gy + 0.5) * cell + oy as f32,
        ));
    }
    pts
}

fn visual_segment_alpha(world: &World, i: usize, alpha: f32) -> (f32, f32) {
    let cur = world.body.get(i).copied();
    let prev = world.prev_body.get(i).copied().or(cur);
    match (prev, cur) {
        (Some(p), Some(c)) => {
            let dx = c.x - p.x;
            let dy = c.y - p.y;
            if dx.abs() > 1 || dy.abs() > 1 {
                (c.x as f32, c.y as f32)
            } else {
                (
                    p.x as f32 + dx as f32 * alpha,
                    p.y as f32 + dy as f32 * alpha,
                )
            }
        }
        (None, Some(c)) | (Some(c), None) => (c.x as f32, c.y as f32),
        _ => (0.0, 0.0),
    }
}

fn linked(a: (f32, f32), b: (f32, f32), cell: f32) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < cell * 1.75
}

fn poly_len(pts: &[(f32, f32)], max_seg: f32) -> f32 {
    let mut s = 0.0;
    for w in pts.windows(2) {
        let d = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        if d > 0.01 && d <= max_seg {
            s += d;
        }
    }
    s
}

fn sample_poly(pts: &[(f32, f32)], mut dist: f32, max_seg: f32) -> Option<(f32, f32)> {
    if pts.len() < 2 {
        return pts.first().copied();
    }
    for w in pts.windows(2) {
        let dx = w[1].0 - w[0].0;
        let dy = w[1].1 - w[0].1;
        let d = dx.hypot(dy);
        if d < 0.01 || d > max_seg {
            continue;
        }
        if dist <= d {
            let t = dist / d;
            return Some((w[0].0 + dx * t, w[0].1 + dy * t));
        }
        dist -= d;
    }
    None
}

fn taper(u: f32) -> f32 {
    (1.0 - 0.58 * u * u).max(0.26)
}

fn draw_tube(
    fb: &mut Framebuf,
    pts: &[(f32, f32)],
    cell: f32,
    pal: crate::palette::SkinPalette,
    t: f32,
    tint: Rgb,
    alpha: f32,
    rainbow: bool,
    combo: u32,
    ghost: bool,
    width_mul: f32,
) {
    let n = pts.len();
    for i in 0..n.saturating_sub(1) {
        if !linked(pts[i], pts[i + 1], cell) {
            continue;
        }
        let u = i as f32 / n.max(1) as f32;
        let r = cell * 0.30 * taper(u) * width_mul;
        let mut col = if rainbow {
            neon_hue(t * 0.28 + u * 0.45 + i as f32 * 0.03)
        } else {
            tint.lerp(pal.body_b, u)
        };
        if ghost {
            col = col.lerp(ICE, 0.4);
        }
        if combo >= 8 && rainbow {
            col = col.lerp(WHITE, 0.15);
        }
        fb.stamp_capsule(
            pts[i].0,
            pts[i].1,
            pts[i + 1].0,
            pts[i + 1].1,
            r,
            col,
            alpha,
        );
    }
}

fn draw_tube_full(
    fb: &mut Framebuf,
    pts: &[(f32, f32)],
    seg_a: &[f32],
    seg_scale: &[f32],
    cell: f32,
    pal: crate::palette::SkinPalette,
    t: f32,
    ghost: bool,
    combo: u32,
    world: &World,
) {
    let n = pts.len();
    let flick = if ghost {
        ice_flicker(t)
            * if world.power_left(PowerKind::Ghost) < 1.15 {
                ice_flicker(t * 1.8)
            } else {
                1.0
            }
    } else {
        1.0
    };
    for i in 0..n.saturating_sub(1) {
        let a = (seg_a[i].min(seg_a[i + 1])) * if ghost { 0.48 * flick } else { 1.0 };
        if a < 0.04 {
            continue;
        }
        if !linked(pts[i], pts[i + 1], cell) {
            fb.stamp_disk_aa(
                pts[i].0,
                pts[i].1,
                cell * 0.22 * seg_scale[i],
                pal.body_a,
                a,
            );
            continue;
        }
        if ghost && hash_noise(i as i32 * 17, 3, t) > 0.90 {
            continue;
        }
        let u = i as f32 / n.max(1) as f32;
        let tap = taper(u) * (seg_scale[i] + seg_scale[i + 1]) * 0.5;
        let r_mid = cell * 0.29 * tap;
        let r_out = r_mid + 0.75;
        let r_core = (r_mid * 0.38).max(0.55);

        let mut col = pal.body_a.lerp(pal.body_b, u);
        if combo >= 4 {
            let hue = neon_hue(t * 0.22 + u * 0.38);
            col = col.lerp(hue, if combo >= 8 { 0.7 } else { 0.48 });
        }
        let spec = ((t * 2.9 - u * 6.2).sin() * 0.5 + 0.5).powf(4.0);
        col = col.lerp(pal.head_hot, spec * 0.5);
        if ghost {
            col = col.lerp(ICE, 0.55).scale(0.72 + 0.28 * flick);
        }
        let outer = pal
            .trail
            .lerp(col, 0.4)
            .scale(if ghost { 0.7 } else { 0.85 });

        if ghost {
            fb.stamp_capsule(
                pts[i].0 - 0.8,
                pts[i].1,
                pts[i + 1].0 - 0.8,
                pts[i + 1].1,
                r_out,
                CYAN.scale(0.45),
                a * 0.35,
            );
            fb.stamp_capsule(
                pts[i].0 + 0.8,
                pts[i].1,
                pts[i + 1].0 + 0.8,
                pts[i + 1].1,
                r_out,
                MAGENTA.scale(0.35),
                a * 0.3,
            );
        }

        fb.stamp_capsule(
            pts[i].0,
            pts[i].1,
            pts[i + 1].0,
            pts[i + 1].1,
            r_out,
            outer,
            a,
        );
        fb.stamp_capsule(
            pts[i].0,
            pts[i].1,
            pts[i + 1].0,
            pts[i + 1].1,
            r_mid,
            col,
            a,
        );
        fb.stamp_capsule(
            pts[i].0,
            pts[i].1,
            pts[i + 1].0,
            pts[i + 1].1,
            r_core,
            pal.head_hot.lerp(WHITE, spec),
            a * 0.85,
        );
        fb.stamp_disk_aa(pts[i].0, pts[i].1, r_mid * 0.92, col, a);
    }
    if n > 0 && seg_a[n - 1] > 0.04 {
        let u = 1.0;
        let r = cell * 0.22 * taper(u) * seg_scale[n - 1];
        let col = pal.body_b.lerp(pal.trail, 0.4);
        fb.stamp_disk_aa(pts[n - 1].0, pts[n - 1].1, r, col, seg_a[n - 1] * flick);
    }
}

fn head_afterimages(
    fb: &mut Framebuf,
    pts: &[(f32, f32)],
    cell: f32,
    pal: crate::palette::SkinPalette,
    combo: u32,
) {
    let max_seg = cell * 1.75;
    for g in 1..=5 {
        let dist = cell * 0.30 * g as f32;
        if let Some((x, y)) = sample_poly(pts, dist, max_seg) {
            let fade = 0.40 / g as f32;
            let mut col = pal.head.lerp(pal.trail, g as f32 / 5.0);
            if combo >= 4 {
                col = col.lerp(neon_hue(g as f32 * 0.12), 0.4);
            }
            fb.stamp_disk_aa(x, y, cell * 0.20 * (1.0 - g as f32 * 0.1), col, fade);
            if g <= 2 {
                fb.stamp_glow(x, y, cell * 0.48, pal.glow, fade * 0.45);
            }
        }
    }
}

fn paint_head(
    fb: &mut Framebuf,
    world: &World,
    pts: &[(f32, f32)],
    hx: f32,
    hy: f32,
    cell: f32,
    pal: crate::palette::SkinPalette,
    t: f32,
    ghost: bool,
    fork: bool,
    magnet: bool,
    combo: u32,
    head_a: f32,
    scale: f32,
) {
    let flick = if ghost { ice_flicker(t) } else { 1.0 };
    let mut head_col = if ghost {
        ICE.lerp(WHITE, 0.25 * flick)
    } else {
        pal.head.lerp(pal.head_hot, 0.4 + 0.3 * (t * 6.0).sin())
    };
    if combo >= 4 {
        head_col = head_col.lerp(neon_hue(t * 0.35), if combo >= 8 { 0.45 } else { 0.25 });
    }
    let bloom = if combo >= 8 { 1.25 } else { 1.0 };
    fb.stamp_glow(
        hx,
        hy,
        (cell * 1.05 * bloom).min(12.0),
        head_col,
        (0.62 + if combo >= 8 { 0.28 } else { 0.0 }) * head_a,
    );
    if combo >= 8 {
        fb.stamp_disk_aa(
            hx - 1.1,
            hy,
            cell * 0.30 * scale,
            RED.scale(0.45),
            0.35 * head_a,
        );
        fb.stamp_disk_aa(
            hx + 1.1,
            hy,
            cell * 0.30 * scale,
            CYAN.scale(0.45),
            0.35 * head_a,
        );
    }
    fb.stamp_disk_aa(
        hx,
        hy,
        cell * 0.34 * scale,
        head_col,
        head_a * if ghost { 0.55 * flick } else { 1.0 },
    );
    fb.stamp_disk_aa(hx, hy, cell * 0.15 * scale, WHITE, head_a);

    let (mut fx, mut fy) = {
        let (dx, dy) = world.dir.delta();
        (dx as f32, dy as f32)
    };
    if pts.len() >= 2 && linked(pts[0], pts[1], cell) {
        fx = pts[0].0 - pts[1].0;
        fy = pts[0].1 - pts[1].1;
        let l = fx.hypot(fy).max(0.001);
        fx /= l;
        fy /= l;
    }
    let px = -fy;
    let py = fx;
    let ex = hx + fx * cell * 0.16 * scale;
    let ey = hy + fy * cell * 0.16 * scale;
    let spread = cell * 0.13 * scale;
    let eye = if ghost { CYAN } else { pal.eye };
    fb.stamp_disk_aa(ex + px * spread, ey + py * spread, 0.85, eye, head_a);
    fb.stamp_disk_aa(ex - px * spread, ey - py * spread, 0.85, eye, head_a);
    fb.add_px(
        (ex + px * spread).round() as i32,
        (ey + py * spread - 0.6).round() as i32,
        WHITE.fade(head_a),
    );
    fb.add_px(
        (ex - px * spread).round() as i32,
        (ey - py * spread - 0.6).round() as i32,
        WHITE.fade(head_a),
    );
    for k in 1..=3 {
        fb.mix_px(
            (hx + fx * cell * 0.22 * k as f32).round() as i32,
            (hy + fy * cell * 0.22 * k as f32).round() as i32,
            pal.head_hot,
            0.28 / k as f32 * head_a,
        );
    }

    if fork {
        let wob = 2.0 * (t * 8.0).sin().abs();
        fb.ring_aa(hx, hy, cell * 0.52 + wob, 1.0, GREEN, 0.75 * head_a);
        fb.ring_aa(
            hx,
            hy,
            cell * 0.78 + wob * 0.5,
            0.7,
            GREEN.scale(0.7),
            0.4 * head_a,
        );
        fb.stamp_glow(hx, hy, cell * 1.2, GREEN, 0.28 * head_a);
    }
    if magnet {
        fb.ring_aa(
            hx,
            hy,
            cell * 0.72 + (t * 5.0).sin() * 0.6,
            0.7,
            GOLD.scale(0.75),
            0.45 * head_a,
        );
        for k in 0..5 {
            let a = t * 3.6 + k as f32 * (TAU / 5.0);
            let ox = hx + a.cos() * cell * 0.78;
            let oy = hy + a.sin() * cell * 0.58;
            fb.stamp_disk_aa(ox, oy, 1.1, GOLD, head_a);
            fb.stamp_glow(ox, oy, 3.2, GOLD, 0.35 * head_a);
        }
    }
}

fn combo_arcs(fb: &mut Framebuf, pts: &[(f32, f32)], cell: f32, t: f32, n: usize) {
    if n < 2 {
        return;
    }
    for k in 0..4 {
        let idx = (((t * 7.0 + k as f32 * 1.7).sin() * 0.5 + 0.5) * (n - 1) as f32) as usize;
        let idx = idx.min(n - 1);
        let (x, y) = pts[idx];
        let h = hash_noise(idx as i32, k, t.floor());
        let ang = h * TAU;
        let reach = cell * (0.5 + 0.7 * hash_noise(k, idx as i32, t));
        let col = neon_hue(t * 0.4 + k as f32 * 0.2);
        let mut px = x;
        let mut py = y;
        for s in 0..3 {
            let a = ang + (hash_noise(s, k, t.floor()) - 0.5) * 1.8;
            let nx = px + a.cos() * reach * 0.4;
            let ny = py + a.sin() * reach * 0.4;
            fb.line(
                px.round() as i32,
                py.round() as i32,
                nx.round() as i32,
                ny.round() as i32,
                col.scale(0.55),
            );
            px = nx;
            py = ny;
        }
    }
}

struct DeathVis {
    ox: f32,
    oy: f32,
    alpha: f32,
    scale: f32,
    local: f32,
}

fn segment_death(i: usize, n: usize, death_t: f32, reason: Option<Death>) -> DeathVis {
    let u = if n <= 1 {
        0.0
    } else {
        i as f32 / (n - 1) as f32
    };
    // tail (u=1) detonates first; head last. Wave spans ~0.8s.
    let delay = (1.0 - u) * 0.52;
    let local = ((death_t - delay) / 0.30).clamp(0.0, 1.0);
    let seed = hash_noise(i as i32 * 13, 7, 0.11);
    let kick = match reason {
        Some(Death::Hunter) => 1.25,
        Some(Death::Firewall) | Some(Death::Shrink) => 1.1,
        _ => 1.0,
    };
    let ang = seed * TAU + death_t * 1.8;
    let fly = local.powf(0.62) * (9.0 + seed * 24.0) * kick;
    DeathVis {
        ox: ang.cos() * fly,
        oy: ang.sin() * fly - local * 7.0,
        alpha: (1.0 - local).powf(0.85),
        scale: (1.0 - local * 0.72).max(0.12),
        local,
    }
}

fn death_bits(
    fb: &mut Framebuf,
    x: f32,
    y: f32,
    local: f32,
    i: usize,
    pal: crate::palette::SkinPalette,
    reason: Option<Death>,
    cell: f32,
) {
    let tint = match reason {
        Some(Death::Hunter) | Some(Death::Firewall) => RED,
        Some(Death::Shrink) => ORANGE,
        _ => pal.head,
    };
    let fade = (1.0 - local).clamp(0.0, 1.0);
    for b in 0..4 {
        let s = hash_noise(i as i32, b, local * 4.0);
        let a = s * TAU;
        let d = local * (5.0 + s * 12.0);
        let px = x + a.cos() * d;
        let py = y + a.sin() * d;
        let c = pal.body_a.lerp(tint, local).lerp(WHITE, local * 0.35);
        fb.add_px(px.round() as i32, py.round() as i32, c.fade(fade));
        if b == 0 {
            fb.stamp_disk_aa(px, py, 0.7, c, fade * 0.6);
        }
    }
    if local > 0.35 {
        fb.stamp_glow(x, y, (cell * 0.7).min(8.0), tint, 0.2 * fade);
    }
}

fn death_rings(
    fb: &mut Framebuf,
    hx: f32,
    hy: f32,
    world: &World,
    _t: f32,
    pal: crate::palette::SkinPalette,
) {
    let dt = world.death_t;
    if dt > 0.7 {
        return;
    }
    let col = match world.death {
        Some(Death::Hunter) | Some(Death::Firewall) => RED,
        Some(Death::Shrink) => ORANGE,
        _ => pal.head,
    };
    let fade = (1.0 - dt / 0.7).clamp(0.0, 1.0);
    fb.ring_aa(hx, hy, dt * 42.0, 1.2, col, fade * 0.7);
    fb.ring_aa(hx, hy, dt * 26.0 + 4.0, 0.9, WHITE, fade * 0.4);
    fb.stamp_glow(hx, hy, (8.0 + dt * 10.0).min(16.0), col, 0.35 * fade);
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash_noise(x: i32, y: i32, t: f32) -> f32 {
    let n = x.wrapping_mul(374761393)
        ^ y.wrapping_mul(668265263)
        ^ ((t * 8.0) as i32).wrapping_mul(1274126177);
    let n = n.bitrotate_left(13).wrapping_mul(1274126177);
    (n as u32) as f32 / u32::MAX as f32
}

trait Rot {
    fn bitrotate_left(self, n: u32) -> Self;
}
impl Rot for i32 {
    fn bitrotate_left(self, n: u32) -> Self {
        ((self as u32).rotate_left(n)) as i32
    }
}
