# svg2font

> Convert SVG icon sets into complete iconfont bundles (TTF/WOFF/WOFF2/EOT/SVG) with CSS, demos, and sprites

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

`svg2font` is a native Rust command-line application. It has no Node.js, WebAssembly, or
language-wrapper install path.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/jaysonwu991/svg2font/main/scripts/install.sh | bash
```

The installer detects your OS/architecture and downloads the matching binary from the latest
GitHub release into `~/.svg2font/bin`. Environment overrides: `SVG2FONT_HOME` (install root),
`SVG2FONT_INSTALL_DIR` (binary directory), and `SVG2FONT_VERSION` (pin a release).

You can also install from source with Cargo:

```bash
cargo install --git https://github.com/jaysonwu991/svg2font svg2font
```

## Usage

```bash
svg2font --src "icons/**/*.svg" --dist dist --font-name myicons
```

## Development

```bash
git clone https://github.com/jaysonwu991/svg2font.git
cd svg2font

cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## License

MIT © [Jayson Wu](https://github.com/jaysonwu991)
