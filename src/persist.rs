use std::fs;

use serde::{Deserialize, Serialize};

use crate::config::config_dir;
use crate::types::{rank_for, Mode};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub name: String,
    pub score: u64,
    pub mode: Mode,
    pub combo: u32,
    pub length: usize,
    pub when: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Scoreboard {
    pub entries: Vec<ScoreEntry>,
}

impl Scoreboard {
    pub fn path() -> std::path::PathBuf {
        config_dir().join("scores.json")
    }

    pub fn load() -> Self {
        if let Ok(s) = fs::read_to_string(Self::path()) {
            if let Ok(b) = serde_json::from_str(&s) {
                return b;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let _ = fs::create_dir_all(config_dir());
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::path(), s);
        }
    }

    pub fn submit(&mut self, entry: ScoreEntry) -> usize {
        self.entries.push(entry);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        self.entries.truncate(20);
        self.save();
        0
    }

    pub fn rank_of(&self, score: u64) -> usize {
        self.entries.iter().filter(|e| e.score > score).count() + 1
    }

    pub fn best(&self, mode: Option<Mode>) -> u64 {
        self.entries
            .iter()
            .filter(|e| mode.is_none() || Some(e.mode) == mode)
            .map(|e| e.score)
            .max()
            .unwrap_or(0)
    }
}

pub fn stamp_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_utc(secs)
}

/// UTC `YYYY-MM-DD HH:MM` without extra crates (Howard Hinnant civil-from-days).
fn format_unix_utc(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let tod = secs % 86400;
    let hh = tod / 3600;
    let mm = (tod % 3600) / 60;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02} UTC")
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

pub fn title_for(score: u64) -> &'static str {
    rank_for(score)
}

#[cfg(test)]
mod tests {
    use super::format_unix_utc;

    #[test]
    fn unix_epoch_formats() {
        assert_eq!(format_unix_utc(0), "1970-01-01 00:00 UTC");
    }

    #[test]
    fn known_stamp_formats() {
        assert_eq!(format_unix_utc(1787918400), "2026-08-28 12:00 UTC");
    }
}
