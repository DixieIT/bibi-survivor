use crate::upgrades::Upgrades;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// How far a run got. Ordered by wave reached, then skeletons defeated.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Score {
    pub wave: u32,
    pub defeated: u32,
}

/// A run in progress, as it stood when its current wave began.
#[derive(Clone, Serialize, Deserialize)]
pub struct SavedRun {
    pub map: String,
    pub wave: u32,
    pub defeated: u32,
    pub hp: i32,
    pub upgrades: Upgrades,
}

/// Everything kept between sessions, in save.json: the best run on each map,
/// and the run to resume, if any.
#[derive(Default, Serialize, Deserialize)]
pub struct Save {
    #[serde(default)]
    highscores: BTreeMap<String, Score>,
    #[serde(default)]
    pub run: Option<SavedRun>,
}

impl Save {
    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn store(&self) {
        let (Some(path), Ok(json)) = (path(), serde_json::to_string_pretty(self)) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, json);
    }

    pub fn best(&self, map: &str) -> Option<Score> {
        self.highscores.get(map).copied()
    }

    /// Records a finished run and saves. True if it beat the map's best.
    pub fn submit(&mut self, map: &str, score: Score) -> bool {
        let record = self.best(map).is_none_or(|best| score > best);
        if record {
            self.highscores.insert(map.to_string(), score);
            self.store();
        }
        record
    }
}

/// The app's private files folder on Android (package name from Cargo.toml).
#[cfg(target_os = "android")]
fn path() -> Option<PathBuf> {
    Some(PathBuf::from("/data/data/com.dixieit.bibisurvivor/files/save.json"))
}

/// %APPDATA%/bibi-survivor on Windows, ~/.local/share/bibi-survivor elsewhere.
#[cfg(not(target_os = "android"))]
fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("bibi-survivor").join("save.json"))
}
