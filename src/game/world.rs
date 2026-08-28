use std::collections::{HashSet, VecDeque};

use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use crate::types::*;

const COMBO_WINDOW: f32 = 2.55;
const COMBO_CLUSTER_BONUS: f32 = 0.18;
const COMBO_CORE_BONUS: f32 = 0.32;
const SHRINK_INTERVAL: f32 = 14.0;
const SHRINK_HEAD_GRACE: f32 = 0.85;
const SHRINK_TAIL_GRACE: f32 = 1.60;
const SHRINK_DRAPE_GRACE: f32 = 2.40;
const MAGNET_RANGE: i32 = 8;
const CORE_FLEE_RANGE: i32 = 5;
const CORE_FLEE_COOLDOWN: f32 = 0.28;
const DIR_QUEUE_CAP: usize = 3;
const SPEEDUP_MIN_DROP: f32 = 0.0075;
const HUNTER_START_LAG: f32 = 1.26;
const HUNTER_MIN_LAG: f32 = 1.08;
const HUNTER_LAG_PER_EAT: f32 = 0.008;
const HUNTER_LUNGE_SCALE: f32 = 0.56;
const AUTO_SPACE_LIMIT: i32 = 64;
const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
const DEATH_SCORE: i32 = -1_000_000;

fn cell_dist(wrap: bool, cols: i32, rows: i32, a: Cell, b: Cell) -> i32 {
    let dx = (a.x - b.x).abs();
    let dy = (a.y - b.y).abs();
    if wrap {
        dx.min(cols - dx) + dy.min(rows - dy)
    } else {
        dx + dy
    }
}

#[derive(Clone, Debug)]
pub struct Food {
    pub pos: Cell,
    pub kind: FoodKind,
    pub age: f32,
    pub pulse: f32,
}

#[derive(Clone, Debug)]
pub struct PowerSpawn {
    pub pos: Cell,
    pub kind: PowerKind,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct Portal {
    pub a: Cell,
    pub b: Cell,
    pub hue: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HunterMood {
    Stalk,
    Pause,
    Lunge,
}

#[derive(Clone, Debug)]
pub struct Hunter {
    pub pos: Cell,
    pub prev: Cell,
    pub dir: Dir,
    pub step_accum: f32,
    pub period: f32,
    mood: HunterMood,
    mood_t: f32,
    lunge_steps: u8,
}

#[derive(Clone, Debug)]
pub struct ActivePower {
    pub kind: PowerKind,
    pub t: f32,
}

#[derive(Clone, Debug)]
pub struct World {
    pub cols: i32,
    pub rows: i32,
    pub mode: Mode,
    pub speed: Speed,
    pub body: VecDeque<Cell>,
    pub prev_body: VecDeque<Cell>,
    pub dir: Dir,
    pub dir_queue: VecDeque<Dir>,
    pub grow: u32,
    pub foods: Vec<Food>,
    pub powers: Vec<PowerSpawn>,
    pub active: Vec<ActivePower>,
    pub portals: Vec<Portal>,
    pub hunters: Vec<Hunter>,
    pub score: u64,
    pub combo: u32,
    pub combo_peak: u32,
    pub combo_t: f32,
    pub eaten: u32,
    pub alive: bool,
    pub death: Option<Death>,
    pub death_t: f32,
    pub elapsed: f32,
    pub step_accum: f32,
    pub step_period: f32,
    pub step_alpha: f32,
    pub inset: i32,
    pub shrink_t: f32,
    pub rng: SmallRng,
    pub events: Vec<GameEvent>,
    pub ticks: u64,
    magnet_t: f32,
    speed_note: f32,
}

impl World {
    pub fn new(cols: i32, rows: i32, mode: Mode, speed: Speed, seed: u64) -> Self {
        let cols = cols.max(12);
        let rows = rows.max(8);
        let rng = SmallRng::seed_from_u64(seed);
        let cx = cols / 2;
        let cy = rows / 2;
        let mut body = VecDeque::new();
        body.push_back(Cell::new(cx, cy));
        body.push_back(Cell::new(cx - 1, cy));
        body.push_back(Cell::new(cx - 2, cy));
        let prev_body = body.clone();
        let period = speed.base_period();
        let mut w = Self {
            cols,
            rows,
            mode,
            speed,
            body,
            prev_body,
            dir: Dir::Right,
            dir_queue: VecDeque::new(),
            grow: 0,
            foods: Vec::new(),
            powers: Vec::new(),
            active: Vec::new(),
            portals: Vec::new(),
            hunters: Vec::new(),
            score: 0,
            combo: 0,
            combo_peak: 0,
            combo_t: 0.0,
            eaten: 0,
            alive: true,
            death: None,
            death_t: 0.0,
            elapsed: 0.0,
            step_accum: 0.0,
            step_period: period,
            step_alpha: 0.0,
            inset: 0,
            shrink_t: 0.0,
            rng,
            events: Vec::new(),
            ticks: 0,
            magnet_t: 0.0,
            speed_note: period,
        };
        w.refill_food();
        if mode == Mode::Overload {
            w.rebuild_portals();
            w.spawn_hunter();
        }
        w
    }

    pub fn enqueue_dir(&mut self, d: Dir) {
        if !self.alive {
            return;
        }
        let last = self.dir_queue.back().copied().unwrap_or(self.dir);
        if d == last {
            return;
        }
        if d == last.opposite() {
            // Correction: drop a buffered turn instead of a 180.
            if self.dir_queue.pop_back().is_some() {
                let last2 = self.dir_queue.back().copied().unwrap_or(self.dir);
                if d != last2 && d != last2.opposite() && self.dir_queue.len() < DIR_QUEUE_CAP {
                    self.dir_queue.push_back(d);
                }
            }
            return;
        }
        if self.dir_queue.len() < DIR_QUEUE_CAP {
            self.dir_queue.push_back(d);
        }
    }

    pub fn has_power(&self, k: PowerKind) -> bool {
        self.active.iter().any(|p| p.kind == k && p.t > 0.0)
    }

    pub fn power_left(&self, k: PowerKind) -> f32 {
        self.active
            .iter()
            .filter(|p| p.kind == k)
            .map(|p| p.t)
            .fold(0.0, f32::max)
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn occupied(&self) -> HashSet<Cell> {
        let mut s: HashSet<Cell> = self.body.iter().copied().collect();
        for f in &self.foods {
            s.insert(f.pos);
        }
        for p in &self.powers {
            s.insert(p.pos);
        }
        for p in &self.portals {
            s.insert(p.a);
            s.insert(p.b);
        }
        for h in &self.hunters {
            s.insert(h.pos);
        }
        s
    }

    fn in_arena(&self, c: Cell) -> bool {
        self.in_arena_inset(c, self.inset)
    }

    fn in_arena_inset(&self, c: Cell, inset: i32) -> bool {
        c.x >= inset && c.y >= inset && c.x < self.cols - inset && c.y < self.rows - inset
    }

    fn food_want(&self) -> usize {
        match self.mode {
            Mode::Overload => 4,
            Mode::Heist => 2,
            _ => 1,
        }
    }

    fn wrap_dist(&self, a: Cell, b: Cell) -> i32 {
        cell_dist(self.mode.wrap_walls(), self.cols, self.rows, a, b)
    }

    fn advance_raw(&self, c: Cell, d: Dir) -> Option<Cell> {
        let n = if self.mode.wrap_walls() {
            c.wrapping_add(d, self.cols, self.rows)
        } else {
            c.checked_add(d, self.cols, self.rows)?
        };
        if self.in_arena(n) {
            Some(n)
        } else {
            None
        }
    }

    fn portal_partner(&self, c: Cell) -> Option<Cell> {
        for p in &self.portals {
            if p.a == c {
                return Some(p.b);
            }
            if p.b == c {
                return Some(p.a);
            }
        }
        None
    }

    fn portal_hop(&self, entry: Cell, dir: Dir, blocked: &HashSet<Cell>) -> Cell {
        let Some(exit) = self.portal_partner(entry) else {
            return entry;
        };
        let mut cands: Vec<Cell> = Vec::with_capacity(8);
        if let Some(fwd) = self.advance_raw(exit, dir) {
            cands.push(fwd);
            if let Some(fwd2) = self.advance_raw(fwd, dir) {
                cands.push(fwd2);
            }
        }
        cands.push(exit);
        for d in [dir.turn_left(), dir.turn_right(), dir.opposite()] {
            if let Some(n) = self.advance_raw(exit, d) {
                if !cands.contains(&n) {
                    cands.push(n);
                }
            }
        }
        for n in cands {
            if n == entry {
                continue;
            }
            if !self.in_arena(n) {
                continue;
            }
            if blocked.contains(&n) {
                continue;
            }
            if self.portal_partner(n).is_some() && n != exit {
                continue;
            }
            return n;
        }
        exit
    }

    fn through_portal(&self, c: Cell, dir: Dir, blocked: &HashSet<Cell>) -> Cell {
        if self.portal_partner(c).is_some() {
            self.portal_hop(c, dir, blocked)
        } else {
            c
        }
    }

    fn peek(&self, from: Cell, dir: Dir, blocked: &HashSet<Cell>) -> Option<Cell> {
        let n = self.advance_raw(from, dir)?;
        Some(self.through_portal(n, dir, blocked))
    }

    fn random_empty_where(&mut self, mut ok: impl FnMut(Cell) -> bool) -> Option<Cell> {
        let occ = self.occupied();
        let i = self.inset;
        let mut candidates = Vec::new();
        for y in i..self.rows - i {
            for x in i..self.cols - i {
                let c = Cell::new(x, y);
                if !occ.contains(&c) && ok(c) {
                    candidates.push(c);
                }
            }
        }
        if candidates.is_empty() {
            None
        } else {
            let idx = self.rng.gen_range(0..candidates.len());
            Some(candidates[idx])
        }
    }

    fn random_empty(&mut self) -> Option<Cell> {
        self.random_empty_where(|_| true)
    }

    fn roll_food_kind(&mut self) -> FoodKind {
        let r: f32 = self.rng.gen();
        match self.mode {
            Mode::Heist => {
                if r < 0.18 {
                    FoodKind::Core
                } else if r < 0.34 {
                    FoodKind::Cluster
                } else if r < 0.39 {
                    FoodKind::Volt
                } else {
                    FoodKind::Byte
                }
            }
            Mode::Overload => {
                if r < 0.08 {
                    FoodKind::Core
                } else if r < 0.24 {
                    FoodKind::Cluster
                } else if r < 0.29 {
                    FoodKind::Volt
                } else {
                    FoodKind::Byte
                }
            }
            _ => {
                if r < 0.06 {
                    FoodKind::Core
                } else if r < 0.20 {
                    FoodKind::Cluster
                } else if r < 0.25 {
                    FoodKind::Volt
                } else {
                    FoodKind::Byte
                }
            }
        }
    }

    fn spawn_food(&mut self, force: Option<FoodKind>) {
        let Some(pos) = self.random_empty() else {
            return;
        };
        let kind = force.unwrap_or_else(|| self.roll_food_kind());
        self.events.push(GameEvent::SpawnFood { pos, kind });
        self.foods.push(Food {
            pos,
            kind,
            age: 0.0,
            pulse: 0.0,
        });
    }

    fn refill_food(&mut self) {
        let want = self.food_want();
        while self.foods.len() < want {
            let before = self.foods.len();
            self.spawn_food(None);
            if self.foods.len() == before {
                break;
            }
        }
    }

    fn spawn_power(&mut self) {
        if self.powers.len() >= 2 {
            return;
        }
        let Some(pos) = self.random_empty() else {
            return;
        };
        let kind = match self.rng.gen_range(0..4) {
            0 => PowerKind::Ghost,
            1 => PowerKind::Magnet,
            2 => PowerKind::Overclock,
            _ => PowerKind::Fork,
        };
        self.powers.push(PowerSpawn {
            pos,
            kind,
            age: 0.0,
            life: 12.0,
        });
    }

    fn spawn_hunter(&mut self) {
        let head = self.body.front().copied();
        let wrap = self.mode.wrap_walls();
        let cols = self.cols;
        let rows = self.rows;
        let far = self.random_empty_where(|c| {
            head.map(|h| cell_dist(wrap, cols, rows, c, h) >= 4)
                .unwrap_or(true)
        });
        let pos = far
            .or_else(|| {
                self.random_empty_where(|c| {
                    head.map(|h| cell_dist(wrap, cols, rows, c, h) >= 2)
                        .unwrap_or(true)
                })
            })
            .or_else(|| self.random_empty());
        let Some(pos) = pos else {
            return;
        };
        if self.body.contains(&pos) {
            return;
        }
        let dir = if let Some(h) = head {
            DIRS.into_iter()
                .min_by_key(|d| {
                    self.advance_raw(pos, *d)
                        .map(|n| self.wrap_dist(n, h))
                        .unwrap_or(i32::MAX)
                })
                .unwrap_or(Dir::Left)
        } else {
            Dir::Left
        };
        let period = self.hunter_period();
        let mood_t = self.rng.gen_range(0.45..1.55);
        self.hunters.push(Hunter {
            pos,
            prev: pos,
            dir,
            step_accum: 0.0,
            period,
            mood: HunterMood::Stalk,
            mood_t,
            lunge_steps: 0,
        });
    }

    fn rebuild_portals(&mut self) {
        self.portals.clear();
        for k in 0..2 {
            if let (Some(a), Some(b)) = (self.random_empty(), self.random_empty()) {
                if a != b {
                    self.portals.push(Portal {
                        a,
                        b,
                        hue: 0.12 + k as f32 * 0.45,
                    });
                }
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.alive {
            self.death_t += dt;
            self.step_alpha = 1.0;
            return;
        }

        let mut world_dt = dt;
        if self.has_power(PowerKind::Overclock) {
            world_dt *= 0.42;
        }

        self.elapsed += dt;
        self.combo_t -= dt;
        if self.combo > 0 && self.combo_t <= 0.0 {
            let peak = self.combo;
            self.combo = 0;
            self.events.push(GameEvent::ComboBreak { peak });
        }

        for p in &mut self.active {
            p.t -= dt;
        }
        self.active.retain(|p| p.t > 0.0);

        for f in &mut self.foods {
            f.age += world_dt;
            f.pulse = 0.5 + 0.5 * (self.elapsed * 4.0 + f.pos.x as f32).sin();
        }
        for p in &mut self.powers {
            p.age += dt;
            p.life -= dt;
        }
        self.powers.retain(|p| p.life > 0.0);

        self.flee_cores();
        self.magnet_pull(world_dt);
        self.eat_on_head();
        if !self.alive {
            return;
        }

        if self.mode == Mode::Heist {
            self.try_shrink(dt);
            if !self.alive {
                return;
            }
        }

        if matches!(self.mode, Mode::Heist | Mode::Overload | Mode::Firewall)
            && self.powers.is_empty()
            && self.rng.gen::<f32>() < dt * 0.07
        {
            self.spawn_power();
        }

        if self.mode == Mode::Overload {
            self.update_hunters(world_dt);
            if !self.alive {
                return;
            }
            let cap = 1 + (self.eaten / 18) as usize;
            if self.hunters.len() < cap && self.rng.gen::<f32>() < dt * 0.04 {
                self.spawn_hunter();
            }
        }

        self.sync_period();
        let period = self.step_period.max(0.001);
        self.step_accum += dt;
        while self.alive && self.step_accum >= period {
            self.step_accum -= period;
            self.step();
        }
        self.step_alpha = (self.step_accum / period).clamp(0.0, 1.0);
    }

    fn max_inset(&self) -> i32 {
        (self.cols.min(self.rows) / 2 - 4).max(0)
    }

    fn try_shrink(&mut self, dt: f32) {
        self.shrink_t += dt;
        if self.inset >= self.max_inset() {
            return;
        }
        if self.shrink_t < SHRINK_INTERVAL {
            return;
        }
        let next = self.inset + 1;
        let head_crushed = self
            .body
            .front()
            .map(|c| !self.in_arena_inset(*c, next))
            .unwrap_or(false);
        let crushed_body = self
            .body
            .iter()
            .filter(|c| !self.in_arena_inset(**c, next))
            .count();
        let n = self.body.len().max(1);
        let grace = if crushed_body == 0 {
            0.0
        } else if head_crushed {
            SHRINK_HEAD_GRACE
        } else if crushed_body * 2 >= n {
            SHRINK_DRAPE_GRACE
        } else {
            SHRINK_TAIL_GRACE
        };
        if self.shrink_t < SHRINK_INTERVAL + grace {
            return;
        }

        self.shrink_t = 0.0;
        self.inset = next;
        self.events.push(GameEvent::Shrink { inset: self.inset });
        let i = self.inset;
        let cols = self.cols;
        let rows = self.rows;
        self.foods
            .retain(|f| f.pos.x >= i && f.pos.y >= i && f.pos.x < cols - i && f.pos.y < rows - i);
        self.powers
            .retain(|p| p.pos.x >= i && p.pos.y >= i && p.pos.x < cols - i && p.pos.y < rows - i);
        self.refill_food();
        if self
            .body
            .iter()
            .any(|c| c.x < i || c.y < i || c.x >= cols - i || c.y >= rows - i)
        {
            self.kill(Death::Shrink);
        }
    }

    fn current_period(&self) -> f32 {
        let t = (self.eaten as f32) * 0.0038;
        let p = self.speed.base_period() - t;
        p.max(self.speed.min_period())
    }

    fn hunter_period(&self) -> f32 {
        let lag = (HUNTER_START_LAG - self.eaten as f32 * HUNTER_LAG_PER_EAT)
            .clamp(HUNTER_MIN_LAG, HUNTER_START_LAG);
        (self.current_period() * lag).max(self.speed.min_period() * 1.12)
    }

    fn sync_period(&mut self) {
        let p = self.current_period();
        if self.speed_note - p >= SPEEDUP_MIN_DROP {
            self.events.push(GameEvent::SpeedUp { period: p });
            self.speed_note = p;
        }
        self.step_period = p;
    }

    fn flee_cores(&mut self) {
        let Some(&head) = self.body.front() else {
            return;
        };
        let n_food = self.foods.len();
        let mut blocked: HashSet<Cell> = self.body.iter().copied().collect();
        for p in &self.powers {
            blocked.insert(p.pos);
        }
        for p in &self.portals {
            blocked.insert(p.a);
            blocked.insert(p.b);
        }
        for h in &self.hunters {
            blocked.insert(h.pos);
        }
        for f in &self.foods {
            blocked.insert(f.pos);
        }

        let rolls: Vec<f32> = (0..n_food).map(|_| self.rng.gen()).collect();
        for i in 0..n_food {
            if self.foods[i].kind != FoodKind::Core {
                continue;
            }
            let pos = self.foods[i].pos;
            let dist = self.wrap_dist(head, pos);
            if dist > CORE_FLEE_RANGE {
                continue;
            }
            if self.foods[i].age < CORE_FLEE_COOLDOWN {
                continue;
            }

            let stay = self.core_escape_score(pos, pos, head, &blocked);
            let mut best = pos;
            let mut best_s = stay;
            for dir in DIRS {
                let Some(n) = self.advance_raw(pos, dir) else {
                    continue;
                };
                if blocked.contains(&n) {
                    continue;
                }
                let s = self.core_escape_score(pos, n, head, &blocked);
                if s > best_s {
                    best_s = s;
                    best = n;
                }
            }
            if best == pos {
                continue;
            }
            let closer = self.wrap_dist(best, head) < dist;
            if closer {
                continue;
            }
            let must = dist <= 2;
            let roll = rolls[i];
            let go = must || (best_s > stay + 8 && roll < 0.72) || (best_s > stay && roll < 0.40);
            if !go {
                continue;
            }
            blocked.remove(&pos);
            blocked.insert(best);
            self.foods[i].pos = best;
            self.foods[i].age = 0.0;
        }
    }

    fn core_escape_score(&self, from: Cell, to: Cell, head: Cell, blocked: &HashSet<Cell>) -> i32 {
        let d = self.wrap_dist(to, head);
        let d0 = self.wrap_dist(from, head);
        let mut s = d * 20;
        if d > d0 {
            s += 28;
        } else if d < d0 {
            s -= 90;
        }
        let mut open = 0;
        for dir in DIRS {
            if let Some(n) = self.advance_raw(to, dir) {
                if !blocked.contains(&n) {
                    open += 1;
                }
            }
        }
        s += open * 7;
        let ax = (head.x - from.x).abs();
        let ay = (head.y - from.y).abs();
        let moved_x = to.x != from.x;
        if ax >= ay && !moved_x {
            s += 12;
        }
        if ay > ax && moved_x {
            s += 12;
        }
        s
    }

    fn pull_step(&self, from: Cell, toward: Cell) -> (i32, i32) {
        let mut dx = toward.x - from.x;
        let mut dy = toward.y - from.y;
        if self.mode.wrap_walls() {
            if dx.abs() > self.cols / 2 {
                dx -= dx.signum() * self.cols;
            }
            if dy.abs() > self.rows / 2 {
                dy -= dy.signum() * self.rows;
            }
        }
        (dx.signum(), dy.signum())
    }

    fn shift_cell(&self, c: Cell, dx: i32, dy: i32) -> Option<Cell> {
        let n = if self.mode.wrap_walls() {
            Cell::new(
                (c.x + dx).rem_euclid(self.cols),
                (c.y + dy).rem_euclid(self.rows),
            )
        } else {
            Cell::new(c.x + dx, c.y + dy)
        };
        if self.in_arena(n) {
            Some(n)
        } else {
            None
        }
    }

    fn magnet_pull(&mut self, dt: f32) {
        if !self.has_power(PowerKind::Magnet) {
            self.magnet_t = 0.0;
            return;
        }
        let Some(&head) = self.body.front() else {
            return;
        };
        self.magnet_t += dt;
        let interval = (self.step_period * 0.9).clamp(0.07, 0.16);
        if self.magnet_t < interval {
            return;
        }
        self.magnet_t = 0.0;

        let mut blocked: HashSet<Cell> = self.body.iter().copied().collect();
        for p in &self.powers {
            blocked.insert(p.pos);
        }
        for p in &self.portals {
            blocked.insert(p.a);
            blocked.insert(p.b);
        }
        for h in &self.hunters {
            blocked.insert(h.pos);
        }
        for f in &self.foods {
            blocked.insert(f.pos);
        }

        let mut order: Vec<usize> = (0..self.foods.len()).collect();
        order.sort_by_key(|&i| self.wrap_dist(self.foods[i].pos, head));

        for i in order {
            if self.foods[i].kind == FoodKind::Core {
                continue;
            }
            let pos = self.foods[i].pos;
            if self.wrap_dist(pos, head) > MAGNET_RANGE {
                continue;
            }
            let (sx, sy) = self.pull_step(pos, head);
            if sx == 0 && sy == 0 {
                continue;
            }
            let try_axis = |w: &World, dx: i32, dy: i32, blocked: &HashSet<Cell>| -> Option<Cell> {
                let n = w.shift_cell(pos, dx, dy)?;
                if blocked.contains(&n) {
                    return None;
                }
                Some(n)
            };
            let dest = if sx != 0 && sy != 0 {
                try_axis(self, sx, 0, &blocked).or_else(|| try_axis(self, 0, sy, &blocked))
            } else {
                try_axis(self, sx, sy, &blocked)
            };
            if let Some(n) = dest {
                blocked.remove(&pos);
                blocked.insert(n);
                self.foods[i].pos = n;
            }
        }
    }

    fn eat_on_head(&mut self) {
        let Some(&head) = self.body.front() else {
            return;
        };
        while let Some(idx) = self.foods.iter().position(|f| f.pos == head) {
            let food = self.foods.remove(idx);
            self.eat(food, head);
        }
        while let Some(idx) = self.powers.iter().position(|p| p.pos == head) {
            let p = self.powers.remove(idx);
            self.grab_power(p, head);
        }
    }

    fn update_hunters(&mut self, dt: f32) {
        let Some(head) = self.body.front().copied() else {
            return;
        };
        let n = self.hunters.len();
        let base = self.hunter_period();
        let mut positions: Vec<Cell> = self.hunters.iter().map(|h| h.pos).collect();

        for i in 0..n {
            self.tick_hunter_mood(i, dt, base);
            if self.hunters[i].mood == HunterMood::Pause {
                self.hunters[i].prev = self.hunters[i].pos;
                continue;
            }
            self.hunters[i].step_accum += dt;
            let period = self.hunters[i].period.max(0.04);
            while self.hunters[i].step_accum >= period {
                self.hunters[i].step_accum -= period;
                self.step_hunter(i, head, &mut positions);
                if self.hunters[i].mood == HunterMood::Lunge {
                    self.hunters[i].lunge_steps = self.hunters[i].lunge_steps.saturating_sub(1);
                    if self.hunters[i].lunge_steps == 0 {
                        self.hunters[i].mood = HunterMood::Pause;
                        self.hunters[i].mood_t = self.rng.gen_range(0.22..0.55);
                        self.hunters[i].step_accum = 0.0;
                        break;
                    }
                }
            }
        }

        if !self.has_power(PowerKind::Ghost) {
            if self.hunters.iter().any(|h| h.pos == head) {
                self.kill(Death::Hunter);
            }
        }
    }

    fn tick_hunter_mood(&mut self, i: usize, dt: f32, base: f32) {
        self.hunters[i].mood_t -= dt;
        match self.hunters[i].mood {
            HunterMood::Pause => {
                if self.hunters[i].mood_t <= 0.0 {
                    if self.rng.gen::<f32>() < 0.62 {
                        self.hunters[i].mood = HunterMood::Lunge;
                        self.hunters[i].lunge_steps = self.rng.gen_range(2u8..=4);
                        self.hunters[i].mood_t = 2.0;
                        self.hunters[i].period = (base * HUNTER_LUNGE_SCALE).max(0.04);
                    } else {
                        self.hunters[i].mood = HunterMood::Stalk;
                        self.hunters[i].mood_t = self.rng.gen_range(0.7..1.8);
                        self.hunters[i].period = base;
                    }
                    self.hunters[i].step_accum = 0.0;
                }
            }
            HunterMood::Stalk => {
                let jitter = 1.0 + (i % 3) as f32 * 0.05;
                self.hunters[i].period = base * jitter;
                if self.hunters[i].mood_t <= 0.0 {
                    let r = self.rng.gen::<f32>();
                    if r < 0.42 {
                        self.hunters[i].mood = HunterMood::Pause;
                        self.hunters[i].mood_t = self.rng.gen_range(0.28..0.70);
                        self.hunters[i].step_accum = 0.0;
                    } else if r < 0.70 {
                        self.hunters[i].mood = HunterMood::Lunge;
                        self.hunters[i].lunge_steps = self.rng.gen_range(2u8..=4);
                        self.hunters[i].period = (base * HUNTER_LUNGE_SCALE).max(0.04);
                        self.hunters[i].mood_t = 2.0;
                    } else {
                        self.hunters[i].mood_t = self.rng.gen_range(0.6..1.6);
                    }
                }
            }
            HunterMood::Lunge => {
                self.hunters[i].period = (base * HUNTER_LUNGE_SCALE).max(0.04);
            }
        }
    }

    fn step_hunter(&mut self, i: usize, head: Cell, positions: &mut [Cell]) {
        let pos = self.hunters[i].pos;
        let dir = self.hunters[i].dir;
        let mood = self.hunters[i].mood;
        let mut options = DIRS;
        options.sort_by_cached_key(|d| {
            self.advance_raw(pos, *d)
                .map(|n| self.wrap_dist(n, head))
                .unwrap_or(i32::MAX)
        });

        let pick = if mood == HunterMood::Lunge {
            0
        } else {
            let r = self.rng.gen::<f32>();
            if r < 0.62 {
                0
            } else if r < 0.86 {
                1
            } else {
                2
            }
        };

        let mut order: Vec<Dir> = Vec::with_capacity(5);
        if mood == HunterMood::Stalk {
            if let (Some(best_n), Some(cur_n)) = (
                self.advance_raw(pos, options[0]),
                self.advance_raw(pos, dir),
            ) {
                if self.wrap_dist(cur_n, head) <= self.wrap_dist(best_n, head) + 1 {
                    order.push(dir);
                }
            }
        }
        order.push(options[pick.min(3)]);
        for d in options {
            if !order.contains(&d) {
                order.push(d);
            }
        }

        self.hunters[i].prev = pos;
        let mut fallback: Option<(Dir, Cell)> = None;
        for d in order {
            if d == dir.opposite() && self.rng.gen::<f32>() < 0.82 {
                continue;
            }
            let Some(n) = self.advance_raw(pos, d) else {
                continue;
            };
            let other_hit = positions.iter().enumerate().any(|(j, p)| j != i && *p == n);
            if other_hit {
                if fallback.is_none() {
                    fallback = Some((d, n));
                }
                continue;
            }
            self.hunters[i].dir = d;
            self.hunters[i].pos = n;
            positions[i] = n;
            return;
        }
        if let Some((d, n)) = fallback {
            self.hunters[i].dir = d;
            self.hunters[i].pos = n;
            positions[i] = n;
        }
    }

    fn step(&mut self) {
        self.prev_body = self.body.clone();
        if let Some(d) = self.dir_queue.pop_front() {
            if d != self.dir.opposite() {
                self.dir = d;
            }
        }
        let head = *self.body.front().unwrap();
        let mut next = match self.advance_raw(head, self.dir) {
            Some(n) => n,
            None => {
                self.kill(if self.mode == Mode::Heist {
                    Death::Shrink
                } else {
                    Death::Firewall
                });
                return;
            }
        };

        let ghost = self.has_power(PowerKind::Ghost);
        let mut blocked: HashSet<Cell> = self.body.iter().copied().collect();
        if self.grow == 0 {
            if let Some(&tail) = self.body.back() {
                blocked.remove(&tail);
            }
        }
        if !ghost {
            for h in &self.hunters {
                blocked.insert(h.pos);
            }
        }
        if self.portal_partner(next).is_some() {
            let landing = self.portal_hop(next, self.dir, &blocked);
            self.events.push(GameEvent::Portal {
                from: next,
                to: landing,
            });
            next = landing;
        }

        let hitting_tail = self.grow == 0 && self.body.back().copied() == Some(next);
        if !ghost && self.body.contains(&next) && !hitting_tail {
            self.kill(Death::SelfBite);
            return;
        }
        if !ghost && self.hunters.iter().any(|h| h.pos == next) {
            self.kill(Death::Hunter);
            return;
        }

        self.body.push_front(next);

        if let Some(idx) = self.foods.iter().position(|f| f.pos == next) {
            let food = self.foods.remove(idx);
            self.eat(food, next);
        } else if let Some(idx) = self.powers.iter().position(|p| p.pos == next) {
            let p = self.powers.remove(idx);
            self.grab_power(p, next);
        }

        if self.grow > 0 {
            self.grow -= 1;
        } else {
            self.body.pop_back();
        }

        self.ticks += 1;
        self.sync_period();
    }

    fn eat(&mut self, food: Food, pos: Cell) {
        self.eaten += 1;
        if self.combo_t > 0.0 {
            self.combo += 1;
        } else {
            self.combo = 1;
        }
        self.combo_t = COMBO_WINDOW
            + match food.kind {
                FoodKind::Cluster => COMBO_CLUSTER_BONUS,
                FoodKind::Core => COMBO_CORE_BONUS,
                _ => 0.0,
            };
        if self.combo > self.combo_peak {
            self.combo_peak = self.combo;
        }
        let fork = if self.has_power(PowerKind::Fork) {
            2
        } else {
            1
        };
        let points =
            food.kind.base_points() * (self.combo as u64).max(1) * self.mode.score_mult() * fork;
        self.score += points;
        self.grow += food.kind.grow();
        self.events.push(GameEvent::Ate {
            pos,
            kind: food.kind,
            combo: self.combo,
            points,
        });
        self.sync_period();
        self.refill_food();
        if food.kind == FoodKind::Core && self.mode == Mode::Heist {
            self.spawn_food(Some(FoodKind::Core));
        }
    }

    fn grab_power(&mut self, p: PowerSpawn, pos: Cell) {
        self.events.push(GameEvent::PowerGrab { pos, kind: p.kind });
        if let Some(existing) = self.active.iter_mut().find(|a| a.kind == p.kind) {
            existing.t = p.kind.duration();
        } else {
            self.active.push(ActivePower {
                kind: p.kind,
                t: p.kind.duration(),
            });
        }
        self.score += 15 * self.mode.score_mult();
    }

    fn kill(&mut self, reason: Death) {
        if !self.alive {
            return;
        }
        self.alive = false;
        self.death = Some(reason);
        self.death_t = 0.0;
        let pos = *self.body.front().unwrap_or(&Cell::new(0, 0));
        self.events.push(GameEvent::Died {
            pos,
            reason,
            length: self.body.len(),
        });
    }

    /// Visual position of segment i, interpolating from previous step.
    pub fn visual_segment(&self, i: usize) -> (f32, f32) {
        let alpha = if self.alive { self.step_alpha } else { 1.0 };
        let cur = self.body.get(i).copied();
        let prev = self.prev_body.get(i).copied().or(cur);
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

    /// Head visual cell coords (float).
    pub fn visual_head(&self) -> (f32, f32) {
        self.visual_segment(0)
    }

    fn auto_blocked(&self) -> HashSet<Cell> {
        let mut blocked: HashSet<Cell> = self.body.iter().copied().collect();
        if self.grow == 0 {
            if let Some(&tail) = self.body.back() {
                blocked.remove(&tail);
            }
        }
        if !self.has_power(PowerKind::Ghost) {
            for h in &self.hunters {
                blocked.insert(h.pos);
            }
        }
        blocked
    }

    fn space_from(&self, start: Cell, blocked: &HashSet<Cell>, limit: i32) -> i32 {
        if !self.in_arena(start) {
            return 0;
        }
        let mut seen: HashSet<Cell> = HashSet::new();
        let mut q = VecDeque::new();
        seen.insert(start);
        q.push_back(start);
        while let Some(c) = q.pop_front() {
            if seen.len() as i32 >= limit {
                break;
            }
            for d in DIRS {
                let Some(raw) = self.advance_raw(c, d) else {
                    continue;
                };
                let n = self.through_portal(raw, d, blocked);
                if seen.contains(&n) {
                    continue;
                }
                if blocked.contains(&n) && n != start {
                    continue;
                }
                seen.insert(n);
                q.push_back(n);
            }
        }
        seen.len() as i32
    }

    fn escape_count(&self, from: Cell, blocked: &HashSet<Cell>) -> i32 {
        DIRS.iter()
            .filter(|d| match self.peek(from, **d, blocked) {
                Some(n) => n == from || !blocked.contains(&n),
                None => false,
            })
            .count() as i32
    }

    fn eval_dir(&self, d: Dir, target: Option<Cell>, blocked: &HashSet<Cell>) -> i32 {
        if d == self.dir.opposite() {
            return DEATH_SCORE + 1;
        }
        let Some(&head) = self.body.front() else {
            return DEATH_SCORE;
        };
        let Some(n) = self.peek(head, d, blocked) else {
            return DEATH_SCORE;
        };
        let ghost = self.has_power(PowerKind::Ghost);
        if self.body.contains(&n) {
            let tail_ok = self.grow == 0 && self.body.back().copied() == Some(n);
            if !tail_ok && !ghost {
                return DEATH_SCORE;
            }
        }
        if !ghost && self.hunters.iter().any(|h| h.pos == n) {
            return DEATH_SCORE;
        }

        let mut after = blocked.clone();
        after.insert(n);

        let need = self.body.len() as i32 + 2;
        let limit = AUTO_SPACE_LIMIT.max(need + 8);
        let space = self.space_from(n, &after, limit);
        let mut s = 0;
        s += space.min(need + 10) * 5;
        if space < self.body.len() as i32 {
            s -= 5000 + (self.body.len() as i32 - space) * 50;
        } else if space < need {
            s -= (need - space) * 80;
        }

        let escapes = self.escape_count(n, &after);
        s += escapes * 16;
        if escapes == 0 {
            s -= 3200;
        } else if escapes == 1 {
            s -= 90;
        }

        if let Some(t) = target {
            let d0 = self.wrap_dist(head, t);
            let d1 = self.wrap_dist(n, t);
            s -= d1 * 10;
            if d1 < d0 {
                s += 18;
            }
            if d1 == 0 {
                s += 50;
            }
            if d == self.dir && (head.x == t.x || head.y == t.y) && d1 < d0 {
                s += 14;
            }
        }

        if d == self.dir {
            s += 12;
        }

        if !self.mode.wrap_walls() {
            let i = self.inset;
            let wall = (n.x - i)
                .min(n.y - i)
                .min(self.cols - 1 - i - n.x)
                .min(self.rows - 1 - i - n.y);
            if wall == 0 {
                s -= 10;
            }
        }

        for h in &self.hunters {
            match self.wrap_dist(n, h.pos) {
                0 => s -= 1600,
                1 => s -= 90,
                2 => s -= 22,
                _ => {}
            }
        }
        s
    }

    /// Lookahead autopilot for the title-screen demo reel. Never 180s. Prefers food and space.
    pub fn auto_steer(&mut self) {
        if !self.alive {
            return;
        }
        let Some(&head) = self.body.front() else {
            return;
        };
        let blocked = self.auto_blocked();
        let target = self
            .foods
            .iter()
            .min_by_key(|f| {
                let d = self.wrap_dist(head, f.pos);
                let value = match f.kind {
                    FoodKind::Core => 0,
                    FoodKind::Cluster => 1,
                    FoodKind::Volt => 2,
                    FoodKind::Byte => 3,
                };
                (d, value)
            })
            .map(|f| f.pos);

        let mut ranked: [(i32, Dir); 4] = [
            (self.eval_dir(Dir::Up, target, &blocked), Dir::Up),
            (self.eval_dir(Dir::Down, target, &blocked), Dir::Down),
            (self.eval_dir(Dir::Left, target, &blocked), Dir::Left),
            (self.eval_dir(Dir::Right, target, &blocked), Dir::Right),
        ];
        ranked.sort_by(|a, b| b.0.cmp(&a.0));
        let best_s = ranked[0].0;
        let current_s = self.eval_dir(self.dir, target, &blocked);
        let chosen = if current_s > DEATH_SCORE / 2 && current_s >= best_s - 16 {
            self.dir
        } else {
            ranked[0].1
        };

        if let Some(&q) = self.dir_queue.front() {
            let q_s = self.eval_dir(q, target, &blocked);
            if q_s > DEATH_SCORE / 2 {
                return;
            }
            self.dir_queue.clear();
        }

        if chosen != self.dir {
            self.enqueue_dir(chosen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_once(w: &mut World) {
        w.step_accum = w.step_period.max(0.001);
        w.update(0.0);
    }

    fn bare(mode: Mode) -> World {
        let mut w = World::new(16, 12, mode, Speed::Normal, 7);
        w.foods.clear();
        w.powers.clear();
        w.portals.clear();
        w.hunters.clear();
        w.events.clear();
        w
    }

    #[test]
    fn food_counts_by_mode() {
        let c = World::new(20, 14, Mode::Classic, Speed::Normal, 1);
        let f = World::new(20, 14, Mode::Firewall, Speed::Normal, 1);
        let h = World::new(20, 14, Mode::Heist, Speed::Normal, 1);
        let o = World::new(20, 14, Mode::Overload, Speed::Normal, 1);
        assert_eq!(c.foods.len(), 1);
        assert_eq!(f.foods.len(), 1);
        assert_eq!(h.foods.len(), 2);
        assert_eq!(o.foods.len(), 4);
    }

    #[test]
    fn spawn_never_on_snake_or_outside_inset() {
        let mut w = World::new(18, 12, Mode::Heist, Speed::Normal, 99);
        w.inset = 2;
        w.foods.clear();
        w.powers.clear();
        for _ in 0..12 {
            w.spawn_food(None);
            w.spawn_power();
        }
        for f in &w.foods {
            assert!(w.in_arena(f.pos));
            assert!(!w.body.contains(&f.pos));
        }
        for p in &w.powers {
            assert!(w.in_arena(p.pos));
            assert!(!w.body.contains(&p.pos));
        }
    }

    #[test]
    fn dir_buffer_ignores_180_allows_corner() {
        let mut w = bare(Mode::Classic);
        w.dir = Dir::Right;
        w.enqueue_dir(Dir::Left);
        assert!(w.dir_queue.is_empty());
        w.enqueue_dir(Dir::Down);
        w.enqueue_dir(Dir::Right);
        assert_eq!(
            w.dir_queue.iter().copied().collect::<Vec<_>>(),
            vec![Dir::Down, Dir::Right]
        );
        w.enqueue_dir(Dir::Left);
        assert_eq!(
            w.dir_queue.iter().copied().collect::<Vec<_>>(),
            vec![Dir::Down, Dir::Left]
        );
        w.dir_queue.clear();
        w.enqueue_dir(Dir::Down);
        w.enqueue_dir(Dir::Up);
        assert_eq!(
            w.dir_queue.iter().copied().collect::<Vec<_>>(),
            vec![Dir::Up]
        );
    }

    #[test]
    fn wrap_classic_firewall_kills() {
        let mut w = bare(Mode::Classic);
        let cy = w.body.front().unwrap().y;
        w.body = VecDeque::from([Cell::new(0, cy), Cell::new(1, cy), Cell::new(2, cy)]);
        w.prev_body = w.body.clone();
        w.dir = Dir::Left;
        step_once(&mut w);
        assert!(w.alive);
        assert_eq!(w.body.front().unwrap().x, w.cols - 1);

        let mut w = bare(Mode::Firewall);
        let cy = w.body.front().unwrap().y;
        w.body = VecDeque::from([Cell::new(0, cy), Cell::new(1, cy), Cell::new(2, cy)]);
        w.prev_body = w.body.clone();
        w.dir = Dir::Left;
        step_once(&mut w);
        assert!(!w.alive);
        assert_eq!(w.death, Some(Death::Firewall));
    }

    #[test]
    fn byte_grows_one() {
        let mut w = bare(Mode::Classic);
        let head = *w.body.front().unwrap();
        let next = Cell::new(head.x + 1, head.y);
        let len = w.body.len();
        w.foods.push(Food {
            pos: next,
            kind: FoodKind::Byte,
            age: 1.0,
            pulse: 0.0,
        });
        w.grow = 0;
        step_once(&mut w);
        assert!(w.alive);
        assert_eq!(w.body.len(), len + 1);
        assert_eq!(w.grow, 0);
        assert_eq!(w.combo, 1);
        assert!((w.combo_t - COMBO_WINDOW).abs() < 0.001);
    }

    #[test]
    fn cluster_combo_bonus_and_grow() {
        let mut w = bare(Mode::Classic);
        let head = *w.body.front().unwrap();
        let next = Cell::new(head.x + 1, head.y);
        let len = w.body.len();
        w.foods.push(Food {
            pos: next,
            kind: FoodKind::Cluster,
            age: 1.0,
            pulse: 0.0,
        });
        step_once(&mut w);
        assert_eq!(w.body.len(), len + 1);
        assert_eq!(w.grow, 1);
        assert!((w.combo_t - (COMBO_WINDOW + COMBO_CLUSTER_BONUS)).abs() < 0.001);
    }

    #[test]
    fn combo_breaks_after_window() {
        let mut w = bare(Mode::Classic);
        w.combo = 3;
        w.combo_t = 0.05;
        w.update(0.1);
        assert_eq!(w.combo, 0);
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::ComboBreak { peak: 3 })));
    }

    #[test]
    fn magnet_skips_cores_and_does_not_stack() {
        let mut w = bare(Mode::Classic);
        let head = *w.body.front().unwrap();
        w.active.push(ActivePower {
            kind: PowerKind::Magnet,
            t: 6.0,
        });
        let core = Cell::new(head.x + 3, head.y);
        let a = Cell::new(head.x + 4, head.y);
        let b = Cell::new(head.x + 5, head.y);
        w.foods = vec![
            Food {
                pos: core,
                kind: FoodKind::Core,
                age: 1.0,
                pulse: 0.0,
            },
            Food {
                pos: a,
                kind: FoodKind::Byte,
                age: 1.0,
                pulse: 0.0,
            },
            Food {
                pos: b,
                kind: FoodKind::Byte,
                age: 1.0,
                pulse: 0.0,
            },
        ];
        w.magnet_t = 10.0;
        w.magnet_pull(0.2);
        let core_pos = w
            .foods
            .iter()
            .find(|f| f.kind == FoodKind::Core)
            .unwrap()
            .pos;
        assert_eq!(core_pos, core);
        let mut seen = HashSet::new();
        for f in &w.foods {
            assert!(seen.insert(f.pos), "stacked food at {:?}", f.pos);
        }
    }

    #[test]
    fn portal_nudges_off_body() {
        let mut w = bare(Mode::Overload);
        w.body = VecDeque::from([
            Cell::new(5, 5),
            Cell::new(4, 5),
            Cell::new(3, 5),
            Cell::new(4, 4),
        ]);
        w.prev_body = w.body.clone();
        w.dir = Dir::Right;
        w.dir_queue.clear();
        w.portals = vec![Portal {
            a: Cell::new(6, 5),
            b: Cell::new(4, 5),
            hue: 0.0,
        }];
        step_once(&mut w);
        assert!(
            w.alive,
            "portal landing should not self-bite if a nudge exists"
        );
        let head = *w.body.front().unwrap();
        assert!(!w.body.iter().skip(1).any(|c| *c == head));
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Portal { .. })));
    }

    #[test]
    fn hunter_never_spawns_on_snake() {
        let mut w = World::new(16, 12, Mode::Overload, Speed::Normal, 3);
        w.hunters.clear();
        for _ in 0..8 {
            w.spawn_hunter();
        }
        for h in &w.hunters {
            assert!(!w.body.contains(&h.pos));
        }
    }

    #[test]
    fn ghost_phases_hunters() {
        let mut w = bare(Mode::Overload);
        let head = *w.body.front().unwrap();
        let next = Cell::new(head.x + 1, head.y);
        w.hunters.push(Hunter {
            pos: next,
            prev: next,
            dir: Dir::Left,
            step_accum: 0.0,
            period: 0.2,
            mood: HunterMood::Pause,
            mood_t: 9.0,
            lunge_steps: 0,
        });
        w.active.push(ActivePower {
            kind: PowerKind::Ghost,
            t: 5.0,
        });
        step_once(&mut w);
        assert!(w.alive);
        assert_eq!(w.body.front().copied(), Some(next));
    }

    #[test]
    fn heist_shrink_waits_a_beat_on_head() {
        let mut w = bare(Mode::Heist);
        w.body = VecDeque::from([Cell::new(0, 6), Cell::new(0, 7), Cell::new(0, 8)]);
        w.prev_body = w.body.clone();
        w.dir = Dir::Up;
        w.dir_queue.clear();
        w.inset = 0;
        w.shrink_t = SHRINK_INTERVAL;
        w.step_accum = 0.0;
        w.update(0.4);
        assert_eq!(w.inset, 0);
        assert!(w.alive);
        w.update(0.6);
        assert_eq!(w.inset, 1);
        assert!(!w.alive);
        assert_eq!(w.death, Some(Death::Shrink));
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Shrink { .. })));
    }

    #[test]
    fn speedup_only_when_period_drops() {
        let mut w = bare(Mode::Classic);
        w.eaten = 0;
        w.sync_period();
        w.events.clear();
        w.eaten = 1;
        w.sync_period();
        assert!(w
            .events
            .iter()
            .all(|e| !matches!(e, GameEvent::SpeedUp { .. })));
        w.eaten = 4;
        w.sync_period();
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::SpeedUp { .. })));
    }

    #[test]
    fn auto_steer_avoids_immediate_wall() {
        let mut w = bare(Mode::Firewall);
        let cy = w.body.front().unwrap().y;
        w.body = VecDeque::from([Cell::new(0, cy), Cell::new(1, cy), Cell::new(2, cy)]);
        w.prev_body = w.body.clone();
        w.dir = Dir::Left;
        w.dir_queue.clear();
        w.foods.push(Food {
            pos: Cell::new(0, cy),
            kind: FoodKind::Byte,
            age: 1.0,
            pulse: 0.0,
        });
        w.auto_steer();
        assert!(!w.dir_queue.contains(&Dir::Left));
        let turn = w.dir_queue.front().copied().unwrap_or(w.dir);
        assert_ne!(turn, Dir::Left);
    }
}
