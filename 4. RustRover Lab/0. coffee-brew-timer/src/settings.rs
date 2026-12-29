use crate::recipe::Recipe;
use std::path::PathBuf;
use std::{fs, io};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub recipe: Recipe,
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            recipe: Recipe::default(),
            sound: true,
        }
    }
}

pub struct Store {
    file: Option<PathBuf>,
}

impl Store {
    pub fn user() -> Self {
        Self {
            file: dirs::config_dir().map(|dir| dir.join("coffee-brew-timer/settings.json")),
        }
    }

    pub fn load(&self) -> Settings {
        let saved: Option<Settings> = self
            .file
            .as_ref()
            .and_then(|file| fs::read(file).ok())
            .and_then(|json| serde_json::from_slice(&json).ok());
        let mut settings = saved.unwrap_or_default();
        if !settings.recipe.is_brewable() {
            settings.recipe = Recipe::default();
        }
        settings
    }

    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        // Write alongside and swap it in, so the old file survives a crash mid-write
        let temp = file.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(settings)?)?;
        fs::rename(temp, file)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::recipe::{Grind, Pour};
    use std::path::Path;

    /// A settings folder that is deleted when the test ends
    pub struct TempStore(PathBuf);

    impl TempStore {
        pub fn new(name: &str) -> Self {
            let id = std::process::id();
            Self(std::env::temp_dir().join(format!("coffee-brew-timer-test-{id}-{name}")))
        }

        pub fn store(&self) -> Store {
            Store {
                file: Some(self.file()),
            }
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }
    }

    impl Drop for TempStore {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    impl Store {
        pub fn none() -> Self {
            Self { file: None }
        }
    }

    fn write(file: &Path, json: &str) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, json).unwrap();
    }

    #[test]
    fn settings_survive_a_restart() {
        let temp = TempStore::new("restart");
        assert_eq!(temp.store().load(), Settings::default());

        let settings = Settings {
            recipe: Recipe {
                grams: 27.0,
                grind: Grind::MediumFine,
                pours: vec![Pour {
                    share: 1.0,
                    secs: 90.0,
                }],
                ..Recipe::default()
            },
            sound: false,
        };
        temp.store().save(&settings).unwrap();
        temp.store().save(&settings).unwrap();
        assert_eq!(temp.store().load(), settings);
    }

    #[test]
    fn broken_files_fall_back_to_the_default_recipe() {
        let temp = TempStore::new("broken");
        for json in ["", "{", "[]", r#"{"recipe": 3}"#] {
            write(&temp.file(), json);
            assert_eq!(temp.store().load(), Settings::default(), "{json}");
        }

        let good = serde_json::to_string(&Settings {
            sound: false,
            ..Settings::default()
        })
        .unwrap();
        for (from, to) in [
            (r#""grams":20.0"#, r#""grams":900.0"#),
            (r#""celsius":93"#, r#""celsius":930"#),
            (r#""bloom_secs":45.0"#, r#""bloom_secs":-5.0"#),
            (r#""secs":60.0"#, r#""secs":1e30"#),
            (r#""share":0.6"#, r#""share":1.6"#),
        ] {
            assert!(good.contains(from));
            write(&temp.file(), &good.replace(from, to));
            let settings = temp.store().load();
            assert_eq!(settings.recipe, Recipe::default(), "{to}");
            assert!(!settings.sound);
        }
    }
}
