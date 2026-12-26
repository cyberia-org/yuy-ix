# 👼 YUY (`@YUY_IX`) — Rust + WebAssembly Landing Page

A fast, zero-CDN creator landing page for **YUY** ([YouTube `@yuy_ix`](https://youtube.com/@yuy_ix)) and the **Yupils** community, built with **Rust + WebAssembly (`wasm-bindgen`)** under [`cyberia-org`](https://github.com/cyberia-org).

- **Live Site**: https://cyberia-org.github.io/yuy-ix/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/yuy-ix/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Repository**: https://github.com/cyberia-org/yuy-ix

## Architecture

- `crates/yuy-ix-core`: Pure-Rust, zero-dependency core crate powering video/VOD filtering, search, watchlist duration calculation, channel metadata, and the Angel-for-Hire contract generator.
- `crates/yuy-ix-wasm`: Lightweight `wasm-bindgen` bindings compiled to `wasm32-unknown-unknown` via `wasm-pack`.
- `web/`: Self-contained static HTML5 + CSS3 + ES module frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/`: Engineering documentation (`COCOMO-2000-REPORT.md`).

## Local Checks & Build

```bash
# Run formatting, clippy, and unit tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Build WASM bundle (requires wasm-pack & wasm32-unknown-unknown target)
wasm-pack build crates/yuy-ix-wasm --release --target web --out-dir ../../web/pkg
```
