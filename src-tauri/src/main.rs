// Release derlemede arkada konsol penceresi açılmasın
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod document;
mod markdown;
mod settings;

use serde::Serialize;
use settings::{Settings, Theme};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const APP_NAME: &str = "MD Viewer";

/// Windows Ayarlar'da bu uygulamanın varsayılan dosya türleri sayfası.
const DEFAULT_APPS_URL: &str = "ms-settings:defaultapps?registeredAppMachine=MD%20Viewer";

/// Arayüze gönderilen, gösterime hazır belge.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenedDocument {
    path: String,
    title: String,
    html: String,
    modified: u64,
}

/// Dosyayı okuyup HTML'e çevirir ve pencere başlığını günceller.
#[tauri::command]
async fn open_document(window: WebviewWindow, path: String) -> Result<OpenedDocument, String> {
    let file_path = std::path::absolute(&path).map_err(|error| error.to_string())?;
    if !document::is_markdown(&file_path) {
        return Err("Yalnızca Markdown dosyaları açılabilir (.md, .markdown, .txt).".to_string());
    }
    let modified = modified_time(&file_path);
    let text = document::read_text(&file_path)?;
    let base_folder = file_path.parent().unwrap_or(Path::new(""));
    let rendered = markdown::render(&text, base_folder);

    let asset_scope = window.asset_protocol_scope();
    for image in &rendered.local_images {
        asset_scope.allow_file(image).map_err(|error| error.to_string())?;
    }

    let file_name = file_path.file_name().unwrap_or_default().to_string_lossy();
    let title = format!("{APP_NAME} - {file_name}");
    window.set_title(&title).map_err(|error| error.to_string())?;

    Ok(OpenedDocument {
        path: file_path.display().to_string(),
        title,
        html: rendered.html,
        modified,
    })
}

/// Dosyanın son değişme zamanı (ms). Dosya yoksa 0 döner.
#[tauri::command]
async fn document_modified(path: String) -> u64 {
    modified_time(Path::new(&path))
}

fn modified_time(path: &Path) -> u64 {
    let Ok(metadata) = std::fs::metadata(path) else {
        return 0;
    };
    let Ok(modified) = metadata.modified() else {
        return 0;
    };
    let elapsed = modified.duration_since(UNIX_EPOCH).unwrap_or_default();
    elapsed.as_millis() as u64
}

/// Uygulamaya komut satırından verilen dosya (Explorer'da çift tıklama böyle gelir).
#[tauri::command]
fn startup_file() -> Option<String> {
    std::env::args().nth(1)
}

/// Dosya seçme penceresini açar. Vazgeçilirse `None` döner.
#[tauri::command]
async fn pick_file(window: WebviewWindow) -> Option<String> {
    let dialog = window.dialog().file().set_parent(&window).add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"]);
    let selected = dialog.blocking_pick_file()?;
    Some(selected.to_string())
}

/// Belgedeki göreli bağlantıyı dosya yoluna çevirir. Dosya yoksa `None` döner.
#[tauri::command]
async fn resolve_link(document_path: String, link: String) -> Option<String> {
    let document_path = PathBuf::from(document_path);
    let base_folder = document_path.parent()?;
    let target = document::resolve_local_path(base_folder, &link)?;
    Some(target.display().to_string())
}

/// Web ve e-posta bağlantılarını varsayılan uygulamada açar.
#[tauri::command]
async fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    let lower_url = url.to_lowercase();
    let is_web = lower_url.starts_with("https://") || lower_url.starts_with("http://");
    let is_mail = lower_url.starts_with("mailto:");
    if !is_web && !is_mail {
        return Err("Bu bağlantı türü açılamaz.".to_string());
    }
    app.opener().open_url(url, None::<&str>).map_err(|error| error.to_string())
}

/// Ayarlar ekranındaki seçimleri kaydeder.
#[tauri::command]
async fn save_settings(settings: Settings) -> Result<(), String> {
    settings::save(&settings)
}

/// Windows'un Varsayılan uygulamalar sayfasını açar.
#[tauri::command]
async fn open_default_apps(app: AppHandle) -> Result<(), String> {
    app.opener().open_url(DEFAULT_APPS_URL, None::<&str>).map_err(|error| error.to_string())
}

/// Pencereyi kayıtlı ayarlarla oluşturur. Gizli açılır; arayüz hazır olunca `show_window` gösterir.
fn create_window(app: &tauri::App) -> tauri::Result<()> {
    let settings = settings::load();
    let background = match settings.theme {
        Theme::Dark => Color(31, 31, 31, 255),
        Theme::Light => Color(255, 255, 255, 255),
    };
    let settings_json = serde_json::to_string(&settings)?;
    let settings_script = format!("window.INITIAL_SETTINGS = {settings_json};");

    WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title(APP_NAME)
        .inner_size(1000.0, 760.0)
        .min_inner_size(420.0, 300.0)
        .center()
        .resizable(true)
        .decorations(false)
        .visible(false)
        .background_color(background)
        .zoom_hotkeys_enabled(true)
        .initialization_script(settings_script)
        .build()?;
    Ok(())
}

/// İlk çizim bitince pencereyi gösterir; açılışta boş ekran görünmez.
#[tauri::command]
fn show_window(window: WebviewWindow) -> Result<(), String> {
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            open_document,
            document_modified,
            startup_file,
            pick_file,
            resolve_link,
            open_external,
            save_settings,
            open_default_apps,
            show_window
        ])
        .setup(|app| {
            create_window(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Uygulama başlatılamadı");
}
