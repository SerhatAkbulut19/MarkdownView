# MD Viewer

Windows için sade ve reklamsız bir Markdown görüntüleyici. Yalnızca gösterir, dosyayı değiştirmez. Rust ve Tauri ile yazılmıştır.

![MD Viewer ekran görüntüsü](docs/screenshot.png)

## Özellikler

- Visual Studio tarzı pencere çerçevesi, başlık çubuğundan değişen koyu ve açık tema
- Sayfa düzeni seçimi: Dar, 4:3, 16:9 ve Tam
- Tablolar, görev listeleri, dipnotlar, GitHub uyarı kutuları ve yerel resimler
- C#, SQL, PowerShell, TypeScript, Rust ve daha birçok dil için kod renklendirme
- Dosya başka bir programda değişirse pencereye dönünce otomatik yenileme
- Belgeler arası `.md` bağlantılarını aynı pencerede açma
- UTF-8, UTF-16 ve Türkçe Windows (1254) kodlamalarını tanıma
- Belgedeki script'leri çalıştırmama

Mermaid diyagramları desteklenmez, kod olarak gösterilir.

## Kurulum

`MD Viewer_<sürüm>_x64-setup.exe` programı `C:\Program Files\MD Viewer` klasörüne kurar ve yönetici izni ister. Kurulum, programın `.md` dosyalarının varsayılan görüntüleyicisi olup olmayacağını sorar. **Evet** derseniz Windows'un **Varsayılan uygulamalar** sayfası açılır; son seçimi orada siz yaparsınız.

## Kullanım

Dosyayı pencereye sürükleyin, `Ctrl+O` ile seçin ya da komut satırından verin:

```powershell
& ".\MD Viewer.exe" "README.md"
```

Varsayılan görüntüleyiciyi sonradan değiştirmek için ayarlar panelindeki **Varsayılan görüntüleyici yap…** düğmesini kullanın.

| Kısayol | İşlev |
|---|---|
| `Ctrl+O` | Dosya aç |
| `F5` | Yenile |
| `Alt+Sol` | Önceki belgeye dön |
| `Ctrl+F` | Belgede ara |
| `Ctrl` + `+` / `-` | Yakınlaştır / uzaklaştır |
| Sağ tık | Kopyala, dosya aç, yenile |

Tema ve sayfa düzeni, exe'nin yanındaki `Settings\settings.json` dosyasında saklanır. Kurulum, yalnız `Settings` klasörüne yazma izni verir.

## Derleme

Gerekenler: [Rust](https://rustup.rs), Visual Studio C++ derleme araçları ve WebView2 (Windows 11'de hazır gelir).

```powershell
cd src-tauri
cargo test
cargo build --release
```

Çıktı: `src-tauri\target\release\markdown-view.exe`

Kurulum paketi için Node.js de gerekir. Komutu proje kök klasöründe çalıştırın:

```powershell
npx @tauri-apps/cli@2 build
```

Çıktı: `src-tauri\target\release\bundle\nsis\MD Viewer_<sürüm>_x64-setup.exe`

## Proje yapısı

| Yol | İçerik |
|---|---|
| `src-tauri/src/main.rs` | Pencere ve arayüzün çağırdığı komutlar |
| `src-tauri/src/markdown.rs` | Markdown'ı güvenli HTML'e çevirme, kod renklendirme |
| `src-tauri/src/document.rs` | Dosya okuma, kodlama ve yol çözme |
| `src-tauri/src/settings.rs` | Ayar dosyası |
| `src-tauri/installer/hooks.nsh` | Kurulum ekleri: dosya türü kaydı ve `Settings` izni |
| `ui/` | Arayüz (sade HTML, CSS ve JavaScript) |

## Kullanılan bileşenler

[Tauri](https://tauri.app), [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark), [ammonia](https://github.com/rust-ammonia/ammonia), [syntect](https://github.com/trishume/syntect), [two-face](https://github.com/CosmicHorrorDev/two-face) ve [Tabler Icons](https://tabler.io/icons) (MIT, [lisans](ui/vendor/tabler/LICENSE)).
