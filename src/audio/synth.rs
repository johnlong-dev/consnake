use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::parse::{Ev, Kind, Song};

pub const SR: u32 = 44100;

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Eat { combo: u32 },
    Power,
    Die,
    Confirm,
    Ui,
}

#[derive(Clone, Copy, Debug)]
pub enum Bed {
    Boot,
    Title,
    Play,
    Pause,
    Over,
}

pub struct Control {
    pub muted: AtomicBool,
    pub bed: AtomicU32,
    pub sfx: Mutex<Vec<Sfx>>,
}

impl Control {
    pub fn new(muted: bool) -> Arc<Self> {
        Arc::new(Self {
            muted: AtomicBool::new(muted),
            bed: AtomicU32::new(Bed::Boot as u32),
            sfx: Mutex::new(Vec::new()),
        })
    }

    pub fn set_bed(&self, bed: Bed) {
        self.bed.store(bed as u32, Ordering::Relaxed);
    }

    pub fn push_sfx(&self, s: Sfx) {
        if let Ok(mut q) = self.sfx.lock() {
            if q.len() < 16 {
                q.push(s);
            }
        }
    }
}

struct Voice {
    kind: Kind,
    midi: u8,
    vel: f32,
    age: u32,
    dur: u32,
    phase: f32,
    phase2: f32,
    alive: bool,
    sfx: bool,
}

pub struct Engine {
    song: Song,
    ctrl: Arc<Control>,
    voices: Vec<Voice>,
    step: u32,
    samples_in_step: u32,
    step_len: u32,
    ev_i: usize,
    delay: Vec<f32>,
    delay_i: usize,
    lcg: u32,
    hat_hp: f32,
    frame: u8,
    last_l: f32,
    last_r: f32,
    pump: f32,
}

impl Engine {
    pub fn new(song: Song, ctrl: Arc<Control>) -> Self {
        let step_len = ((SR as f32) * 60.0 / (song.bpm * score_steps_per_beat())).max(1.0) as u32;
        Self {
            song,
            ctrl,
            voices: Vec::with_capacity(24),
            step: 0,
            samples_in_step: 0,
            step_len,
            ev_i: 0,
            delay: vec![0.0; (SR as usize) * 18 / 100], // ~180ms
            delay_i: 0,
            lcg: 0xC0FFEE,
            hat_hp: 0.0,
            frame: 0,
            last_l: 0.0,
            last_r: 0.0,
            pump: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.lcg = self.lcg.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.lcg as i32 as f32) / (i32::MAX as f32)
    }

    fn trigger(&mut self, e: Ev, sfx: bool) {
        let dur_samp = e.len.saturating_mul(self.step_len).max(self.step_len / 4);
        let steal = match e.kind {
            Kind::Kick | Kind::Snare | Kind::Hat | Kind::OpenHat | Kind::Crash | Kind::Tom => 8,
            Kind::Bass => 2,
            Kind::Lead => 3,
            Kind::Arp => 5,
            Kind::Pad => 4,
        };
        let same = self
            .voices
            .iter()
            .filter(|v| v.alive && v.kind == e.kind && !v.sfx)
            .count();
        if same >= steal {
            if let Some(v) = self
                .voices
                .iter_mut()
                .filter(|v| v.kind == e.kind && v.alive)
                .min_by_key(|v| v.dur.saturating_sub(v.age))
            {
                *v = Voice {
                    kind: e.kind,
                    midi: e.midi,
                    vel: e.vel as f32 / 127.0,
                    age: 0,
                    dur: dur_samp,
                    phase: 0.0,
                    phase2: 0.0,
                    alive: true,
                    sfx,
                };
                return;
            }
        }
        self.voices.push(Voice {
            kind: e.kind,
            midi: e.midi,
            vel: e.vel as f32 / 127.0,
            age: 0,
            dur: dur_samp,
            phase: 0.0,
            phase2: 0.0,
            alive: true,
            sfx,
        });
        if self.voices.len() > 40 {
            self.voices.retain(|v| v.alive);
        }
    }

    fn drain_sfx(&mut self) {
        let batch = if let Ok(mut q) = self.ctrl.sfx.lock() {
            std::mem::take(&mut *q)
        } else {
            Vec::new()
        };
        for s in batch {
            match s {
                Sfx::Eat { combo } => {
                    let n = 73 + (combo.min(8) as u8); // C#5 up
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 2,
                            midi: n,
                            vel: 90,
                            kind: Kind::Arp,
                        },
                        true,
                    );
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 2,
                            midi: n + 4,
                            vel: 80,
                            kind: Kind::Lead,
                        },
                        true,
                    );
                }
                Sfx::Power => {
                    for (i, m) in [60u8, 64, 67, 73].iter().enumerate() {
                        let mut e = Ev {
                            start: 0,
                            len: 3,
                            midi: *m,
                            vel: 100,
                            kind: Kind::Lead,
                        };
                        e.len = 2 + i as u32;
                        self.trigger(e, true);
                    }
                }
                Sfx::Die => {
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 12,
                            midi: 40,
                            vel: 120,
                            kind: Kind::Crash,
                        },
                        true,
                    );
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 8,
                            midi: 48,
                            vel: 110,
                            kind: Kind::Lead,
                        },
                        true,
                    );
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 8,
                            midi: 36,
                            vel: 110,
                            kind: Kind::Bass,
                        },
                        true,
                    );
                }
                Sfx::Confirm => {
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 3,
                            midi: 73,
                            vel: 85,
                            kind: Kind::Arp,
                        },
                        true,
                    );
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 3,
                            midi: 80,
                            vel: 85,
                            kind: Kind::Lead,
                        },
                        true,
                    );
                }
                Sfx::Ui => {
                    self.trigger(
                        Ev {
                            start: 0,
                            len: 1,
                            midi: 80,
                            vel: 40,
                            kind: Kind::Hat,
                        },
                        true,
                    );
                }
            }
        }
    }

    fn advance_step(&mut self) {
        if self.samples_in_step == 0 {
            if self.step == 0 {
                self.ev_i = 0;
            }
            while self.ev_i < self.song.events.len() {
                let e = self.song.events[self.ev_i];
                if e.start > self.step {
                    break;
                }
                if e.start == self.step {
                    if e.kind == Kind::Kick {
                        self.pump = 1.0;
                    }
                    self.trigger(e, false);
                }
                self.ev_i += 1;
            }
        }
        self.samples_in_step += 1;
        if self.samples_in_step >= self.step_len {
            self.samples_in_step = 0;
            self.step += 1;
            if self.step >= self.song.loop_steps {
                self.step = 0;
                self.ev_i = 0;
            }
        }
    }

    fn render_voice(&mut self, i: usize) -> (f32, f32) {
        let v = &mut self.voices[i];
        if !v.alive {
            return (0.0, 0.0);
        }
        let sr = SR as f32;
        let t = v.age as f32 / sr;
        let hz = midi_hz(v.midi);
        let dt = hz / sr;
        let env = envelope(v.kind, t, v.dur as f32 / sr);
        if env < 0.0008 && v.age > 64 {
            v.alive = false;
            return (0.0, 0.0);
        }
        let vel = v.vel;
        let (mono, pan): (f32, f32) = match v.kind {
            Kind::Bass => {
                v.phase = (v.phase + dt) % 1.0;
                v.phase2 = (v.phase2 + dt * 0.5) % 1.0;
                let pwm = 0.12 + 0.04 * (t * 0.7).sin();
                let pulse = if v.phase < pwm { 1.0 } else { -1.0 };
                let sub = (v.phase2 * std::f32::consts::TAU).sin();
                ((pulse * 0.7 + sub * 0.45) * env * vel * 0.55, 0.0)
            }
            Kind::Arp => {
                v.phase = (v.phase + dt) % 1.0;
                let tri = 4.0 * (v.phase - 0.5).abs() - 1.0;
                (tri * env * vel * 0.28, -0.35)
            }
            Kind::Lead => {
                let vib = 1.0 + 0.012 * (t * 5.4 * std::f32::consts::TAU).sin();
                v.phase = (v.phase + dt * vib) % 1.0;
                v.phase2 = (v.phase2 + dt * vib * 1.004) % 1.0;
                let saw = 2.0 * v.phase - 1.0;
                let saw2 = 2.0 * v.phase2 - 1.0;
                ((saw * 0.62 + saw2 * 0.38) * env * vel * 0.32, 0.28)
            }
            Kind::Pad => {
                v.phase = (v.phase + dt) % 1.0;
                v.phase2 = (v.phase2 + dt * 0.5) % 1.0;
                let tri = 4.0 * (v.phase - 0.5).abs() - 1.0;
                let sine = (v.phase2 * std::f32::consts::TAU).sin();
                let trem = 0.75 + 0.25 * (t * 2.1).sin();
                ((tri * 0.5 + sine * 0.5) * env * vel * 0.22 * trem, 0.0)
            }
            Kind::Kick => {
                let f = 150.0 * (0.08_f32).powf((t / 0.11).min(1.0));
                v.phase += f / sr;
                let click = if t < 0.004 { 0.6 } else { 0.0 };
                let body = (v.phase * std::f32::consts::TAU).sin();
                ((body * env + click) * vel * 0.9, 0.0)
            }
            Kind::Snare => {
                let n = {
                    // noise via lcg on engine — handled outside; placeholder
                    0.0
                };
                let _ = n;
                v.phase += 190.0 / sr;
                let body = (v.phase * std::f32::consts::TAU).sin() * (-t * 28.0).exp();
                (body * vel * 0.35, 0.05)
            }
            Kind::Hat | Kind::OpenHat => (0.0, 0.2),
            Kind::Crash => (0.0, 0.0),
            Kind::Tom => {
                let f = 220.0 * (0.4_f32).powf((t / 0.18).min(1.0));
                v.phase += f / sr;
                let body = (v.phase * std::f32::consts::TAU).sin();
                (body * env * vel * 0.45, -0.15)
            }
        };
        v.age += 1;
        if v.age > v.dur + SR / 4 {
            v.alive = false;
        }
        (mono, pan)
    }
}

fn score_steps_per_beat() -> f32 {
    super::score::STEPS_PER_BEAT as f32
}

fn midi_hz(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

fn envelope(kind: Kind, t: f32, dur: f32) -> f32 {
    match kind {
        Kind::Kick => (-t * 16.0).exp(),
        Kind::Snare => (-t * 20.0).exp(),
        Kind::Hat => (-t * 55.0).exp(),
        Kind::OpenHat => (-t * 12.0).exp(),
        Kind::Crash => (-t * 3.2).exp(),
        Kind::Tom => (-t * 10.0).exp(),
        Kind::Arp => {
            let a = (t / 0.004).min(1.0);
            a * (-t * 9.0).exp()
        }
        Kind::Bass => {
            let a = (t / 0.006).min(1.0);
            let rel = if t > dur {
                (1.0 - (t - dur) / 0.04).clamp(0.0, 1.0)
            } else {
                1.0
            };
            a * (0.75 + 0.25 * (-t * 6.0).exp()) * rel
        }
        Kind::Lead => {
            let a = (t / 0.01).min(1.0);
            let rel = if t > dur * 0.85 {
                (1.0 - (t - dur * 0.85) / 0.09).clamp(0.0, 1.0)
            } else {
                1.0
            };
            a * rel
        }
        Kind::Pad => {
            let a = (t / 0.09).min(1.0);
            let rel = if t > dur * 0.8 {
                (1.0 - (t - dur * 0.8) / 0.25).clamp(0.0, 1.0)
            } else {
                1.0
            };
            a * rel
        }
    }
}

impl Engine {
    pub fn sample_stereo(&mut self) -> (f32, f32) {
        if self.frame == 0 {
            self.drain_sfx();
            self.advance_step();
        }
        let bed = self.ctrl.bed.load(Ordering::Relaxed);
        let drums_g = match bed {
            x if x == Bed::Boot as u32 => 0.15,
            x if x == Bed::Title as u32 => 0.75,
            x if x == Bed::Play as u32 => 1.0,
            x if x == Bed::Pause as u32 => 0.35,
            x if x == Bed::Over as u32 => 0.12,
            _ => 1.0,
        };
        let music_g = match bed {
            x if x == Bed::Boot as u32 => 0.45,
            x if x == Bed::Over as u32 => 0.4,
            x if x == Bed::Pause as u32 => 0.55,
            _ => 1.0,
        };

        let mut l = 0.0f32;
        let mut r = 0.0f32;
        let n = self.voices.len();
        for i in 0..n {
            if !self.voices[i].alive {
                continue;
            }
            let kind = self.voices[i].kind;
            let sfx = self.voices[i].sfx;
            let t = self.voices[i].age as f32 / SR as f32;
            let vel = self.voices[i].vel;
            let (mut mono, pan) = self.render_voice(i);

            // noise layers that need engine LCG
            match kind {
                Kind::Snare => {
                    let nse = self.noise();
                    mono += nse * (-t * 18.0).exp() * vel * 0.55;
                }
                Kind::Hat | Kind::OpenHat => {
                    let nse = self.noise();
                    let hp = nse - self.hat_hp;
                    self.hat_hp = nse;
                    let decay = if kind == Kind::OpenHat { 11.0 } else { 55.0 };
                    mono += hp * (-t * decay).exp() * vel * 0.28;
                }
                Kind::Crash => {
                    let nse = self.noise();
                    mono += nse * (-t * 3.0).exp() * vel * 0.4;
                }
                _ => {}
            }

            let is_drum = matches!(
                kind,
                Kind::Kick | Kind::Snare | Kind::Hat | Kind::OpenHat | Kind::Crash | Kind::Tom
            );
            let duck = if is_drum || sfx {
                1.0
            } else {
                1.0 - 0.38 * self.pump
            };
            let g = if sfx {
                1.15
            } else if is_drum {
                drums_g * music_g
            } else {
                music_g * duck
            };
            let m = mono * g;
            l += m * (0.5 - pan * 0.5);
            r += m * (0.5 + pan * 0.5);
        }
        self.voices.retain(|v| v.alive);
        self.pump *= 0.99915;

        // echo on the right-ish bus
        let dlen = self.delay.len();
        if dlen > 0 {
            let wet = self.delay[self.delay_i];
            l += wet * 0.18;
            r += wet * 0.28;
            self.delay[self.delay_i] = r * 0.35 + wet * 0.35;
            self.delay_i = (self.delay_i + 1) % dlen;
        }

        l = (l * 1.35).tanh() * 0.62;
        r = (r * 1.35).tanh() * 0.62;
        (l, r)
    }
}

impl Iterator for Engine {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.ctrl.muted.load(Ordering::Relaxed) {
            self.frame = 1 - self.frame;
            // still advance so mute doesn't desync badly? skip advance for CPU
            return Some(0.0);
        }
        if self.frame == 0 {
            let (l, r) = self.sample_stereo();
            self.last_l = l;
            self.last_r = r;
            self.frame = 1;
            Some(l)
        } else {
            self.frame = 0;
            Some(self.last_r)
        }
    }
}

impl rodio::Source for Engine {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        SR
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
