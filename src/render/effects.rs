use crate::render::buffer::Framebuf;
use crate::types::Rgb;

/// Blackbody-ish fire: red → orange → gold.
pub fn fire_rgb(pulse: f32) -> Rgb {
    let pulse = pulse.clamp(0.0, 1.0);
    crate::palette::RED
        .lerp(crate::palette::ORANGE, 0.28 + 0.5 * pulse)
        .lerp(crate::palette::GOLD, pulse * pulse * 0.5)
}

/// Dual-frequency ice flicker for Ghost power.
pub fn ice_flicker(t: f32) -> f32 {
    0.55 + 0.45 * ((t * 13.7).sin() * 0.55 + (t * 29.0).sin() * 0.45).abs()
}

#[derive(Clone, Debug)]
pub struct PostFx {
    pub shake: f32,
    pub shake_x: f32,
    pub shake_y: f32,
    pub glitch: f32,
    pub flash: Rgb,
    pub flash_t: f32,
    pub chroma: f32,
    pub hitstop: f32,
    pub pulse: f32,
    pub crt: bool,
}

impl Default for PostFx {
    fn default() -> Self {
        Self {
            shake: 0.0,
            shake_x: 0.0,
            shake_y: 0.0,
            glitch: 0.0,
            flash: Rgb::new(0, 0, 0),
            flash_t: 0.0,
            chroma: 0.0,
            hitstop: 0.0,
            pulse: 0.0,
            crt: true,
        }
    }
}

impl PostFx {
    pub fn punch(&mut self, amount: f32) {
        self.shake = self.shake.max(amount);
    }

    pub fn eat_juice(&mut self, combo: u32, color: Rgb) {
        self.punch(0.35 + combo as f32 * 0.08);
        self.flash = color;
        self.flash_t = 0.08 + (combo as f32 * 0.01).min(0.1);
        if combo >= 4 {
            self.glitch = self.glitch.max(0.25 + combo as f32 * 0.04);
        }
        if combo >= 8 {
            self.chroma = self.chroma.max(1.2);
        }
        self.hitstop = (0.018 + combo as f32 * 0.004).min(0.07);
    }

    pub fn death_juice(&mut self) {
        self.punch(2.4);
        self.glitch = 1.4;
        self.chroma = 3.0;
        self.flash = crate::palette::WHITE;
        self.flash_t = 0.18;
        self.hitstop = 0.12;
    }

    pub fn power_juice(&mut self, color: Rgb) {
        self.flash = color;
        self.flash_t = 0.12;
        self.glitch = self.glitch.max(0.4);
        self.punch(0.5);
    }

    pub fn update(&mut self, dt: f32, t: f32) {
        self.hitstop = (self.hitstop - dt).max(0.0);
        self.shake = (self.shake * (1.0 - 8.0 * dt)).max(0.0);
        self.glitch = (self.glitch * (1.0 - 3.5 * dt)).max(0.0);
        self.chroma = (self.chroma * (1.0 - 4.0 * dt)).max(0.0);
        self.flash_t = (self.flash_t - dt).max(0.0);
        self.pulse = 0.5 + 0.5 * (t * 2.2).sin();
        let ang = t * 37.0;
        self.shake_x = ang.sin() * self.shake * 2.2;
        self.shake_y = (ang * 1.7).cos() * self.shake * 1.4;
    }

    pub fn time_scale(&self) -> f32 {
        if self.hitstop > 0.0 {
            0.15
        } else {
            1.0
        }
    }

    pub fn apply_screen(&self, fb: &mut Framebuf, t: f32, crt: bool) {
        if crt {
            fb.apply_scanlines();
        }
        let area = fb.px_w().saturating_mul(fb.px_h());
        fb.vignette(if area > 80_000 { 0.48 } else { 0.56 });
        if self.flash_t > 0.0 {
            let a = (self.flash_t / 0.18).clamp(0.0, 1.0) * 0.35;
            fb.fill_rect_mix(0, 0, fb.px_w(), fb.px_h(), self.flash, a);
        }
        if self.glitch > 0.05 {
            fb.glitch_rows(t, self.glitch);
        }
        if self.chroma > 0.4 {
            fb.chroma_split(self.chroma.round() as i32);
        }
    }
}
