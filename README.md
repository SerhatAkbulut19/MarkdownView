# MD Viewer

Windows için sade ve reklamsız bir Markdown görüntüleyici. Yalnızca gösterir, dosyayı değiştirmez. Rust ve Tauri ile yazılmıştır.

![MD Viewer ekran görüntüsü](docs/screenshot.png)

## Özellikler

- Visual Studio tarzı pencere çerçevesi, koyu ve açık tema
- Tablolar, görev listeleri, dipnotlar, GitHub uyarı kutuları ve yerel resimler
- C#, SQL, PowerShell, TypeScript, Rust ve daha birçok dil için kod renklendirme
- Dosya başka bir programda değişirse pencereye dönünce otomatik yenileme
- Belgeler arası `.md` bağlantılarını aynı pencerede açma
- UTF-8, UTF-16 ve Türkçe Windows (1254) kodlamalarını tanıma
- Belgedeki script'leri çalıştırmama

Mermaid diyagramları desteklenmez, kod olarak gösterilir.

## Kullanım

Dosyayı pencereye sürükleyin, `Ctrl+O` ile seçin ya da komut satırından verin:

```powershell
& ".\markdown-view.exe" "README.md"
```

Çift tıklamayla açmak için bir `.md` dosyasına sağ tıklayın, **Birlikte aç > Başka bir uygulama seç** adımından exe dosyasını gösterin ve **Her zaman**'ı seçin.

| Kısayol | İşlev |
|---|---|
| `Ctrl+O` | Dosya aç |
| `F5` | Yenile |
| `Alt+Sol` | Önceki belgeye dön |
| `Ctrl+F` | Belgede ara |
| `Ctrl` + `+` / `-` | Yakınlaştır / uzaklaştır |
| Sağ tık | Kopyala, dosya aç, yenile, tema seç |

Tema seçimi, exe'nin yanındaki `Settings\settings.json` dosyasında saklanır.

## Derleme

Gerekenler: [Rust](https://rustup.rs), Visual Studio C++ derleme araçları ve WebView2 (Windows 11'de hazır gelir). Node.js gerekmez.

```powershell
cd src-tauri
cargo test
cargo build --release
```

Çıktı: `src-tauri\target\release\markdown-view.exe`

## Proje yapısı

| Yol | İçerik |
|---|---|
| `src-tauri/src/main.rs` | Pencere ve arayüzün çağırdığı komutlar |
| `src-tauri/src/markdown.rs` | Markdown'ı güvenli HTML'e çevirme, kod renklendirme |
| `src-tauri/src/document.rs` | Dosya okuma, kodlama ve yol çözme |
| `src-tauri/src/settings.rs` | Ayar dosyası |
| `ui/` | Arayüz (sade HTML, CSS ve JavaScript) |

## Kullanılan bileşenler

[Tauri](https://tauri.app), [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark), [ammonia](https://github.com/rust-ammonia/ammonia), [syntect](https://github.com/trishume/syntect), [two-face](https://github.com/CosmicHorrorDev/two-face) ve [Tabler Icons](https://tabler.io/icons) (MIT, [lisans](ui/vendor/tabler/LICENSE)).
