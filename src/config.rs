use std::fs;
use std::io::Write;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ColorMode {
    pub fn to_theme_preference(self) -> eframe::egui::ThemePreference {
        match self {
            Self::Dark => eframe::egui::ThemePreference::Dark,
            Self::Light => eframe::egui::ThemePreference::Light,
            Self::System => eframe::egui::ThemePreference::System,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub paths: Vec<String>,
    pub api_endpoint: String,
    pub api_key: String,
    pub color_mode: ColorMode,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            paths: vec!["/".to_owned()],
            api_endpoint: "https://api.example.com/v1".to_owned(),
            api_key: String::new(),
            color_mode: ColorMode::Dark,
        }
    }
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".checkdisk").join("config.toml"))
    }

    /// Loads the configuration file. Returns defaults plus an error message on failure.
    pub fn load() -> (Self, Option<String>) {
        let Some(path) = Self::path() else {
            return (Self::default(), None);
        };

        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(error) => {
                return (
                    Self::default(),
                    Some(format!("Failed to read {}: {error}", path.display())),
                );
            }
        };

        match toml::from_str(&contents) {
            Ok(config) => (config, None),
            Err(error) => (
                Self::default(),
                Some(format!("Failed to parse {}: {error}", path.display())),
            ),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| "Cannot determine home directory".to_owned())?;
        let dir = path
            .parent()
            .ok_or_else(|| "Invalid config file path".to_owned())?;

        fs::create_dir_all(dir)
            .map_err(|error| format!("Failed to create {}: {error}", dir.display()))?;

        let contents = toml::to_string(self)
            .map_err(|error| format!("Failed to serialize config: {error}"))?;

        let temp_path = path.with_extension("toml.tmp");
        write_private_file(&temp_path, contents.as_bytes())
            .map_err(|error| format!("Failed to write {}: {error}", temp_path.display()))?;

        fs::rename(&temp_path, &path)
            .map_err(|error| format!("Failed to save {}: {error}", path.display()))?;
        Ok(())
    }
}

fn write_private_file(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(contents)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_use_root_and_dark_mode() {
        let config = Config::default();
        assert_eq!(config.paths, vec!["/".to_owned()]);
        assert_eq!(config.color_mode, ColorMode::Dark);
        assert_eq!(config.api_key, "");
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let config: Config = toml::from_str("api_key = \"secret\"\n").unwrap();
        assert_eq!(config.api_key, "secret");
        assert_eq!(config.paths, vec!["/".to_owned()]);
        assert_eq!(config.color_mode, ColorMode::Dark);
    }

    #[test]
    fn serializes_expected_fields() {
        let config = Config {
            paths: vec!["/Users".to_owned()],
            api_endpoint: "https://api.test/v1".to_owned(),
            api_key: "key".to_owned(),
            color_mode: ColorMode::Light,
        };
        let text = toml::to_string(&config).unwrap();
        assert!(text.contains("paths = [\"/Users\"]"));
        assert!(text.contains("api_endpoint = \"https://api.test/v1\""));
        assert!(text.contains("api_key = \"key\""));
        assert!(text.contains("color_mode = \"light\""));
    }
}
