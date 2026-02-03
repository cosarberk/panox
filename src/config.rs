use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub appearance: AppearanceConfig,
    pub about: AboutConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub language: String,           // "tr", "en", "system"
    pub max_history: usize,         // Maksimum geçmiş sayısı
    pub save_images: bool,          // Resimleri kaydet
    pub autostart: bool,            // Otomatik başlat
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub theme: String,              // "system", "dark", "light", "custom"
    pub position: String,           // "bottom", "top", "left", "right"
    pub custom_css: Option<String>, // Özel CSS dosyası yolu
    pub opacity: f64,               // Pencere şeffaflığı (0.0 - 1.0)
    pub corner_radius: u32,         // Köşe yuvarlaklığı
    pub card_width: u32,            // Kart genişliği
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AboutConfig {
    pub author: String,
    pub version: String,
    pub website: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                language: "system".to_string(),
                max_history: 100,
                save_images: true,
                autostart: false,
            },
            appearance: AppearanceConfig {
                theme: "system".to_string(),
                position: "bottom".to_string(),
                custom_css: None,
                opacity: 0.92,
                corner_radius: 16,
                card_width: 200,
            },
            about: AboutConfig {
                author: "Berk Coşar".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                website: "https://github.com/berkcosar/panox".to_string(),
            },
        }
    }
}

impl Config {
    /// Config klasörünün yolu (~/.panox/)
    pub fn dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".panox")
    }

    /// Config dosyasının yolu (~/.panox/config.toml)
    pub fn path() -> PathBuf {
        Self::dir().join("config.toml")
    }

    /// Özel tema dosyasının yolu (~/.panox/themes/)
    pub fn themes_dir() -> PathBuf {
        Self::dir().join("themes")
    }

    /// Config'i yükle
    pub fn load() -> Self {
        let path = Self::path();

        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(config) = toml::from_str(&content) {
                    return config;
                }
            }
        }

        // Varsayılan config oluştur ve kaydet
        let config = Self::default();
        config.save();
        config
    }

    /// Config'i kaydet
    pub fn save(&self) {
        let dir = Self::dir();
        fs::create_dir_all(&dir).ok();
        fs::create_dir_all(Self::themes_dir()).ok();

        let path = Self::path();
        if let Ok(content) = toml::to_string_pretty(self) {
            let _ = fs::write(path, content);
        }
    }

    /// Dil kodunu al (system ise sistem dilini döndür)
    pub fn get_language(&self) -> String {
        if self.general.language == "system" {
            std::env::var("LANG")
                .unwrap_or_else(|_| "en_US".to_string())
                .split('.')
                .next()
                .unwrap_or("en_US")
                .to_string()
        } else {
            self.general.language.clone()
        }
    }
}
