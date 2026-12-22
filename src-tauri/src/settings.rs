//! Ayarlar exe'nin yanındaki `Settings/settings.json` dosyasında tutulur (taşınabilir kullanım).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Uygulamanın renk teması.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// Belgenin ekrandaki sayfa düzeni.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Layout {
    #[serde(rename = "narrow")]
    Narrow,
    #[serde(rename = "4:3")]
    Standard,
    #[default]
    #[serde(rename = "16:9")]
    Wide,
    #[serde(rename = "full")]
    Full,
}

/// Kullanıcı ayarları.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub layout: Layout,
}

/// Ayar dosyasının tam yolunu verir.
fn settings_path() -> Result<PathBuf, String> {
    let exe_path = std::env::current_exe().map_err(|error| format!("Exe yolu alınamadı: {error}"))?;
    let exe_folder = exe_path.parent().ok_or("Exe klasörü bulunamadı")?;
    Ok(exe_folder.join("Settings").join("settings.json"))
}

/// Ayarları okur. Dosya yoksa ya da bozuksa varsayılan ayarlar döner.
pub fn load() -> Settings {
    let Ok(path) = settings_path() else {
        return Settings::default();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return Settings::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

/// Ayarları dosyaya yazar; klasör yoksa oluşturur.
pub fn save(settings: &Settings) -> Result<(), String> {
    let path = settings_path()?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|error| format!("Ayar klasörü oluşturulamadı: {error}"))?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| format!("Ayarlar kaydedilemedi: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_file_gets_default_layout() {
        let settings: Settings = serde_json::from_str("{\"theme\":\"light\"}").unwrap();
        assert_eq!(settings, Settings { theme: Theme::Light, layout: Layout::Wide });
    }

    #[test]
    fn layout_is_written_as_ratio() {
        let settings = Settings { theme: Theme::Dark, layout: Layout::Standard };
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(text, "{\"theme\":\"dark\",\"layout\":\"4:3\"}");
    }
}
