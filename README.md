# rus-calculator (`v0.4.0-beta`)

Monokai-inspired scientific terminal calculator built in Rust with **Ratatui**, **Crossterm**, **meval**, and **rust_decimal**.

## Features

- **Monokai TUI:** Responsive layout (`History` + `Scientific Reference` on wide terminals, compact mode on narrow terminals, safe fallback on tiny terminals `< 24x10`).
- **Scientific Evaluation:** Trigonometry (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`), hyperbolic (`sinh`, `cosh`, `tanh`), logarithms & powers (`ln`, `log10`, `log2`, `exp`, `sqrt`, `cbrt`, `^`), rounding (`abs`, `floor`, `ceil`, `round`), and constants (`pi`, `e`, `tau`).
- **Unicode Input:** Supports `×`, `÷`, `−`, `π`, and `τ`.
- **Angle Mode (`RAD` / `DEG`):** Toggle live with `F2` or `Ctrl+D`; saved across sessions.
- **Chained Calculations (`ans`):** Reference the previous result via `ans`.
- **Interactive History & Persistence:** Browse past calculations with `↑`/`↓` (draft input is preserved), clear with `Alt+C`, and auto-save up to 500 entries to `$XDG_DATA_HOME/rus-calculator/history.json` (or `$HOME/.local/share/rus-calculator/history.json`) via atomic writes.
- **CLI Mode:** Evaluate one-shot expressions with `--eval` (`--deg` / `--rad`).

## Usage

### Interactive TUI

```bash
cargo run --release
```

### One-shot CLI Evaluation

```bash
cargo run -- --eval "sqrt(16) + log10(1000)"
cargo run -- --deg --eval "sin(30)"
```

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `Enter` | Evaluate expression |
| `F1` / `?` / `Ctrl+H` | Toggle Help & Reference modal |
| `F2` / `Ctrl+D` | Toggle `RAD` / `DEG` angle mode |
| `↑` / `↓` | Browse calculation history |
| `←` / `→` / `Home` / `End` | Move cursor |
| `Ctrl+A` / `Ctrl+E` | Jump to start / end of input |
| `Ctrl+W` | Delete previous token |
| `Ctrl+L` / `Ctrl+U` | Clear input box |
| `Alt+C` | Clear calculation history |
| `Esc` / `Ctrl+C` / `Ctrl+Q` | Close modal or quit |

## License

Licensed under the [GNU General Public License v3.0 or later](LICENSE) (`GPL-3.0-or-later`).
