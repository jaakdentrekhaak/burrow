# burrow

A small, fast terminal (TUI) disk-space analyzer. Point it at a folder, see
what's eating your storage sorted largest-first, and **burrow** down into
directories to dig out the big stuff — all from the keyboard.

Built in Rust with [ratatui](https://github.com/ratatui/ratatui) and
[rayon](https://github.com/rayon-rs/rayon) for a parallel scan.

```
 /Users/you  —  214.6 GB
 [███████████░░░░░░░░░]  54% Library/                                   116.0 GB
 [█████░░░░░░░░░░░░░░░░]  22% Movies/                                    47.3 GB
 [██░░░░░░░░░░░░░░░░░░░]  11% Downloads/                                 24.1 GB
 [█░░░░░░░░░░░░░░░░░░░░]   6% Documents/                                 12.8 GB
 [░░░░░░░░░░░░░░░░░░░░░]   1% old-backup.dmg                              3.2 GB
 ↑/↓ move   ⏎/→ open   ⌫/← back   g/G top/bottom   q quit
```

## Why this exists

There are more mature alternatives — [dust](https://github.com/bootandy/dust),
[dua](https://github.com/Byron/dua-cli), [gdu](https://github.com/dundee/gdu),
[ncdu](https://dev.yorhel.nl/ncdu), [diskonaut](https://github.com/imsnif/diskonaut).
This one is a personal tool: I wanted a simple, keyboard-driven drill-down
with clear visual sizing.

## Features

- Parallel recursive scan
- Overview sorted by size, largest first, with proportional bars + percentages
- Drill into folders and back out, with a live breadcrumb
- Reports **actual disk usage** (`blocks × 512`, like `du`)
- Doesn't follow symlinks (no cycles, no double counting)
- View-only — it never deletes or moves anything

## Install

Requires a [Rust toolchain](https://rustup.rs).

```bash
git clone https://github.com/jaakdentrekhaak/burrow.git
cd burrow
cargo install --path .   # installs `burrow` into ~/.cargo/bin
```

Or just run it from the source tree with `cargo run --release`.

## Usage

```bash
burrow                 # scan your home directory
burrow ~/Downloads     # scan a specific folder
burrow /               # scan the whole disk
```

> On macOS, scanning system locations (or `/`) may require granting your terminal
> **Full Disk Access** in System Settings → Privacy & Security.

### Keybindings

| Key | Action |
|-----|--------|
| `↑` / `↓` or `k` / `j` | Move selection |
| `Enter` / `→` / `l` | Open the selected folder |
| `Backspace` / `←` / `h` | Go up to the parent |
| `g` / `G` | Jump to top / bottom |
| `q` / `Esc` | Quit |

## Platform

macOS and Linux (uses Unix file metadata for disk usage).

## License

[MIT](LICENSE)
