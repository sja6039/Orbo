//! The settings file. Programs are stored by ID, never as a command.

use std::collections::{BTreeMap, HashSet};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::backend::{Program, Volume};
use crate::look::Look;

/// Six is the most that fits on the 800 x 480 screen, for programs and for moons.
pub const MAX_SHOWN: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub look: Look,
    pub apps: Vec<Program>,
    pub names: BTreeMap<String, String>,
    pub hidden: Vec<String>,
}

fn short(v: &Value, max: usize) -> Option<String> {
    let text: String = v.as_str()?.trim().chars().take(max).collect();
    (!text.is_empty()).then_some(text)
}

impl Settings {
    pub fn to_json(&self) -> Value {
        json!({
            "look": self.look.to_json(),
            "apps": self.apps.iter().map(|a| json!({"id": a.id, "name": a.name})).collect::<Vec<_>>(),
            "names": self.names,
            "hidden": self.hidden,
        })
    }

    /// Drops anything Orbo doesn't recognize.
    pub fn from_json(v: &Value) -> Self {
        let mut seen = HashSet::new();
        let apps = v["apps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let id = short(&a["id"], 500)?;
                let name = short(&a["name"], 40).unwrap_or_else(|| "Program".to_owned());
                seen.insert(id.clone()).then_some(Program { id, name })
            })
            .take(MAX_SHOWN)
            .collect();
        let names = v["names"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(id, name)| Some((id.clone(), short(name, 20)?)))
            .take(200)
            .collect();
        let hidden =
            v["hidden"].as_array().into_iter().flatten().filter_map(|id| short(id, 120)).take(200).collect();
        Self { look: Look::from_json(&v["look"]), apps, names, hidden }
    }

    /// The moons to show: renamed, without the hidden ones.
    pub fn shown(&self, volumes: &[Volume]) -> Vec<Volume> {
        volumes
            .iter()
            .filter(|v| v.id == crate::backend::MASTER || !self.hidden.contains(&v.id))
            .map(|v| Volume { name: self.names.get(&v.id).unwrap_or(&v.name).clone(), ..v.clone() })
            .take(MAX_SHOWN)
            .collect()
    }
}

pub fn default_path() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Orbo").join("config.json"))
    } else {
        std::env::home_dir().map(|d| d.join(".config").join("orbo").join("config.json"))
    }
}

/// Returns the settings, and a message when the file couldn't be used.
/// A damaged file is renamed so the next save can't destroy it.
pub fn load(path: &Path) -> (Settings, Option<String>) {
    let parsed = std::fs::read_to_string(path)
        .and_then(|text| serde_json::from_str::<Value>(&text).map_err(std::io::Error::from));
    match parsed {
        Ok(v) => (Settings::from_json(&v), None),
        Err(e) if e.kind() == ErrorKind::NotFound => (Settings::default(), None),
        Err(e) => {
            let kept = path.with_extension("broken.json");
            let outcome = match std::fs::rename(path, &kept) {
                Ok(()) => format!("It was kept as {}.", kept.display()),
                Err(e) => format!("It could not be renamed: {e}."),
            };
            let message = format!("Could not read {}: {e}. {outcome}", path.display());
            (Settings::default(), Some(message))
        }
    }
}

/// Writes to a temporary file first, so a crash can't leave half a file.
pub fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(format!("{:#}", settings.to_json()).as_bytes())?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn volume(id: &str, name: &str) -> Volume {
        Volume { id: id.into(), name: name.into(), level: 50 }
    }

    #[test]
    fn reads_a_file_saved_by_version_0_1() {
        let v = json!({
            "look": {"planet": {"type": "gas", "seed": 7}, "layout": "simple", "buttons": ["mute", "pc", "music", "volume"]},
            "apps": [{"id": "steam", "name": "Steam"}, {"id": "steam", "name": "Again"}, {"name": "No ID"}],
            "names": {"game.exe": "WoW"},
            "hidden": ["discord.exe"]
        });
        let s = Settings::from_json(&v);
        assert_eq!(s.look.planet.seed, 7);
        assert!(!s.look.dashboard);
        assert_eq!(s.apps.len(), 1);
        assert_eq!(Settings::from_json(&s.to_json()), s);
    }

    #[test]
    fn junk_becomes_defaults() {
        for v in [
            json!(null),
            json!([]),
            json!({"apps": 3, "names": [], "hidden": {}, "look": {"planet": 1, "buttons": [1, 2]}}),
        ] {
            assert_eq!(Settings::from_json(&v), Settings::default());
        }
    }

    #[test]
    fn renames_and_hides_but_never_hides_the_whole_pc() {
        let s = Settings {
            names: [("game.exe".to_owned(), "WoW".to_owned())].into(),
            hidden: vec!["discord.exe".into(), "master".into()],
            ..Settings::default()
        };
        let all =
            [volume("master", "Everything"), volume("game.exe", "Game"), volume("discord.exe", "Discord")];
        let names: Vec<_> = s.shown(&all).into_iter().map(|v| v.name).collect();
        assert_eq!(names, ["Everything", "WoW"]);
    }

    #[test]
    fn saves_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new").join("config.json");
        let mut s = Settings::default();
        s.look.planet.seed = 321;
        save(&path, &s).unwrap();
        save(&path, &s).unwrap();
        assert_eq!(load(&path), (s, None));
    }

    #[test]
    fn a_damaged_file_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, "{oops").unwrap();
        let (s, problem) = load(&path);
        assert_eq!(s, Settings::default());
        assert!(problem.is_some());
        assert_eq!(std::fs::read_to_string(dir.path().join("config.broken.json")).unwrap(), "{oops");
    }
}
