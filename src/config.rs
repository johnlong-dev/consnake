use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::types::{Mode, Skin, Speed};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub skin: Skin,
    pub mode: Mode,
    pub speed: Speed,
    pub muted: bool,
    pub particles: bool,
    pub crt: bool,
    pub shake: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skin: Skin::Cyanwire,
            mode: Mode::Classic,
            speed: Speed::Normal,
            muted: false,
            particles: true,
            crt: true,
            shake: true,
        }
    }
}

pub fn config_dir() -> PathBuf {
    if let Ok(h) = std::env::var("HOME") {
        PathBuf::from(h).join(".consnake")
    } else if let Ok(h) = std::env::var("USERPROFILE") {
        PathBuf::from(h).join(".consnake")
    } else {
        PathBuf::from(".").join(".consnake")
    }
}

impl Config {
    pub fn path() -> PathBuf {
        config_dir().join("config.json")
    }

    pub fn load() -> Self {
        let p = Self::path();
        if let Ok(s) = fs::read_to_string(&p) {
            if let Ok(c) = serde_json::from_str(&s) {
                return c;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::path(), s);
        }
    }
}
