# 🍃 Leaf

A fast, terminal-based ebook viewer built in Rust.

## Features

- **Multiple Format Support**: EPUB, MOBI, AZW3 (via Calibre)
- **Terminal Graphics**: Sixel and Kitty protocol support for images
- **Vim-style Navigation**: Familiar keyboard shortcuts
- **Fast & Lightweight**: <50ms startup, <30MB memory usage
- **Cross-platform**: Linux, macOS, Windows

## Installation

### From Source

```bash
cargo install --path .
```

### Requirements

- Rust 1.70+
- (Optional) Calibre for MOBI/AZW3 support

## Usage

```bash
# Open an ebook
leaf book.epub

# With debug logging
leaf --debug book.pdf
```

## Keyboard Shortcuts

- `j/↓` - Next page/line
- `k/↑` - Previous page/line
- `Space` - Page down
- `b` - Page up
- `g` - Go to first page
- `G` - Go to last page
- `/` - Search
- `n/N` - Next/previous search result
- `q` - Quit

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Run with example
cargo run -- examples/sample.epub

# Release build
cargo build --release
```

## Supported Terminals

### With Image Support
- Kitty
- WezTerm
- xterm (Sixel)
- mlterm (Sixel)
- iTerm2 (macOS)

### Text-only
- All standard terminals with ASCII fallback

## License

MIT OR Apache-2.0
