use rand::Rng;

use crate::palette::{ORANGE, RED, WHITE};
use crate::render::buffer::Framebuf;
use crate::types::Rgb;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Spark,
    Ember,
    Ring,
    Glyph,
    Debris,
    Sparkle,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Rgb,
    pub size: f32,
    pub kind: PartKind,
    pub glyph: char,
}

#[derive(Clone, Debug)]
pub struct Floater {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub text: String,
    pub life: f32,
    pub max_life: f32,
    pub color: Rgb,
}

#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub ps: Vec<Particle>,
    pub floaters: Vec<Floater>,
}

const MAX_PARTS: usize = 700;

impl ParticleSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.ps.clear();
        self.floaters.clear();
    }

    pub fn burst<R: Rng>(&mut self, rng: &mut R, x: f32, y: f32, color: Rgb, n: i32, speed: f32) {
        if self.ps.len() > MAX_PARTS {
            return;
        }
        let glyphs = ['0', '1', '*', '+', 'x', '/', '\\', '·', '#', '¥'];
        let room = (MAX_PARTS - self.ps.len()) as i32;
        let n = n.min(room);
        for _ in 0..n {
            let a = rng.gen::<f32>() * std::f32::consts::TAU;
            let s = speed * (0.32 + rng.gen::<f32>() * 0.95);
            let life = 0.22 + rng.gen::<f32>() * 0.62;
            let roll = rng.gen::<f32>();
            let (kind, size, vx, vy, glyph, col) = if roll < 0.12 {
                (
                    PartKind::Glyph,
                    1.0,
                    a.cos() * s * 0.5,
                    a.sin() * s * 0.5 - 5.0,
                    glyphs[rng.gen_range(0..glyphs.len())],
                    color.lerp(WHITE, 0.35),
                )
            } else if roll < 0.34 {
                (
                    PartKind::Ember,
                    0.85 + rng.gen::<f32>() * 1.7,
                    a.cos() * s * 0.42,
                    a.sin() * s * 0.42 - 10.0,
                    '*',
                    color.lerp(ORANGE, 0.55),
                )
            } else if roll < 0.50 {
                (
                    PartKind::Sparkle,
                    0.45 + rng.gen::<f32>() * 1.05,
                    a.cos() * s * 0.68,
                    a.sin() * s * 0.68,
                    '·',
                    color.lerp(WHITE, 0.55),
                )
            } else {
                (
                    PartKind::Spark,
                    0.5 + rng.gen::<f32>() * 1.35,
                    a.cos() * s,
                    a.sin() * s,
                    '*',
                    if rng.gen::<f32>() < 0.28 {
                        WHITE
                    } else {
                        color
                    },
                )
            };
            self.ps.push(Particle {
                x,
                y,
                vx,
                vy,
                life,
                max_life: life,
                color: col,
                size,
                kind,
                glyph,
            });
        }
    }

    pub fn ring(&mut self, x: f32, y: f32, color: Rgb) {
        self.ps.push(Particle {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            life: 0.42,
            max_life: 0.42,
            color,
            size: 1.0,
            kind: PartKind::Ring,
            glyph: 'o',
        });
    }

    pub fn explode<R: Rng>(&mut self, rng: &mut R, x: f32, y: f32, color: Rgb) {
        self.burst(rng, x, y, color, 42, 40.0);
        self.burst(rng, x, y, WHITE, 16, 24.0);
        self.burst(rng, x, y, ORANGE, 10, 18.0);
        self.ring(x, y, color);
        self.ps.push(Particle {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            life: 0.58,
            max_life: 0.58,
            color: WHITE,
            size: 0.35,
            kind: PartKind::Ring,
            glyph: 'o',
        });
        let debris = ['░', '▒', '▓', '/', '\\', '#', '0', '1'];
        for _ in 0..14 {
            let a = rng.gen::<f32>() * std::f32::consts::TAU;
            let s = 8.0 + rng.gen::<f32>() * 20.0;
            let life = 0.5 + rng.gen::<f32>() * 0.75;
            self.ps.push(Particle {
                x,
                y,
                vx: a.cos() * s,
                vy: a.sin() * s - 7.0,
                life,
                max_life: life,
                color,
                size: 1.0,
                kind: PartKind::Debris,
                glyph: debris[rng.gen_range(0..debris.len())],
            });
        }
        let glyphs = ['0', '1', '¥', '¤', '*', '+'];
        for _ in 0..8 {
            let a = rng.gen::<f32>() * std::f32::consts::TAU;
            let s = 10.0 + rng.gen::<f32>() * 16.0;
            let life = 0.4 + rng.gen::<f32>() * 0.5;
            self.ps.push(Particle {
                x,
                y,
                vx: a.cos() * s,
                vy: a.sin() * s - 4.0,
                life,
                max_life: life,
                color: color.lerp(WHITE, 0.4),
                size: 1.0,
                kind: PartKind::Glyph,
                glyph: glyphs[rng.gen_range(0..glyphs.len())],
            });
        }
    }

    pub fn floater(&mut self, x: f32, y: f32, text: impl Into<String>, color: Rgb) {
        self.floaters.push(Floater {
            x,
            y,
            vy: -14.0,
            text: text.into(),
            life: 0.9,
            max_life: 0.9,
            color,
        });
    }

    pub fn rain_glyph<R: Rng>(&mut self, rng: &mut R, w: f32, color: Rgb) {
        if self.ps.len() > 400 {
            return;
        }
        let x = rng.gen::<f32>() * w;
        let life = 1.2 + rng.gen::<f32>() * 1.8;
        let glyphs = ['0', '1', '█', '▓', '░', '/', '\\', '¥', '¤', '·', '✦'];
        self.ps.push(Particle {
            x,
            y: -2.0,
            vx: 0.0,
            vy: 10.0 + rng.gen::<f32>() * 22.0,
            life,
            max_life: life,
            color,
            size: 1.0,
            kind: PartKind::Glyph,
            glyph: glyphs[rng.gen_range(0..glyphs.len())],
        });
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.ps {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            match p.kind {
                PartKind::Spark => {
                    p.vy += 10.0 * dt;
                    p.vx *= 0.985;
                }
                PartKind::Ember | PartKind::Debris => {
                    p.vy += 22.0 * dt;
                    p.vx *= 0.97;
                }
                PartKind::Sparkle => {
                    p.vx *= 0.90;
                    p.vy *= 0.90;
                }
                PartKind::Ring => p.size += dt * 30.0,
                PartKind::Glyph => {}
            }
            p.life -= dt;
        }
        self.ps.retain(|p| p.life > 0.0);
        if self.ps.len() > MAX_PARTS {
            let extra = self.ps.len() - MAX_PARTS;
            self.ps.drain(0..extra);
        }
        for f in &mut self.floaters {
            f.y += f.vy * dt;
            f.life -= dt;
        }
        self.floaters.retain(|f| f.life > 0.0);
    }

    pub fn draw(&self, fb: &mut Framebuf) {
        for p in &self.ps {
            let t = (p.life / p.max_life).clamp(0.0, 1.0);
            match p.kind {
                PartKind::Ring => {
                    let fade = t * t;
                    fb.ring_aa(p.x, p.y, p.size, 1.15, p.color, fade * 0.85);
                    fb.circle(p.x, p.y, p.size, p.color.fade(fade));
                }
                PartKind::Glyph | PartKind::Debris => {
                    let c = p.color.fade(t);
                    let col = p.x.round() as i32;
                    let row = (p.y / 2.0).round() as i32;
                    fb.put(
                        col,
                        row,
                        crate::render::buffer::Overlay {
                            ch: p.glyph,
                            fg: c,
                            bg: None,
                            bold: p.kind == PartKind::Glyph && t > 0.6,
                        },
                    );
                }
                PartKind::Ember => {
                    let c = p.color.lerp(RED, 1.0 - t).lerp(ORANGE, t * 0.3).fade(t);
                    let r = p.size * (0.45 + 0.55 * t);
                    fb.stamp_disk_aa(p.x, p.y, r, c, (0.55 + 0.45 * t).min(1.0));
                    if p.size > 0.9 {
                        fb.stamp_glow(p.x, p.y, p.size * 2.2, c, 0.28 * t);
                    }
                }
                PartKind::Sparkle => {
                    let tw = ((p.life * 22.0).sin().abs() * 0.65 + 0.35) * t;
                    let c = p.color.fade(tw);
                    let xi = p.x.round() as i32;
                    let yi = p.y.round() as i32;
                    fb.add_px(xi, yi, c);
                    fb.add_px(xi + 1, yi, c.scale(0.55));
                    fb.add_px(xi - 1, yi, c.scale(0.55));
                    fb.add_px(xi, yi + 1, c.scale(0.55));
                    fb.add_px(xi, yi - 1, c.scale(0.55));
                }
                PartKind::Spark => {
                    let c = p.color.fade(t);
                    let xi = p.x.round() as i32;
                    let yi = p.y.round() as i32;
                    fb.add_px(xi, yi, c);
                    let tx = (p.x - p.vx * 0.028).round() as i32;
                    let ty = (p.y - p.vy * 0.028).round() as i32;
                    fb.add_px(tx, ty, c.scale(0.5));
                    if p.size > 1.15 {
                        fb.stamp_glow(p.x, p.y, p.size * 1.35, c, 0.28 * t);
                    }
                }
            }
        }
        for f in &self.floaters {
            let t = (f.life / f.max_life).clamp(0.0, 1.0);
            crate::render::font::blit_glow(
                fb,
                f.x.round() as i32,
                f.y.round() as i32,
                &f.text,
                f.color.fade(t),
                1,
            );
        }
    }
}
