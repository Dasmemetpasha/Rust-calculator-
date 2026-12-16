# rus-calculator

> **Language:** English | [Türkçe (Kurulum ve Kullanım Rehberi)](README.tr.md)

A fast, keyboard-first **scientific terminal calculator** written in Rust with **Ratatui**, featuring a **Monokai** color palette, `RAD`/`DEG` trigonometry, chained `ans` evaluations, persistent JSON history, and a one-shot CLI mode.

```text
┌ rus-calculator v0.4.0-beta │ DEG │ ans = 1 ─────────────────────────────────┐
└─────────────────────────────────────────────────────────────────────────────┘
┌ Expression ─────────────────────────────────────────────────────────────────┐
│ > sin(30) + log10(100)                                                      │
└─────────────────────────────────────────────────────────────────────────────┘
┌ Result ─────────────────────────────────────────────────────────────────────┐
│ = 2.5                                                                       │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
┌ History (2) ───────────────────────────┬ Scientific Reference ──────────────┐
│ ▸ sin(30) + log10(100) = 2.5           │ Ops:   + - * / ^ %                 │
│   sin(90) = 1                          │ Trig:  sin cos tan asin acos atan  │
│                                        │ Hyp:   sinh cosh tanh              │
│                                        │ Math:  sqrt cbrt abs ln log10 ...  │
│                                        │ Vars:  ans  pi  e  tau             │
└────────────────────────────────────────┴────────────────────────────────────┘
Enter: Eval  ↑/↓: Hist  F2/Ctrl+D: DEG/RAD  F1/?: Help  Esc: Quit
```

---

## Table of Contents

- [Features](#features)
- [Installation Guide](#installation-guide)
- [Usage](#usage)
- [Keyboard Shortcuts](#keyboard-shortcuts)
- [Supported Functions & Constants](#supported-functions--constants)
- [Data Persistence](#data-persistence)
- [Architecture & Development](#architecture--development)
- [License](#license)

---

## Features

- **Monokai Terminal UI:** High-contrast developer-oriented palette (`#272822` base, `#1E1F1C` surfaces) with responsive layout:
  - Wide terminals (`>= 72` cols): side-by-side History + Scientific Reference.
  - Narrow terminals: compact single-pane History view.
  - Tiny terminals (`< 24x10`): safe fallback notice without layout panics.
- **Scientific Engine:** Powered by `meval` with `rust_decimal` formatting to eliminate binary float artifacts (e.g., `0.1 + 0.2 = 0.3`).
- **`RAD` / `DEG` Angle Modes:** Switch dynamically with `F2` or `Ctrl+D`; exact handling for critical degree angles (`sin(90) = 1`, `cos(90) = 0`, `tan(90)` → domain error).
- **Chained Calculations (`ans`):** Reuse the last successful value in subsequent expressions even after clearing the input box.
- **Interactive History & Persistence:** Browse past expressions with `↑` / `↓` (your unsubmitted draft is preserved), clear with `Alt+C`, and auto-save up to 500 entries + preferred angle mode atomically.
- **Built-in Help Modal:** Press `F1`, `?`, or `Ctrl+H` anytime inside the TUI.
- **CLI Mode:** Evaluate expressions directly from shell scripts with `--eval`, `--deg`, and `--rad`.

---

## Installation Guide

### Prerequisites

- **Rust toolchain (`rustc` ≥ 1.85)** — required for Rust `edition = "2024"`.
- **Git** (if cloning from GitHub).

If you do not have Rust installed yet, install it via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
```

### 1. Clone the Repository

```bash
git clone https://github.com/<USERNAME>/rus-calculator.git
cd rus-calculator
```

### 2. Install Options

#### Option A: Install with Cargo (Recommended)

Compiles the release binary and installs it into `~/.cargo/bin/rus-calculator`:

```bash
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

#### Option B: Build Release Binary Manually

```bash
cargo build --release
install -Dm755 target/release/rus-calculator "$HOME/.local/bin/rus-calculator"
```

If `~/.local/bin` is not in your `PATH`, add this line to `~/.bashrc` or `~/.zshrc`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

#### Option C: Run Without Installing

```bash
cargo run --release
```

### 3. Verify Installation

```bash
rus-calculator --version
# Expected output: rus-calculator 0.4.0-beta

rus-calculator --deg --eval "sin(30) + log10(100)"
# Expected output: 2.5
```

### Uninstall

```bash
# If installed via Cargo:
cargo uninstall rus-calculator

# If installed manually:
rm -f "$HOME/.local/bin/rus-calculator"

# Optional: remove saved history and angle-mode preferences:
rm -rf "${XDG_DATA_HOME:-$HOME/.local/share}/rus-calculator"
```

---

## Usage

### Interactive TUI

```bash
rus-calculator
```

Type any expression and press `Enter`. Long expressions scroll horizontally while keeping the cursor visible.

### One-Shot CLI Mode

```bash
# Standard evaluation (RAD by default)
rus-calculator --eval "sqrt(16) + 2^3"
rus-calculator -e "round(tau / pi)"

# Positional expression shorthand
rus-calculator "0.1 + 0.2"

# Degree mode evaluation
rus-calculator --deg --eval "sin(30) + cos(60)"
```

#### CLI Options & Exit Codes

| Flag | Description |
| :--- | :--- |
| `-e, --eval <EXPR>` | Evaluate `<EXPR>` and print the result to stdout |
| `--deg` | Use degrees for CLI trigonometric evaluation |
| `--rad` | Use radians for CLI trigonometric evaluation (default) |
| `-h, --help` | Print CLI usage and TUI shortcuts |
| `-V, --version` | Print version (`rus-calculator 0.4.0-beta`) |

- Exit `0`: Success
- Exit `1`: Math/syntax error or terminal I/O error
- Exit `2`: Invalid CLI flag or argument

---

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `Enter` | Evaluate expression |
| `F1` / `?` / `Ctrl+H` | Toggle Help & Reference modal |
| `F2` / `Ctrl+D` | Toggle `RAD` / `DEG` angle mode |
| `↑` / `↓` | Browse history (restores draft input when returning past newest) |
| `←` / `→` | Move cursor left / right |
| `Home` / `Ctrl+A` | Jump cursor to start of input |
| `End` / `Ctrl+E` | Jump cursor to end of input |
| `Ctrl+W` | Delete previous token / word |
| `Backspace` / `Delete` | Delete character before / at cursor |
| `Ctrl+L` / `Ctrl+U` | Clear input box (keeps `ans`) |
| `Alt+C` | Clear saved calculation history |
| `Esc` | Close Help modal (if open) or quit |
| `Ctrl+C` / `Ctrl+Q` | Quit immediately |

---

## Supported Functions & Constants

- **Operators:** `+`, `-`, `*`, `/`, `^`, `%`
- **Unicode Aliases:** `×` (`*`), `÷` (`/`), `−` (`-`), `π` (`pi`), `τ` (`tau`)
- **Trigonometry (`RAD` / `DEG`):** `sin`, `cos`, `tan`, `asin`, `acos`, `atan`
- **Hyperbolic:** `sinh`, `cosh`, `tanh`
- **Roots, Logs & Rounding:** `sqrt`, `cbrt`, `abs`, `ln`, `log10`, `log2`, `exp`, `floor`, `ceil`, `round`
- **Constants & Variables:** `pi`, `e`, `tau`, `ans`

---

## Data Persistence

History (capped at **500** FIFO entries) and preferred `angle_mode` are saved atomically (via temp file + `rename`) on clean exit to:

1. `$XDG_DATA_HOME/rus-calculator/history.json`
2. `$HOME/.local/share/rus-calculator/history.json` (fallback)
3. `./history.json` (if neither environment variable is set)

Backward-compatible with v0.3 history-only JSON files.

---

## Architecture & Development

```text
src/
├── main.rs              # CLI parsing, TerminalGuard (RAII), persistence lifecycle
├── lib.rs               # Library root exposing modules for binary & integration tests
├── app.rs               # Application state & Action transitions
├── event.rs             # Crossterm key mapping
├── ui.rs                # Ratatui Monokai layout, horizontal/vertical scroll, help modal
├── history.rs           # Bounded FIFO calculation history
├── storage.rs           # Atomic JSON persistence (XDG-aware)
└── calculator/
    ├── mod.rs           # CalcContext, AngleMode, CalcError, evaluate/evaluate_with
    └── parser.rs        # Unicode normalization, meval context, rust_decimal formatting
tests/
└── calculator_integration.rs
```

Run all local checks:

```bash
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
```

See [AI_GUIDES.md](AI_GUIDES.md) for detailed module invariants and milestone history.

---

## License

Licensed under the [GNU General Public License v3.0 or later](LICENSE) (`GPL-3.0-or-later`).
