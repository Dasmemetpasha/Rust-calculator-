# rus-calculator — Kurulum ve Kullanım Rehberi

> **Dil:** [English](README.md) | Türkçe

**Rus Calculator**, Rust ve **Ratatui** ile geliştirilmiş, **Monokai** renk paletli, klavye odaklı bir bilimsel terminal hesap makinesidir. `RAD`/`DEG` trigonometri, `ans` ile zincirleme hesaplama, kalıcı JSON geçmişi ve tek satırlık CLI modu sunar.

---

## Gereksinimler

- **Rust araç zinciri (`rustc` ≥ 1.85)** — `edition = "2024"` desteği için gereklidir.
- **Git** (GitHub üzerinden klonlamak için).

Sisteminizde Rust kurulu değilse [rustup](https://rustup.rs/) ile kurabilirsiniz:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
```

---

## Kurulum Adımları

### 1. Depoyu Klonlayın

```bash
git clone https://github.com/<KULLANICI_ADINIZ>/rus-calculator.git
cd rus-calculator
```

### 2. Kurulum Yöntemini Seçin

#### Yöntem A: `cargo install` ile Kurulum (Önerilen)

Uygulamayı release modunda derleyip `~/.cargo/bin/rus-calculator` konumuna kurar:

```bash
cargo install --path .
```

`~/.cargo/bin` dizininin `PATH` içinde olduğundan emin olun:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

#### Yöntem B: Release İkilisini Elle Kurulum

```bash
cargo build --release
install -Dm755 target/release/rus-calculator "$HOME/.local/bin/rus-calculator"
```

`~/.local/bin` dizini `PATH`'inizde değilse `~/.bashrc` veya `~/.zshrc` dosyanıza şu satırı ekleyin:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

#### Yöntem C: Kurmadan Doğrudan Çalıştırma

```bash
cargo run --release
```

### 3. Kurulumu Doğrulayın

```bash
rus-calculator --version
# Beklenen çıktı: rus-calculator 0.4.0-beta

rus-calculator --deg --eval "sin(30) + log10(100)"
# Beklenen çıktı: 2.5
```

### Kaldırma (Uninstall)

```bash
# Cargo ile kurduysanız:
cargo uninstall rus-calculator

# Elle kurduysanız:
rm -f "$HOME/.local/bin/rus-calculator"

# İsteğe bağlı: kayıtlı geçmiş ve açı modu tercihini silmek için:
rm -rf "${XDG_DATA_HOME:-$HOME/.local/share}/rus-calculator"
```

---

## Kullanım

### Etkileşimli TUI Modu

```bash
rus-calculator
```

İfadenizi yazıp `Enter` tuşuna basın. Uzun ifadeler giriş kutusunda otomatik yatay kaydırma yapar. Yardım penceresi için istediğiniz zaman `F1` veya `?` tuşuna basabilirsiniz.

### Tek Seferlik CLI Modu

```bash
# Varsayılan RAD modunda hesaplama
rus-calculator --eval "sqrt(16) + 2^3"
rus-calculator -e "round(tau / pi)"

# Kısa konumsal ifade
rus-calculator "0.1 + 0.2"

# Derece (DEG) modunda hesaplama
rus-calculator --deg --eval "sin(30) + cos(60)"
```

---

## Klavye Kısayolları

| Tuş | İşlev |
| :--- | :--- |
| `Enter` | İfadeyi hesapla |
| `F1` / `?` / `Ctrl+H` | Yardım ve fonksiyon referans penceresini aç/kapat |
| `F2` / `Ctrl+D` | `RAD` / `DEG` açı modunu değiştir |
| `↑` / `↓` | Geçmişte gezin (`↓` ile en alta inince yarım kalan taslağı geri yükler) |
| `←` / `→` | İmleci sola / sağa taşı |
| `Home` / `Ctrl+A` | Satır başına git |
| `End` / `Ctrl+E` | Satır sonuna git |
| `Ctrl+W` | Önceki kelimeyi / ifadeyi sil |
| `Backspace` / `Delete` | İmlecin solundaki / üzerindeki karakteri sil |
| `Ctrl+L` / `Ctrl+U` | Giriş kutusunu temizle (`ans` değerini korur) |
| `Alt+C` | Kayıtlı hesaplama geçmişini temizle |
| `Esc` | Yardım penceresi açıksa kapat, değilse çık |
| `Ctrl+C` / `Ctrl+Q` | Doğrudan çıkış yap |

---

## Desteklenen Fonksiyonlar ve Sabitler

- **Operatörler:** `+`, `-`, `*`, `/`, `^`, `%`
- **Unicode Kısayolları:** `×` (`*`), `÷` (`/`), `−` (`-`), `π` (`pi`), `τ` (`tau`)
- **Trigonometri (`RAD` / `DEG`):** `sin`, `cos`, `tan`, `asin`, `acos`, `atan`
- **Hiperbolik:** `sinh`, `cosh`, `tanh`
- **Kök, Logaritma ve Yuvarlama:** `sqrt`, `cbrt`, `abs`, `ln`, `log10`, `log2`, `exp`, `floor`, `ceil`, `round`
- **Sabitler ve Değişkenler:** `pi`, `e`, `tau`, `ans`

---

## Kalıcı Veri ve Geçmiş

Geçmiş (en fazla **500** kayıt, FIFO) ve son seçilen `angle_mode` ayarı çıkışta atomik olarak şu konuma kaydedilir:

1. `$XDG_DATA_HOME/rus-calculator/history.json`
2. `$HOME/.local/share/rus-calculator/history.json` (yedek)
3. `./history.json` (ortam değişkenleri yoksa)

---

## Geliştirici Doğrulama Komutları

```bash
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
```

Detaylı modül mimarisi için [AI_GUIDES.md](AI_GUIDES.md) dosyasına bakabilirsiniz.

---

## Lisans

Bu proje [GNU Genel Kamu Lisansı v3.0 veya sonrası](LICENSE) (`GPL-3.0-or-later`) ile lisanslanmıştır.
