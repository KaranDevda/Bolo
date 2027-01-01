use serde::{Deserialize, Serialize};
use std::path::Path;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Theme {
    /// Light is the product's default look.
    #[default]
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Motion {
    #[default]
    System,
    Full,
    Reduced,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReplyLanguage {
    /// Answer in whatever the user just spoke.
    #[default]
    Match,
    English,
    Hindi,
    Hinglish,
}

/// What holding the talk key does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Mode {
    /// Words are a request.
    #[default]
    Agent,
    /// Words are text to write down. They are never treated as a request.
    Dictation,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DictationLanguage {
    #[default]
    English,
    Hindi,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Settings {
    pub theme: Theme,
    pub motion: Motion,
    pub reply_language: ReplyLanguage,
    pub mode: Mode,
    pub dictation_language: DictationLanguage,
    /// Replies are written but not spoken.
    pub mute_replies: bool,
    /// Bundle IDs the user has told it to leave alone.
    pub blocked_apps: Vec<String>,
    /// The first-run steps are finished or were skipped.
    pub welcomed: bool,
    /// Device IDs. `None` follows the system default.
    pub input_device: Option<String>,
    pub output_device: Option<String>,
}

impl Settings {
    /// Missing or unreadable settings fall back to defaults rather than blocking the app.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        // Written beside the target and renamed, so a crash cannot leave half a file.
        let draft = path.with_extension("tmp");
        std::fs::write(&draft, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(draft, path)
    }
}
