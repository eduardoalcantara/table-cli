use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

use crate::domain::{
    BorderStyle, ColorConfig, LayoutConfig, SpacingConfig, TableAlignment, TableFormat,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    pub style: BorderStyle,
    pub format: TableFormat,
    pub delimiter: Option<char>,
    pub align: TableAlignment,
    pub width: String,
    pub max_col_width: Option<u16>,
    pub wrap: bool,
    pub colors: ColorConfig,
    pub spacing: SpacingConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            style: BorderStyle::default(),
            format: TableFormat::default(),
            delimiter: None,
            align: TableAlignment::default(),
            width: "auto".to_string(),
            max_col_width: None,
            wrap: false,
            colors: ColorConfig::default(),
            spacing: SpacingConfig::default(),
        }
    }
}

impl Config {
    pub fn to_layout_config(&self) -> LayoutConfig {
        LayoutConfig {
            align: self.align,
            width: self.width.clone(),
            max_col_width: self.max_col_width,
            wrap: self.wrap,
        }
    }

    pub fn config_path() -> PathBuf {
        let mut path = dirs::config_dir().unwrap_or_else(|| {
            dirs::home_dir().expect("Could not find user's Home directory.")
        });
        path.push("table-cli");
        path.push("table-cli.json");
        path
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(config) = Self::load_from_path(&path) {
                return config;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        self.save_to_path(&path)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), std::io::Error> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn load_from_path(path: &Path) -> Result<Self, std::io::Error> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        Ok(config)
    }

    pub fn reset() -> Result<Self, std::io::Error> {
        let default_config = Self::default();
        default_config.save()?;
        Ok(default_config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn config_default_values() {
        let config = Config::default();
        assert_eq!(config.style, BorderStyle::Single);
        assert_eq!(config.format, TableFormat::Auto);
        assert_eq!(config.delimiter, None);
        assert_eq!(config.align, TableAlignment::Left);
        assert_eq!(config.width, "auto");
        assert_eq!(config.max_col_width, None);
        assert!(!config.wrap);
        assert_eq!(config.spacing.margin_left, 0);
        assert_eq!(config.spacing.padding_horizontal, 1);
        assert_eq!(config.colors.frame_fg, None);
        assert!(!config.colors.no_color);
    }

    #[test]
    fn config_save_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("subfolder").join("test_config.json");

        let mut config = Config::default();
        config.style = BorderStyle::Double;
        config.align = TableAlignment::Center;
        config.width = "80%".to_string();
        config.max_col_width = Some(30);
        config.wrap = true;
        config.colors.frame_fg = Some("cyan".to_string());
        config.colors.content_fg = Some("yellow".to_string());
        config.spacing.margin_left = 4;
        config.spacing.padding_horizontal = 2;

        config.save_to_path(&path).unwrap();
        assert!(path.exists());

        let loaded = Config::load_from_path(&path).unwrap();
        assert_eq!(config, loaded);
        assert_eq!(loaded.to_layout_config().align, TableAlignment::Center);
    }

    #[test]
    fn config_path_ends_with_table_cli_json() {
        let path = Config::config_path();
        assert!(path.ends_with(Path::new("table-cli").join("table-cli.json")));
    }
}
