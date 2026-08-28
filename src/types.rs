use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn wrapping_add(self, dir: Dir, cols: i32, rows: i32) -> Self {
        let (dx, dy) = dir.delta();
        Self {
            x: (self.x + dx).rem_euclid(cols),
            y: (self.y + dy).rem_euclid(rows),
        }
    }

    pub fn checked_add(self, dir: Dir, cols: i32, rows: i32) -> Option<Self> {
        let (dx, dy) = dir.delta();
        let x = self.x + dx;
        let y = self.y + dy;
        if x < 0 || y < 0 || x >= cols || y >= rows {
            None
        } else {
            Some(Self { x, y })
        }
    }

    pub fn manhattan(self, other: Self) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn turn_left(self) -> Self {
        match self {
            Dir::Up => Dir::Left,
            Dir::Left => Dir::Down,
            Dir::Down => Dir::Right,
            Dir::Right => Dir::Up,
        }
    }

    pub fn turn_right(self) -> Self {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    pub fn as_chars(self) -> (char, char) {
        match self {
            Dir::Up => ('▲', '^'),
            Dir::Down => ('▼', 'v'),
            Dir::Left => ('◀', '<'),
            Dir::Right => ('▶', '>'),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Boot,
    Title,
    Playing,
    Paused,
    GameOver,
    HighScores,
    Help,
    Settings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Classic,
    Firewall,
    Heist,
    Overload,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Classic, Mode::Firewall, Mode::Heist, Mode::Overload];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Classic => "CLASSIC",
            Mode::Firewall => "FIREWALL",
            Mode::Heist => "HEIST",
            Mode::Overload => "OVERLOAD",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            Mode::Classic => "wrap the grid · clean packets",
            Mode::Firewall => "solid walls · no second chances",
            Mode::Heist => "the room shrinks · steal the core",
            Mode::Overload => "portals · hunters · chaos",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Mode::Classic => Mode::Firewall,
            Mode::Firewall => Mode::Heist,
            Mode::Heist => Mode::Overload,
            Mode::Overload => Mode::Classic,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Mode::Classic => Mode::Overload,
            Mode::Firewall => Mode::Classic,
            Mode::Heist => Mode::Firewall,
            Mode::Overload => Mode::Heist,
        }
    }

    pub fn score_mult(self) -> u64 {
        match self {
            Mode::Classic => 1,
            Mode::Firewall => 2,
            Mode::Heist => 3,
            Mode::Overload => 4,
        }
    }

    pub fn wrap_walls(self) -> bool {
        matches!(self, Mode::Classic | Mode::Overload)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skin {
    #[default]
    Cyanwire,
    Venom,
    Matrix,
    Solar,
    Ghost,
}

impl Skin {
    pub const ALL: [Skin; 5] = [
        Skin::Cyanwire,
        Skin::Venom,
        Skin::Matrix,
        Skin::Solar,
        Skin::Ghost,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Skin::Cyanwire => "CYANWIRE",
            Skin::Venom => "VENOM",
            Skin::Matrix => "MATRIX",
            Skin::Solar => "SOLAR",
            Skin::Ghost => "GHOST",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Skin::Cyanwire => Skin::Venom,
            Skin::Venom => Skin::Matrix,
            Skin::Matrix => Skin::Solar,
            Skin::Solar => Skin::Ghost,
            Skin::Ghost => Skin::Cyanwire,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Skin::Cyanwire => Skin::Ghost,
            Skin::Venom => Skin::Cyanwire,
            Skin::Matrix => Skin::Venom,
            Skin::Solar => Skin::Matrix,
            Skin::Ghost => Skin::Solar,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    Chill,
    #[default]
    Normal,
    Insane,
}

impl Speed {
    pub fn name(self) -> &'static str {
        match self {
            Speed::Chill => "CHILL",
            Speed::Normal => "NORMAL",
            Speed::Insane => "INSANE",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Speed::Chill => Speed::Normal,
            Speed::Normal => Speed::Insane,
            Speed::Insane => Speed::Chill,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Speed::Chill => Speed::Insane,
            Speed::Normal => Speed::Chill,
            Speed::Insane => Speed::Normal,
        }
    }

    pub fn base_period(self) -> f32 {
        match self {
            Speed::Chill => 0.165,
            Speed::Normal => 0.118,
            Speed::Insane => 0.078,
        }
    }

    pub fn min_period(self) -> f32 {
        match self {
            Speed::Chill => 0.080,
            Speed::Normal => 0.052,
            Speed::Insane => 0.038,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoodKind {
    Byte,
    Cluster,
    Core,
    Volt,
}

impl FoodKind {
    pub fn base_points(self) -> u64 {
        match self {
            FoodKind::Byte => 10,
            FoodKind::Cluster => 30,
            FoodKind::Core => 80,
            FoodKind::Volt => 20,
        }
    }

    pub fn grow(self) -> u32 {
        match self {
            FoodKind::Byte => 1,
            FoodKind::Cluster => 2,
            FoodKind::Core => 3,
            FoodKind::Volt => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    Ghost,
    Magnet,
    Overclock,
    Fork,
}

impl PowerKind {
    pub fn name(self) -> &'static str {
        match self {
            PowerKind::Ghost => "GHOST",
            PowerKind::Magnet => "MAGNET",
            PowerKind::Overclock => "OVERCLOCK",
            PowerKind::Fork => "FORK",
        }
    }

    pub fn duration(self) -> f32 {
        match self {
            PowerKind::Ghost => 5.0,
            PowerKind::Magnet => 6.0,
            PowerKind::Overclock => 4.0,
            PowerKind::Fork => 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Death {
    SelfBite,
    Firewall,
    Shrink,
    Hunter,
}

impl Death {
    pub fn label(self) -> &'static str {
        match self {
            Death::SelfBite => "SEGMENT FAULT",
            Death::Firewall => "FIREWALL TRIPPED",
            Death::Shrink => "CRUSHED BY THE ROOM",
            Death::Hunter => "PACKET SNIffED YOU",
        }
    }
}

#[derive(Clone, Debug)]
pub enum GameEvent {
    Ate {
        pos: Cell,
        kind: FoodKind,
        combo: u32,
        points: u64,
    },
    PowerGrab {
        pos: Cell,
        kind: PowerKind,
    },
    Died {
        pos: Cell,
        reason: Death,
        length: usize,
    },
    ComboBreak {
        peak: u32,
    },
    SpeedUp {
        period: f32,
    },
    Shrink {
        inset: i32,
    },
    Portal {
        from: Cell,
        to: Cell,
    },
    SpawnFood {
        pos: Cell,
        kind: FoodKind,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: lerp_u8(self.r, other.r, t),
            g: lerp_u8(self.g, other.g, t),
            b: lerp_u8(self.b, other.b, t),
        }
    }

    pub fn scale(self, s: f32) -> Self {
        Self {
            r: (self.r as f32 * s).clamp(0.0, 255.0) as u8,
            g: (self.g as f32 * s).clamp(0.0, 255.0) as u8,
            b: (self.b as f32 * s).clamp(0.0, 255.0) as u8,
        }
    }

    pub fn add(self, other: Self) -> Self {
        Self {
            r: self.r.saturating_add(other.r),
            g: self.g.saturating_add(other.g),
            b: self.b.saturating_add(other.b),
        }
    }

    pub fn fade(self, t: f32) -> Self {
        self.scale(t.clamp(0.0, 1.0))
    }

    pub fn luma(self) -> f32 {
        (self.r as f32 * 0.299 + self.g as f32 * 0.587 + self.b as f32 * 0.114) / 255.0
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

/// Rank titles awarded at game over from peak score.
pub fn rank_for(score: u64) -> &'static str {
    match score {
        0..=99 => "SCRIPT KIDDIE",
        100..=299 => "PACKET RAT",
        300..=699 => "SOCKET JOCKEY",
        700..=1499 => "ROOTKIT ROOKIE",
        1500..=2999 => "FIREWALL PHANTOM",
        3000..=5999 => "ZERO-DAY SNAKE",
        6000..=9999 => "L33T WORM",
        10000..=19999 => "KERNEL DRAGON",
        _ => "GHOST IN THE SHELL",
    }
}

pub struct Layout {
    pub term_w: u16,
    pub term_h: u16,
    pub hud_rows: u16,
    pub footer_rows: u16,
    pub board_col: u16,
    pub board_row: u16,
    pub board_cols: u16,
    pub board_rows: u16,
    pub cell_px: i32,
    pub grid_w: i32,
    pub grid_h: i32,
    pub px_x: i32,
    pub px_y: i32,
    pub too_small: bool,
}

impl Layout {
    pub fn compute(term_w: u16, term_h: u16) -> Self {
        let hud_rows = 2;
        let footer_rows = 1;
        let too_small = term_w < 64 || term_h < 20;
        let inner_w = term_w.saturating_sub(4).max(8);
        let inner_h = term_h.saturating_sub(hud_rows + footer_rows + 2).max(6);
        let px_w = inner_w as i32;
        let px_h = inner_h as i32 * 2;

        let mut cell_px = if term_h >= 40 {
            6
        } else if term_h >= 32 {
            5
        } else if term_h >= 26 {
            4
        } else {
            3
        };

        while cell_px > 2 {
            if px_w / cell_px >= 16 && px_h / cell_px >= 10 {
                break;
            }
            cell_px -= 1;
        }

        let grid_w = (px_w / cell_px).clamp(12, 48);
        let grid_h = (px_h / cell_px).clamp(8, 32);
        let used_w = grid_w * cell_px;
        let used_h = grid_h * cell_px;
        let board_cols = used_w as u16;
        let board_rows = ((used_h + 1) / 2) as u16;
        let board_col = (term_w.saturating_sub(board_cols)) / 2;
        let board_row = hud_rows + 1;

        Self {
            term_w,
            term_h,
            hud_rows,
            footer_rows,
            board_col,
            board_row,
            board_cols,
            board_rows,
            cell_px,
            grid_w,
            grid_h,
            px_x: board_col as i32,
            px_y: board_row as i32 * 2,
            too_small,
        }
    }

    pub fn cell_to_px(&self, c: Cell) -> (f32, f32) {
        let x = self.px_x as f32 + (c.x as f32 + 0.5) * self.cell_px as f32;
        let y = self.px_y as f32 + (c.y as f32 + 0.5) * self.cell_px as f32;
        (x, y)
    }

    pub fn cell_origin(&self, c: Cell) -> (i32, i32) {
        (
            self.px_x + c.x * self.cell_px,
            self.px_y + c.y * self.cell_px,
        )
    }
}
