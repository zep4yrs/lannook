# Third-Party Licenses

LanNook uses the following open-source libraries. We are grateful to their authors and contributors.

## Vue

- **License:** MIT
- **URL:** https://vuejs.org
- **Copyright:** (c) 2014-present, Yuxi (Evan) You

## Tauri

- **License:** MIT / Apache-2.0
- **URL:** https://tauri.app
- **Copyright:** (c) 2019-present, Tauri Contributors

## Lucide

- **License:** ISC
- **URL:** https://lucide.dev
- **Copyright:** (c) 2020, Lucide Contributors

## Axum

- **License:** MIT
- **URL:** https://github.com/tokio-rs/axum
- **Copyright:** (c) 2021, Axum Contributors

## Tokio

- **License:** MIT
- **URL:** https://tokio.rs
- **Copyright:** (c) 2023, Tokio Contributors

## Pinia

- **License:** MIT
- **URL:** https://pinia.vuejs.org
- **Copyright:** (c) 2019-present, Eduardo San Martin Morote

## Vue Router

- **License:** MIT
- **URL:** https://router.vuejs.org
- **Copyright:** (c) 2014-present, Eduardo San Martin Morote

## Desktop pairing, storage and interface components

The following table supplements the credits above. Versions are resolved in [Cargo.lock](src-tauri/Cargo.lock) and [package-lock.json](package-lock.json). Runtime and build dependencies vary by operating system.

| Component | Purpose | Declared license |
| --- | --- | --- |
| [Anime.js](https://animejs.com/) | Interface motion | MIT |
| [Reka UI](https://reka-ui.com/) | Accessible interface primitives | MIT |
| [Tauri plugins](https://github.com/tauri-apps/plugins-workspace) | Native dialogs, updates, app lifecycle, notifications and shell | Apache-2.0 OR MIT |
| [iroh](https://crates.io/crates/iroh) | Paired desktop transport | MIT OR Apache-2.0 |
| [dav-server](https://crates.io/crates/dav-server) | Local WebDAV adapter for Windows drive mapping | Apache-2.0 |
| [arboard](https://crates.io/crates/arboard) | Native file clipboard access | MIT OR Apache-2.0 |
| [cap-std](https://crates.io/crates/cap-std) | Directory-relative filesystem access | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [tempfile](https://crates.io/crates/tempfile) | Temporary storage | MIT OR Apache-2.0 |
| [rusqlite](https://crates.io/crates/rusqlite) | SQLite bindings | MIT |
| [mdns-sd](https://crates.io/crates/mdns-sd) | Local service advertisement | Apache-2.0 OR MIT |
| [qrcode](https://crates.io/crates/qrcode) | Local connection codes | MIT OR Apache-2.0 |
| [sha2](https://crates.io/crates/sha2) | SHA-256 file digests | MIT OR Apache-2.0 |
| [serde](https://serde.rs/) and [serde_json](https://crates.io/crates/serde_json) | Structured data | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing) | Diagnostic events | MIT |
| [minisign-verify](https://crates.io/crates/minisign-verify) | Updater verification example | MIT |

The source distribution includes a [small adaptation of Tauri's single-instance plugin](src-tauri/vendor/tauri-plugin-single-instance/LANNOOK.md). Its [MIT license](src-tauri/vendor/tauri-plugin-single-instance/LICENSE_MIT) and [Apache-2.0 license](src-tauri/vendor/tauri-plugin-single-instance/LICENSE_APACHE-2.0) are preserved. The Linux adapter uses zbus 6.9.

---

For full license texts, please refer to each project's repository.
