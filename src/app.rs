use std::io::{self, stdout, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::DisableMouseCapture,
    execute, queue,
    terminal::{
        disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen, SetTitle,
    },
};
use rand::Rng;

use crate::audio::{Audio, Bed};
use crate::config::Config;
use crate::game::World;
use crate::input::{self, Command};
use crate::palette::*;
use crate::persist::{self, ScoreEntry, Scoreboard};
use crate::render::{paint_world, Framebuf, ParticleSystem, PostFx, Presenter};
use crate::types::*;
use crate::ui;

const FRAME: Duration = Duration::from_micros(16_666);

/// CLI / launch overrides applied after `App::new`. Unset fields keep config.
#[derive(Clone, Debug, Default)]
pub struct LaunchOpts {
    pub skip_boot: bool,
    pub mode: Option<Mode>,
    pub skin: Option<Skin>,
    pub speed: Option<Speed>,
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut out = stdout();
    let _ = execute!(out, Show, LeaveAlternateScreen, DisableMouseCapture);
    let _ = out.flush();
}

fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // Release builds use panic=abort, so Drop may never run. Leave the
        // alt screen before the default hook prints, or the shell stays raw.
        restore_terminal();
        prev(info);
    }));
}

pub struct App {
    scene: Scene,
    mode: Mode,
    skin: Skin,
    speed: Speed,
    menu_idx: usize,
    settings_idx: usize,
    boot_t: f32,
    title_t: f32,
    overlay_t: f32,
    global_t: f32,
    world: Option<World>,
    demo: Option<World>,
    particles: ParticleSystem,
    fx: PostFx,
    scores: Scoreboard,
    cfg: Config,
    audio: Audio,
    initials: String,
    name_slot: usize,
    name_entering: bool,
    submitted: bool,
    placed: usize,
    term_w: u16,
    term_h: u16,
    running: bool,
    rng: rand::rngs::SmallRng,
    fb: Framebuf,
    presenter: Presenter,
    layout: Layout,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let (tw, th) = crossterm::terminal::size()?;
        let cfg = Config::load();
        let scores = Scoreboard::load();
        Ok(Self {
            scene: Scene::Boot,
            mode: cfg.mode,
            skin: cfg.skin,
            speed: cfg.speed,
            menu_idx: 0,
            settings_idx: 0,
            boot_t: 0.0,
            title_t: 0.0,
            overlay_t: 0.0,
            global_t: 0.0,
            world: None,
            demo: None,
            particles: ParticleSystem::new(),
            fx: PostFx {
                crt: cfg.crt,
                ..PostFx::default()
            },
            scores,
            audio: Audio::new(cfg.muted),
            cfg,
            initials: String::from("YOU"),
            name_slot: 0,
            name_entering: false,
            submitted: false,
            placed: 1,
            term_w: tw,
            term_h: th,
            running: true,
            rng: rand::SeedableRng::from_entropy(),
            fb: Framebuf::new(tw, th),
            presenter: Presenter::new(),
            layout: Layout::compute(tw, th),
        })
    }

    pub fn apply_launch(&mut self, opts: &LaunchOpts) {
        if let Some(m) = opts.mode {
            self.mode = m;
            self.cfg.mode = m;
        }
        if let Some(s) = opts.skin {
            self.skin = s;
            self.cfg.skin = s;
        }
        if let Some(sp) = opts.speed {
            self.speed = sp;
            self.cfg.speed = sp;
        }
        if opts.skip_boot {
            self.enter_title();
        }
    }

    pub fn run_loop(&mut self) -> io::Result<()> {
        install_panic_hook();
        enable_raw_mode()?;
        let _guard = TerminalGuard;
        let mut out = stdout();
        execute!(out, EnterAlternateScreen, Hide, SetTitle("CONSNAKE"))?;
        queue!(out, crossterm::cursor::MoveTo(0, 0))?;
        out.flush()?;

        let mut acc = Instant::now();
        while self.running {
            let frame_start = Instant::now();
            let raw_dt = acc.elapsed().as_secs_f32().min(0.08);
            acc = Instant::now();
            let dt = raw_dt * self.fx.time_scale();

            let cmds = input::poll(Duration::from_millis(0))?;
            for c in cmds {
                self.handle(c);
            }

            self.update(dt);
            self.paint()?;

            let spent = frame_start.elapsed();
            if spent < FRAME {
                std::thread::sleep(FRAME - spent);
            }
        }
        self.persist();
        Ok(())
    }

    fn persist(&mut self) {
        self.cfg.mode = self.mode;
        self.cfg.skin = self.skin;
        self.cfg.speed = self.speed;
        self.cfg.muted = self.audio.muted;
        self.cfg.crt = self.fx.crt;
        self.cfg.save();
        self.scores.save();
    }

    fn resize(&mut self, w: u16, h: u16) {
        self.term_w = w.max(1);
        self.term_h = h.max(1);
        self.fb.resize(self.term_w, self.term_h);
        self.layout = Layout::compute(self.term_w, self.term_h);
        self.presenter.force_full = true;
    }

    fn handle(&mut self, cmd: Command) {
        if let Command::Resize(w, h) = cmd {
            self.resize(w, h);
            return;
        }
        if matches!(cmd, Command::Mute) {
            self.audio.toggle_mute();
            return;
        }
        if matches!(cmd, Command::Quit) && self.scene != Scene::Playing {
            if self.scene == Scene::Title {
                self.running = false;
                return;
            }
        }

        match self.scene {
            Scene::Boot => {
                if !matches!(cmd, Command::Resize(_, _)) {
                    self.enter_title();
                }
            }
            Scene::Title => self.handle_title(cmd),
            Scene::Playing => self.handle_playing(cmd),
            Scene::Paused => self.handle_paused(cmd),
            Scene::GameOver => self.handle_gameover(cmd),
            Scene::HighScores | Scene::Help => {
                if matches!(cmd, Command::Back | Command::Confirm | Command::Quit) {
                    self.scene = Scene::Title;
                }
            }
            Scene::Settings => self.handle_settings(cmd),
        }
    }

    fn handle_title(&mut self, cmd: Command) {
        if matches!(cmd, Command::Quit | Command::Back) {
            self.running = false;
            return;
        }
        if let Some(d) = cmd.as_menu_delta() {
            let n = ui::TITLE_ITEMS.len() as i32;
            self.menu_idx = (self.menu_idx as i32 + d).rem_euclid(n) as usize;
            self.audio.ui();
            return;
        }
        if let Some(d) = cmd.as_cycle() {
            match ui::TITLE_ITEMS[self.menu_idx] {
                "MODE" => {
                    self.mode = if d > 0 {
                        self.mode.next()
                    } else {
                        self.mode.prev()
                    };
                    self.reset_demo();
                }
                "SKIN" => {
                    self.skin = if d > 0 {
                        self.skin.next()
                    } else {
                        self.skin.prev()
                    };
                }
                _ => {}
            }
            return;
        }
        if matches!(cmd, Command::Confirm) {
            self.audio.confirm();
            match ui::TITLE_ITEMS[self.menu_idx] {
                "BREACH" => self.start_game(),
                "MODE" => self.mode = self.mode.next(),
                "SKIN" => self.skin = self.skin.next(),
                "CONFIG" => self.scene = Scene::Settings,
                "SCORES" => self.scene = Scene::HighScores,
                "HELP" => self.scene = Scene::Help,
                "DISCONNECT" => self.running = false,
                _ => {}
            }
        }
    }

    fn handle_playing(&mut self, cmd: Command) {
        match cmd {
            Command::Dir(d) => {
                if let Some(w) = self.world.as_mut() {
                    w.enqueue_dir(d);
                }
            }
            Command::Pause | Command::Back => {
                self.scene = Scene::Paused;
                self.overlay_t = 0.0;
            }
            Command::Restart => self.start_game(),
            Command::Quit => {
                self.scene = Scene::Title;
                self.world = None;
            }
            _ => {}
        }
    }

    fn handle_paused(&mut self, cmd: Command) {
        match cmd {
            Command::Pause | Command::Back | Command::Confirm => {
                self.scene = Scene::Playing;
            }
            Command::Restart => self.start_game(),
            Command::Quit => {
                self.scene = Scene::Title;
                self.world = None;
            }
            _ => {}
        }
    }

    fn handle_gameover(&mut self, cmd: Command) {
        if self.name_entering {
            match cmd {
                Command::Dir(Dir::Left) => {
                    self.name_slot = self.name_slot.saturating_sub(1);
                }
                Command::Dir(Dir::Right) => {
                    self.name_slot = (self.name_slot + 1).min(2);
                }
                Command::Dir(Dir::Up) | Command::Dir(Dir::Down) => {
                    let mut chars: Vec<char> = self.initials.chars().collect();
                    while chars.len() < 3 {
                        chars.push('A');
                    }
                    chars.truncate(3);
                    let i = self.name_slot.min(2);
                    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
                    let cur = chars[i].to_ascii_uppercase() as u8;
                    let pos = alphabet.iter().position(|c| *c == cur).unwrap_or(0);
                    let next = if matches!(cmd, Command::Dir(Dir::Up)) {
                        (pos + 1) % alphabet.len()
                    } else {
                        (pos + alphabet.len() - 1) % alphabet.len()
                    };
                    chars[i] = alphabet[next] as char;
                    self.initials = chars.into_iter().collect();
                }
                Command::Confirm => {
                    self.commit_score();
                    self.name_entering = false;
                }
                Command::Back => self.name_entering = false,
                _ => {}
            }
            return;
        }
        match cmd {
            Command::Restart | Command::Char('r') | Command::Char('R') => self.start_game(),
            Command::Confirm | Command::Back => self.scene = Scene::Title,
            Command::Quit => {
                self.scene = Scene::Title;
            }
            _ => {}
        }
    }

    fn handle_settings(&mut self, cmd: Command) {
        if matches!(cmd, Command::Back | Command::Confirm | Command::Quit) {
            self.scene = Scene::Title;
            return;
        }
        if let Some(d) = cmd.as_menu_delta() {
            let n = ui::SETTINGS_ITEMS.len() as i32;
            self.settings_idx = (self.settings_idx as i32 + d).rem_euclid(n) as usize;
        }
        if let Some(d) = cmd.as_cycle() {
            match ui::SETTINGS_ITEMS[self.settings_idx] {
                "MODE" => {
                    self.mode = if d > 0 {
                        self.mode.next()
                    } else {
                        self.mode.prev()
                    }
                }
                "SKIN" => {
                    self.skin = if d > 0 {
                        self.skin.next()
                    } else {
                        self.skin.prev()
                    }
                }
                "SPEED" => {
                    self.speed = if d > 0 {
                        self.speed.next()
                    } else {
                        self.speed.prev()
                    }
                }
                "CRT" => self.fx.crt = !self.fx.crt,
                "PARTICLES" => self.cfg.particles = !self.cfg.particles,
                "SHAKE" => self.cfg.shake = !self.cfg.shake,
                _ => {}
            }
        }
    }

    fn enter_title(&mut self) {
        self.scene = Scene::Title;
        self.title_t = 0.0;
        self.world = None;
        self.audio.set_bed(Bed::Title);
        self.particles.clear();
        self.fx = PostFx {
            crt: self.cfg.crt,
            ..PostFx::default()
        };
        self.reset_demo();
    }

    fn reset_demo(&mut self) {
        self.layout = Layout::compute(self.term_w, self.term_h);
        let seed = self.rng.gen::<u64>();
        let mut demo = World::new(
            self.layout.grid_w,
            self.layout.grid_h,
            self.mode,
            Speed::Chill,
            seed,
        );
        demo.auto_steer();
        self.demo = Some(demo);
    }

    fn start_game(&mut self) {
        self.layout = Layout::compute(self.term_w, self.term_h);
        let seed = self.rng.gen::<u64>();
        self.world = Some(World::new(
            self.layout.grid_w,
            self.layout.grid_h,
            self.mode,
            self.speed,
            seed,
        ));
        self.particles.clear();
        self.fx = PostFx {
            crt: self.cfg.crt,
            ..PostFx::default()
        };
        self.scene = Scene::Playing;
        self.audio.set_bed(Bed::Play);
        self.submitted = false;
        self.name_entering = false;
        self.overlay_t = 0.0;
        if self.cfg.particles {
            if let Some(w) = &self.world {
                let (x, y) = self.layout.cell_to_px(*w.body.front().unwrap());
                self.particles.ring(x, y, self.skin.palette().head);
            }
        }
    }

    fn commit_score(&mut self) {
        if self.submitted {
            return;
        }
        let Some(w) = self.world.as_ref() else {
            return;
        };
        if w.score == 0 {
            self.submitted = true;
            return;
        }
        let name = if self.initials.trim().is_empty() {
            "YOU".into()
        } else {
            format!("{:3}", self.initials)
        };
        let entry = ScoreEntry {
            name,
            score: w.score,
            mode: w.mode,
            combo: w.combo_peak,
            length: w.body.len(),
            when: persist::stamp_now(),
        };
        self.placed = self.scores.rank_of(w.score);
        self.scores.submit(entry);
        self.submitted = true;
    }

    fn update(&mut self, dt: f32) {
        self.audio.set_bed(match self.scene {
            Scene::Boot => Bed::Boot,
            Scene::Title | Scene::HighScores | Scene::Help | Scene::Settings => Bed::Title,
            Scene::Playing => Bed::Play,
            Scene::Paused => Bed::Pause,
            Scene::GameOver => Bed::Over,
        });
        self.global_t += dt;
        self.fx.update(dt, self.global_t);
        self.particles.update(dt);

        match self.scene {
            Scene::Boot => {
                self.boot_t += dt;
                if self.boot_t > 3.4 {
                    self.enter_title();
                }
            }
            Scene::Title => {
                self.title_t += dt;
                if self.cfg.particles && self.rng.gen::<f32>() < dt * 18.0 {
                    let pal = self.skin.palette();
                    let c = pal.accent.lerp(MAGENTA, self.rng.gen());
                    self.particles
                        .rain_glyph(&mut self.rng, self.fb.px_w() as f32, c.scale(0.7));
                }
                let reset_demo = if let Some(demo) = self.demo.as_mut() {
                    demo.auto_steer();
                    demo.update(dt);
                    let _ = demo.drain_events();
                    !demo.alive || demo.elapsed > 40.0
                } else {
                    true
                };
                if reset_demo {
                    self.reset_demo();
                }
            }
            Scene::Playing => self.update_play(dt),
            Scene::Paused => self.overlay_t += dt,
            Scene::GameOver => {
                self.overlay_t += dt;
                if let Some(w) = self.world.as_mut() {
                    w.update(dt);
                }
                self.particles.update(0.0); // already updated
            }
            _ => {}
        }
    }

    fn update_play(&mut self, dt: f32) {
        let Some(world) = self.world.as_mut() else {
            return;
        };
        world.update(dt);
        let events = world.drain_events();
        let layout = self.layout.cell_px;
        for ev in events {
            match ev {
                GameEvent::Ate {
                    pos,
                    kind,
                    combo,
                    points,
                } => {
                    let (x, y) = self.layout.cell_to_px(pos);
                    let col = food_color(kind, 1.0);
                    if self.cfg.particles {
                        self.particles
                            .burst(&mut self.rng, x, y, col, 14 + combo as i32 * 2, 26.0);
                        self.particles.ring(x, y, col);
                        self.particles.floater(
                            x - 6.0,
                            y - layout as f32,
                            format!("+{points}"),
                            if combo >= 4 { GOLD } else { col },
                        );
                        if combo >= 3 {
                            self.particles.floater(
                                x - 8.0,
                                y - layout as f32 - 8.0,
                                format!("x{combo}"),
                                MAGENTA_HOT,
                            );
                        }
                    }
                    if self.cfg.shake {
                        self.fx.eat_juice(combo, col);
                    }
                    self.audio.eat(kind, combo);
                }
                GameEvent::PowerGrab { pos, kind } => {
                    let (x, y) = self.layout.cell_to_px(pos);
                    let col = power_color(kind);
                    if self.cfg.particles {
                        self.particles.explode(&mut self.rng, x, y, col);
                        self.particles
                            .floater(x - 10.0, y - 8.0, kind.name().to_string(), col);
                    }
                    self.fx.power_juice(col);
                    self.audio.power(kind);
                }
                GameEvent::Died { pos, .. } => {
                    let (x, y) = self.layout.cell_to_px(pos);
                    if self.cfg.particles {
                        self.particles
                            .explode(&mut self.rng, x, y, self.skin.palette().head);
                    }
                    self.fx.death_juice();
                    self.audio.die();
                    self.scene = Scene::GameOver;
                    self.overlay_t = 0.0;
                    self.name_entering = true;
                    self.name_slot = 0;
                    self.submitted = false;
                    if self.initials.is_empty() {
                        self.initials = "YOU".into();
                    }
                    self.placed = self
                        .scores
                        .rank_of(self.world.as_ref().map(|w| w.score).unwrap_or(0));
                }
                GameEvent::Shrink { .. } => {
                    self.fx.punch(0.8);
                    self.fx.glitch = self.fx.glitch.max(0.5);
                }
                GameEvent::Portal { from, to } => {
                    let (x, y) = self.layout.cell_to_px(from);
                    let (x2, y2) = self.layout.cell_to_px(to);
                    if self.cfg.particles {
                        self.particles.ring(x, y, MAGENTA);
                        self.particles.ring(x2, y2, CYAN);
                    }
                    self.fx.chroma = self.fx.chroma.max(1.5);
                }
                GameEvent::ComboBreak { peak } if peak >= 5 => {
                    self.fx.glitch = self.fx.glitch.max(0.2);
                }
                _ => {}
            }
        }
    }

    fn paint(&mut self) -> io::Result<()> {
        self.fb.clear_overlay();
        if self.layout.too_small {
            self.fb.clear(VOID);
            ui::paint_too_small(&mut self.fb);
            let mut out = stdout();
            return self.presenter.present(&mut out, &self.fb);
        }

        match self.scene {
            Scene::Boot => ui::paint_boot(&mut self.fb, self.boot_t),
            Scene::Title => {
                if let Some(demo) = self.demo.as_ref() {
                    paint_world(
                        &mut self.fb,
                        demo,
                        &self.layout,
                        self.skin,
                        &self.fx,
                        &self.particles,
                        self.global_t,
                        false,
                    );
                } else {
                    self.fb.clear(VOID);
                }
                ui::paint_title(
                    &mut self.fb,
                    self.title_t,
                    self.menu_idx,
                    self.mode,
                    self.skin,
                    self.scores.best(None),
                );
                self.particles.draw(&mut self.fb);
                if self.fx.crt {
                    self.fb.apply_scanlines();
                }
            }
            Scene::HighScores => ui::paint_scores(&mut self.fb, &self.scores, self.global_t),
            Scene::Help => ui::paint_help(&mut self.fb),
            Scene::Settings => ui::paint_settings(
                &mut self.fb,
                self.settings_idx,
                self.mode,
                self.skin,
                self.speed,
                self.fx.crt,
                self.cfg.particles,
                self.cfg.shake,
                self.global_t,
            ),
            Scene::Playing | Scene::Paused | Scene::GameOver => {
                if let Some(w) = self.world.as_ref() {
                    paint_world(
                        &mut self.fb,
                        w,
                        &self.layout,
                        self.skin,
                        &self.fx,
                        &self.particles,
                        self.global_t,
                        self.fx.crt,
                    );
                    ui::paint_hud(
                        &mut self.fb,
                        w,
                        &self.layout,
                        self.skin,
                        self.scores.best(Some(w.mode)),
                        self.audio.muted,
                    );
                } else {
                    self.fb.clear(VOID);
                }
                if self.scene == Scene::Paused {
                    ui::paint_pause(&mut self.fb, self.overlay_t);
                }
                if self.scene == Scene::GameOver {
                    if let Some(w) = self.world.as_ref() {
                        ui::paint_gameover(
                            &mut self.fb,
                            w,
                            &self.initials,
                            self.name_entering,
                            self.overlay_t,
                            self.placed,
                            self.name_slot,
                        );
                    }
                }
            }
        }

        let mut out = stdout();
        self.presenter.present(&mut out, &self.fb)
    }
}

pub fn run() -> io::Result<()> {
    run_with(LaunchOpts::default())
}

pub fn run_with(opts: LaunchOpts) -> io::Result<()> {
    let mut app = App::new()?;
    app.apply_launch(&opts);
    app.run_loop()
}
