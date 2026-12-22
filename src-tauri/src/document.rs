//! Dosya işleri: metni doğru kodlamayla okuma ve belge içindeki yerel yolları çözme.

use encoding_rs::{Encoding, WINDOWS_1254};
use percent_encoding::percent_decode_str;
use std::path::{Path, PathBuf};

const MARKDOWN_EXTENSIONS: [&str; 5] = ["md", "markdown", "mdown", "mkd", "txt"];

/// Dosyayı okuyup metne çevirir.
pub fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("Dosya okunamadı: {error}"))?;
    Ok(decode_text(&bytes))
}

/// Önce BOM'a, sonra UTF-8'e bakar; ikisi de değilse Türkçe Windows kodlamasını (1254) kullanır.
fn decode_text(bytes: &[u8]) -> String {
    if let Some((encoding, _)) = Encoding::for_bom(bytes) {
        let (text, _, _) = encoding.decode(bytes);
        return text.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (text, _, _) = WINDOWS_1254.decode(bytes);
            text.into_owned()
        }
    }
}

/// Dosya uzantısı görüntülenebilir bir metin/Markdown uzantısı mı?
pub fn is_markdown(path: &Path) -> bool {
    let Some(extension) = path.extension() else {
        return false;
    };
    let extension = extension.to_string_lossy().to_lowercase();
    MARKDOWN_EXTENSIONS.contains(&extension.as_str())
}

/// Belgedeki göreli bir bağlantıyı (ör. `docs/a%20b.md#bolum`) var olan bir dosyanın yoluna çevirir.
/// Ağ yolları (`\\sunucu\...`) kabul edilmez: belge açılınca Windows kimlik bilgisi dışarı gidebilir.
pub fn resolve_local_path(base_folder: &Path, link: &str) -> Option<PathBuf> {
    let link_end = link.find(['#', '?']).unwrap_or(link.len());
    let decoded = percent_decode_str(&link[..link_end]).decode_utf8().ok()?;
    let native_link = decoded.replace('/', "\\");
    if native_link.is_empty() || native_link.starts_with("\\\\") {
        return None;
    }
    let path = base_folder.join(native_link);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_bom_utf16_and_turkish_ansi() {
        assert_eq!(decode_text("şğı".as_bytes()), "şğı");
        assert_eq!(decode_text(b"\xEF\xBB\xBFabc"), "abc");
        assert_eq!(decode_text(b"\xFF\xFEa\x00\x5F\x01"), "aş");
        assert_eq!(decode_text(b"\xFE\xF0\xFD"), "şğı");
    }

    #[test]
    fn resolves_relative_links_and_rejects_network_paths() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(resolve_local_path(folder, "src/main.rs#x"), Some(folder.join("src\\main.rs")));
        assert_eq!(resolve_local_path(folder, "src/m%61in.rs"), Some(folder.join("src\\main.rs")));
        assert_eq!(resolve_local_path(folder, "yok.md"), None);
        assert_eq!(resolve_local_path(folder, "//localhost/c$/Windows/win.ini"), None);
        assert_eq!(resolve_local_path(folder, "%5C%5Clocalhost/c$/Windows/win.ini"), None);
    }

    #[test]
    fn recognizes_markdown_extensions() {
        assert!(is_markdown(Path::new("README.MD")));
        assert!(!is_markdown(Path::new("setup.exe")));
    }
}
