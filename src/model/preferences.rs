//! Paths, persistence, per-theme preferences.
use super::Plan;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub plan: Plan,
    pub demo: bool,
    pub skin: String,
    pub pos: Option<(i32, i32)>,
    pub pinned: bool,
    pub mini: bool,
    pub private: bool,
    pub reduced: bool,
    pub chime: bool,
    pub detail: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub bonus_chances: BTreeMap<String, f64>,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            plan: Plan::default(),
            demo: true,
            skin: "cat".into(),
            pos: None,
            pinned: false,
            mini: false,
            private: false,
            reduced: false,
            chime: false,
            detail: false,
            bonus_chances: BTreeMap::new(),
        }
    }
}

pub fn appearances() -> PathBuf {
    path().with_file_name("appearances")
}

#[cfg(test)]
fn path() -> PathBuf {
    crate::workflows::settings_path()
}

#[cfg(not(test))]
fn path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let dir = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
    };
    dir.join("earned-today-beta").join("settings.json")
}

impl Prefs {
    pub fn bonus_chance(&self, theme_id: &str) -> f64 {
        self.bonus_chances
            .get(theme_id)
            .copied()
            .filter(|p| p.is_finite())
            .unwrap_or(0.1)
            .clamp(0., 1.)
    }
    pub fn set_bonus_chance(&mut self, theme_id: &str, value: f64) {
        if value.is_finite() {
            self.bonus_chances
                .insert(theme_id.to_owned(), value.clamp(0., 1.));
        }
    }

    pub fn load() -> Self {
        if let Ok(data) = fs::read(path()) {
            if let Ok(p) = serde_json::from_slice::<Self>(&data) {
                if p.plan.validate().is_ok() {
                    return p;
                }
            }
        }
        Self::default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        let file = path();
        fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        let mut opts = fs::OpenOptions::new();
        opts.create(true).truncate(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(&serde_json::to_vec(self)?)?;
        drop(f);
        fs::rename(tmp, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bonus_chances_are_per_theme_and_compatible_with_old_preferences() {
        let mut prefs: Prefs = serde_json::from_str(r#"{"skin":"cat"}"#).unwrap();
        assert_eq!(prefs.bonus_chance("example.first"), 0.1);
        prefs.set_bonus_chance("example.first", 0.23);
        prefs.set_bonus_chance("example.second", 1.7);
        prefs.set_bonus_chance("demo.forest", -1.);
        let json = serde_json::to_string(&prefs).unwrap();
        let restored: Prefs = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.bonus_chance("example.first"), 0.23);
        assert_eq!(restored.bonus_chance("example.second"), 1.);
        assert_eq!(restored.bonus_chance("demo.forest"), 0.);
        assert_eq!(restored.bonus_chance("other"), 0.1);
        assert_eq!(restored.skin, prefs.skin);
        assert_eq!(restored.plan, prefs.plan);
    }
}
