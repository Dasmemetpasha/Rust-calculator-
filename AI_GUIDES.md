# AI Guides — Rus Calculator (`rus-calculator`)

Bu belge; yapay zeka kodlama ajanları ve insan geliştirici için projenin modüler mimari sözleşmelerini, kod/dokümantasyon kalite kapısını (**en az 8/10 puan**) ve **Milestone 2** uygulama planını tanımlar.

---

## 1. Proje Vizyonu ve Teknoloji Yığını

- **Amaç:** Rust ve Ratatui ile geliştirilen, Monokai temalı, klavye odaklı bilimsel terminal hesap makinesi.
- **Bağımlılıklar (`Cargo.toml`):**
  - `ratatui` + `crossterm`: Terminal arayüzü ve olay yakalama
  - `meval`: Bilimsel ifade ayrıştırma ve değerlendirme
  - `rust_decimal`: Ondalıklı biçimlendirme ve kayan nokta gürültüsü azaltma
  - `thiserror`: Yapılandırılmış hata enum'ları
  - `serde` + `serde_json`: JSON kalıcılık ve serileştirme

---

## 2. Modüler Mimari ve Bağımlılık Kuralları

```text
main.rs ──▶ event.rs ──▶ app.rs ──▶ calculator/ (mod.rs, parser.rs)
   │                        │
   └──▶ ui.rs (&App) ◀──────┼──▶ history.rs ◀──▶ storage.rs
```

### Modül Sözleşmeleri

| Modül | Sorumluluk | Yasaklı Bağımlılık | Temel Değişmezler (Invariants) |
| :--- | :--- | :--- | :--- |
| [lib.rs](src/lib.rs) | Kütüphane crate kökü; tüm alt modülleri dışa açar | İş mantığı içermez | `main.rs` ve `tests/` tek derlenen modül ağacını paylaşır |
| [main.rs](src/main.rs) | CLI bayrakları (`--eval`, `--help`, `--version`), terminal yaşam döngüsü (`TerminalGuard`) | İş mantığı içermez | CLI modu raw mode'a girmez; TUI çıkışında terminal kurtarılıp durum diske yazılır |
| [event.rs](src/event.rs) | Ham `crossterm` olaylarını `Action` enum'ına çevirme | `App`, `ui`, `calculator` | Yalnızca `Press \| Repeat` tuş olaylarını işler |
| [app.rs](src/app.rs) | Uygulama durumu (`show_help`, `history_cursor`, `angle_mode`) ve durum geçişleri | `ratatui`, `crossterm`, `storage` | `cursor` UTF-8 sınırında; `history_cursor` `Some(i)` ise `< entries.len()` |
| [ui.rs](src/ui.rs) | Salt okunur `&App` referansı ile Monokai TUI, `< 24x10` koruması ve `F1` yardım modalı | Durum mutasyonu yasak | Render fonksiyonu `&mut App` almaz; `TestBackend` ile doğrulanır |
| [calculator/mod.rs](src/calculator/mod.rs) | Motorun dış API'si (`evaluate`, `evaluate_with`, `CalcError`, `CalcOutput`) | TUI / dosya I/O | Dış dünya yalnızca `calculator::evaluate` ve `evaluate_with` kullanır |
| [calculator/parser.rs](src/calculator/parser.rs) | İfade normalizasyonu, `meval` değerlendirmesi (`log10`, `log2`, `cbrt`, `round`, `tau`), `Decimal` biçimlendirme | `App`, `ui` | `NaN` ve `Infinity` asla sessizce döndürülmez; `MathDomainError` üretilir |
| [history.rs](src/history.rs) | Bellek içi `HistoryEntry` koleksiyonu (en fazla `500` kayıt) | `ui`, `crossterm` | Kronolojik sırayı korur; kapasite aşımında FIFO eski kayıt silinir |
| [storage.rs](src/storage.rs) | Atomik JSON okuma/yazma (`PersistedState`: `angle_mode` + `history`) | `ui`, `calculator` | Geçici dosya + `rename` kullanır; v0.3 `History`-only dosyalarla geriye uyumludur |

---

## 3. Ajan Geliştirme Kuralları (Zorunlu)

1. **Önce İncele:** Değişiklik yapmadan önce ilgili modülleri oku; var olan kodu izinsiz ezme.
2. **Aşamalı İlerle:** Her seferinde tek bir milestone uygula; önce plan sun, onay al, sonra kodla.
3. **Öğrenme Modu:** Kullanılan Rust kavramlarını (ownership, borrowing, trait, lifetime, hata yönetimi) anlaşılır şekilde açıkla; akıllı ama okunaksız hilelerden kaçın.
4. **Doğrulama Zorunluluğu:** Her kod değişikliği sonrası `cargo check`, `cargo test` ve `cargo doc --no-deps` çalıştır; çıktısını görmeden geçti deme.
5. **Dokümantasyon Doğruluğu:** Yorumlar ve Rustdoc belgeleri gerçek kod davranışıyla birebir örtüşmelidir (yanıltıcı yorum = hata).

---

## 4. Kendi Dokümantasyon ve Kod Kalite Kapısı (10 Üzerinden Puanlama)

Her milestone veya büyük değişiklik sonunda aşağıdaki 5 kriter üzerinden **10 puan** hesaplanır. **Toplam puan 8.0 altındaysa işlem GEÇEMEZ; kod ve dokümantasyon 8.0+ seviyesine çıkana kadar düzenlenir.**

| Kriter | Ağırlık | Değerlendirme Ölçütü |
| :--- | :---: | :--- |
| 1. Modül Sınırları & Mimari Uyumu | 2.0 | Her modül tek sorumluluğa sahip mi, yasaklı bağımlılık yok mu? |
| 2. Rustdoc & Değişmez (Invariant) Doğruluğu | 2.5 | Her `pub` öğe ve modül başlığı güncel, doğru ve değişmezleri açıklıyor mu? |
| 3. Hata Yönetimi & Güvenlik | 2.0 | `unwrap`/`expect` üretim kodunda yok mu, kenar durumlar (`NaN`, UTF-8, terminal) ele alınmış mı? |
| 4. Test Kapsamı & Doğrulama | 2.0 | Birim/entegrasyon testleri anlamlı senaryoları kapsıyor ve `cargo test` + `cargo doc` uyarısız geçiyor mu? |
| 5. Öğrenme Modu Okunabilirliği | 1.5 | Fonksiyonlar kısa, sade ve Rust deyimlerini anlaşılır şekilde kullanıyor mu? |
| **Toplam / Geçme Eşiği** | **10.0** | **Minimum 8.0 / 10.0** |

---

## 5. Milestone 2 (v0.2) — Tamamlandı ✅

### Uygulanan Özellikler
- `src/lib.rs` + ince `src/main.rs` ile ikili (library + binary) crate yapısı kuruldu.
- `AngleMode` (`Rad` / `Deg`) ve `CalcContext` (`last_answer`) ile `evaluate_with` eklendi; `DEG` modunda özel açı dönüşüm closure'ları (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`) ve `ans` değişkeni bağlandı.
- `F2` / `Ctrl+D` ile `DEG`/`RAD` geçişi, başlıkta canlı mod + `ans` rozeti ve uzun ifadeler için `compute_input_viewport` yatay kaydırma eklendi.
- `tests/calculator_integration.rs` entegrasyon testleri eklendi.

---

## 6. Milestone 3 (v0.3) — Tamamlandı ✅

### Uygulanan Özellikler
- **Geçmiş Gezinme (`src/event.rs`, `src/app.rs`):** `Up` / `Down` ok tuşlarıyla geçmiş ifadeleri geri çağırma (`draft_input` korumasıyla en alta dönünce yarım kalan ifadeyi geri yükleme) ve `Alt+C` ile geçmişi temizleme.
- **Kalıcı JSON Depolama (`src/storage.rs`, `src/main.rs`):** `default_history_path()` (`$XDG_DATA_HOME/rus-calculator/history.json` veya `$HOME/.local/share/rus-calculator/history.json`), açılışta `load_history` ve çıkışta terminal geri yüklendikten sonra `save_history`.
- **Etkileşimli Geçmiş Paneli (`src/ui.rs`):** `compute_history_scroll` ile seçili geçmiş satırını `▸` işareti ve Monokai seçim arka planıyla vurgulama.
- **Oturumlar Arası Entegrasyon Testi (`tests/calculator_integration.rs`):** Geçmişin diske yazılıp yeni `App` oturumunda `Up` ile geri çağrılması doğrulandı.

---

## 7. Milestone 4 (`v0.4.0-beta`) — Tamamlandı ✅

### Uygulanan Özellikler
- **Bilimsel Genişletme (`src/calculator/parser.rs`):** `log10`, `log2`, `cbrt`, `round`, `tau` (`τ`) desteği ve taşma/tanım kümesi testleri.
- **Sınırlı Geçmiş ve Atomik Kalıcılık (`src/history.rs`, `src/storage.rs`):** `MAX_HISTORY_ENTRIES = 500` FIFO sınırı, geçici dosya + `rename` ile atomik yazma ve v0.3 geriye uyumlu `PersistedState` (`angle_mode` + `history`).
- **Beta TUI & Kısayollar (`src/event.rs`, `src/app.rs`, `src/ui.rs`):** `F1` / `?` / `Ctrl+H` yardım modalı, `Ctrl+A` / `Ctrl+E` / `Ctrl+W` düzenleme kısayolları, `< 24x10` küçük terminal koruması ve `ratatui::backend::TestBackend` arayüz testleri.
- **CLI Modu ve Paketleme (`src/main.rs`, `Cargo.toml`, `README.md`):** `--help`, `--version`, `--eval` (`--deg`/`--rad`) desteği, `0.4.0-beta` sürüm etiketi ve kullanıcı dokümantasyonu.
