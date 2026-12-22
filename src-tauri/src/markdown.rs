//! Markdown metnini güvenli HTML'e çevirir.
//! Adımlar: ayrıştır → başlıklara id ver ve kodu renklendir → HTML üret → zararlı içeriği temizle.

use crate::document::resolve_local_path;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// Belgedeki id'lerin başına eklenir; arayüzün kendi id'leriyle çakışmayı önler.
const ID_PREFIX: &str = "md-";

/// Bundan büyük kod blokları renklendirilmez; açılış yavaşlamasın.
const MAX_HIGHLIGHT_BYTES: usize = 200_000;

const HIGHLIGHT_CLASS_STYLE: ClassStyle = ClassStyle::SpacedPrefixed { prefix: "hl-" };

/// Kod renklendirme tanımları; ilk kod bloğunda bir kez yüklenir.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// Çevrilmiş belge.
pub struct RenderedMarkdown {
    pub html: String,
    /// Belgede kullanılan yerel resimler; yalnız bunlara okuma izni verilir.
    pub local_images: Vec<PathBuf>,
}

/// Markdown metnini HTML'e çevirir. `base_folder`, göreli resim yollarının başlangıç klasörüdür.
pub fn render(text: &str, base_folder: &Path) -> RenderedMarkdown {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let parser = Parser::new_ext(text, options);
    let events = add_heading_ids(highlight_code_blocks(parser));

    let mut raw_html = String::new();
    html::push_html(&mut raw_html, events.into_iter());
    sanitize(&raw_html, base_folder)
}

/// Kod bloklarını renklendirilmiş HTML ile değiştirir.
fn highlight_code_blocks<'a>(parser: Parser<'a>) -> Vec<Event<'a>> {
    let mut events = Vec::new();
    let mut code_language: Option<String> = None;
    let mut code = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                code_language = Some(language_of(&kind));
                code.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                let language = code_language.take().unwrap_or_default();
                let code_html = highlight(&code, &language);
                let block = format!("<pre><code>{code_html}</code></pre>\n");
                events.push(Event::Html(CowStr::from(block)));
            }
            Event::Text(part) if code_language.is_some() => code.push_str(&part),
            other => events.push(other),
        }
    }
    events
}

/// Kod bloğunun dil adını verir (```` ```rust,ignore ```` → `rust`).
fn language_of(kind: &CodeBlockKind) -> String {
    match kind {
        CodeBlockKind::Fenced(info) => {
            let first_word = info.split([' ', ',']).next().unwrap_or_default();
            first_word.to_string()
        }
        CodeBlockKind::Indented => String::new(),
    }
}

/// Renklendiricinin tanımadığı yaygın dil adlarını tanıdığı ada çevirir.
fn syntax_name_of(language: &str) -> String {
    let lower_language = language.to_lowercase();
    let syntax_name = match lower_language.as_str() {
        "csharp" => "cs",
        "jsonc" | "json5" => "json",
        "shell" | "console" | "shellsession" => "bash",
        "pwsh" => "powershell",
        "razor" | "cshtml" => "html",
        "xaml" | "csproj" | "config" => "xml",
        "tsql" | "mssql" => "sql",
        other => other,
    };
    syntax_name.to_string()
}

/// Kodu renklendirir. Dil bilinmiyorsa düz metin döner.
fn highlight(code: &str, language: &str) -> String {
    if language.is_empty() || code.len() > MAX_HIGHLIGHT_BYTES {
        return escape_html(code);
    }
    let syntax_name = syntax_name_of(language);
    let Some(syntax) = SYNTAXES.find_syntax_by_token(&syntax_name) else {
        return escape_html(code);
    };
    let mut generator = ClassedHTMLGenerator::new_with_class_style(syntax, &SYNTAXES, HIGHLIGHT_CLASS_STYLE);
    for line in LinesWithEndings::from(code) {
        if generator.parse_html_for_line_which_includes_newline(line).is_err() {
            return escape_html(code);
        }
    }
    generator.finalize()
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Başlıklara GitHub'daki gibi id verir; belge içi `#baslik` bağlantıları böyle çalışır.
fn add_heading_ids(mut events: Vec<Event>) -> Vec<Event> {
    let mut used_slugs: HashMap<String, usize> = HashMap::new();
    let mut heading_start: Option<usize> = None;
    let mut heading_text = String::new();

    for index in 0..events.len() {
        let mut heading_ended = false;
        match &events[index] {
            Event::Start(Tag::Heading { .. }) => {
                heading_start = Some(index);
                heading_text.clear();
            }
            Event::Text(part) | Event::Code(part) => heading_text.push_str(part),
            Event::End(TagEnd::Heading(_)) => heading_ended = true,
            _ => {}
        }
        if !heading_ended {
            continue;
        }
        let Some(start_index) = heading_start.take() else {
            continue;
        };
        let slug = unique_slug(&heading_text, &mut used_slugs);
        if let Event::Start(Tag::Heading { id, .. }) = &mut events[start_index] {
            *id = Some(CowStr::from(slug));
        }
    }
    events
}

/// Başlık metninden id üretir; aynı başlık tekrar ederse sonuna `-1`, `-2` ekler.
fn unique_slug(heading_text: &str, used_slugs: &mut HashMap<String, usize>) -> String {
    let mut slug = String::new();
    for character in heading_text.trim().to_lowercase().chars() {
        if character == ' ' {
            slug.push('-');
        } else if character.is_alphanumeric() || character == '-' || character == '_' {
            slug.push(character);
        }
    }
    let repeat_count = used_slugs.entry(slug.clone()).or_insert(0);
    let result = if *repeat_count == 0 {
        slug
    } else {
        format!("{slug}-{repeat_count}")
    };
    *repeat_count += 1;
    result
}

/// Script gibi zararlı içeriği siler ve yerel resim yollarını uygulamanın açabileceği adrese çevirir.
fn sanitize(raw_html: &str, base_folder: &Path) -> RenderedMarkdown {
    let local_images = Arc::new(Mutex::new(Vec::new()));
    let found_images = Arc::clone(&local_images);
    let image_base_folder = base_folder.to_path_buf();

    let mut cleaner = ammonia::Builder::default();
    cleaner
        .add_generic_attributes(["class", "id", "align"])
        .id_prefix(Some(ID_PREFIX))
        .add_url_schemes(["data"])
        .add_tags(["input"])
        .add_tag_attributes("input", ["checked"])
        .set_tag_attribute_value("input", "type", "checkbox")
        .set_tag_attribute_value("input", "disabled", "")
        .add_tag_attributes("details", ["open"])
        // Tablo sütun hizası dışında hiçbir stile izin verilmez
        .add_tag_attributes("th", ["style"])
        .add_tag_attributes("td", ["style"])
        .filter_style_properties(HashSet::from(["text-align"]))
        .attribute_filter(move |element, attribute, value| {
            if element != "img" || attribute != "src" {
                return Some(Cow::Borrowed(value));
            }
            match resolve_local_path(&image_base_folder, value) {
                Some(path) => {
                    let url = asset_url(&path);
                    found_images.lock().unwrap().push(path);
                    Some(Cow::Owned(url))
                }
                None => Some(Cow::Borrowed(value)),
            }
        });
    let html = cleaner.clean(raw_html).to_string();
    let local_images = std::mem::take(&mut *local_images.lock().unwrap());
    RenderedMarkdown { html, local_images }
}

/// Yerel dosyanın Tauri asset protokolündeki adresi.
fn asset_url(path: &Path) -> String {
    let path_text = path.to_string_lossy();
    let encoded = utf8_percent_encode(&path_text, NON_ALPHANUMERIC);
    format!("http://asset.localhost/{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_html(text: &str) -> String {
        render(text, Path::new(env!("CARGO_MANIFEST_DIR"))).html
    }

    #[test]
    fn removes_scripts_and_event_handlers() {
        let html = render_html("<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n[a](javascript:alert(1))");
        assert!(!html.contains("script"));
        assert!(!html.contains("onerror"));
    }

    #[test]
    fn gives_unique_turkish_heading_ids() {
        let html = render_html("# Şu `Kod` Başlığı\n\n# Aynı\n\n# Aynı");
        assert!(html.contains("id=\"md-şu-kod-başlığı\""));
        assert!(html.contains("id=\"md-aynı\""));
        assert!(html.contains("id=\"md-aynı-1\""));
    }

    #[test]
    fn highlights_known_languages_and_escapes_unknown() {
        let languages = [
            "csharp", "cs", "rust", "sql", "powershell", "ts", "json", "xml", "toml", "yaml", "bash", "js", "jsonc",
            "shell", "pwsh", "razor", "xaml", "tsql",
        ];
        let mut plain_languages = Vec::new();
        for language in languages {
            let html = render_html(&format!("```{language}\nvar x = 1;\n```"));
            if !html.contains("class=\"hl-") {
                plain_languages.push(language);
            }
        }
        assert!(plain_languages.is_empty(), "Renklendirilmeyen diller: {plain_languages:?}");
        assert!(render_html("```yokboyle\n<b>\n```").contains("&lt;b&gt;"));
    }

    #[test]
    fn renders_tables_tasks_and_alerts() {
        let html = render_html("|a|b|\n|-|-|\n|1|2|\n\n- [x] bitti\n\n> [!NOTE]\n> not");
        assert!(html.contains("<table>"));
        assert!(html.contains("checkbox"));
        assert!(html.contains("markdown-alert-note"));
    }

    #[test]
    fn keeps_only_table_alignment_style() {
        let html = render_html("|a|\n|-:|\n|1|\n\n<table><tr><td style=\"position:fixed\">x</td></tr></table>");
        assert!(html.contains("text-align"));
        assert!(!html.contains("position"));
    }

    #[test]
    fn maps_only_existing_local_images() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rendered = render("![a](app-icon.svg) ![b](yok.png) ![c](https://x.com/a.png)", folder);
        assert_eq!(rendered.local_images, vec![folder.join("app-icon.svg")]);
        assert!(rendered.html.contains("http://asset.localhost/"));
        assert!(rendered.html.contains("https://x.com/a.png"));
    }
}
