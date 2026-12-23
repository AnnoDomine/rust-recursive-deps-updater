# Third-Party Dependencies & Licenses

`rust-recursive-deps-updater` (`rrdu`) is licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**.

All dependencies used in this project are strictly sourced from [crates.io](https://crates.io/) and adhere to permissive open-source licenses compatible with the GPL-3.0. Exact pinned versions are verified against `Cargo.toml` (`v0.1.2`).

---

## Direct Dependencies

| Crate | Version | License (SPDX) | Role / Purpose | Notes |
| :--- | :--- | :--- | :--- | :--- |
| [`clap`](https://crates.io/crates/clap) | `4.6.10` | `Apache-2.0 OR MIT` | Command-line argument parsing (`derive`) | Standard CLI flag parser |
| [`colored`](https://crates.io/crates/colored) | `3.1.1` | `MPL-2.0` | ANSI terminal color styling | Terminal text coloring |
| [`comfy-table-inline`](https://crates.io/crates/comfy-table-inline) (aliased as `comfy-table`) | `8.0.2` | `MPL-2.0` | Terminal table rendering | Custom release adding native inline table support while using `Table::force_no_tty` in headless mode |
| [`dialoguer`](https://crates.io/crates/dialoguer) | `0.12.1` | `MIT` | Interactive terminal prompts & raw TTY abstractions | Keyboard event handling in interactive mode |
| [`indicatif`](https://crates.io/crates/indicatif) | `0.18.6` | `MIT` | Progress indicators & spinners | Multi-progress bars during network queries |
| [`log`](https://crates.io/crates/log) | `0.4.35` | `Apache-2.0 OR MIT` | Standard logging facade | Modular status codes (`1YXX` - `8YXX`) and diagnostics |
| [`noyalib`](https://crates.io/crates/noyalib) | `0.0.65` | `Apache-2.0 OR MIT` | YAML 1.2 parser | Pure safe Rust YAML parser (`#![forbid(unsafe_code)]`) for legacy `.rrduconfig` |
| [`self_update`](https://crates.io/crates/self_update) | `1.4.0` | `MIT` | Binary self-update | GitHub Releases checking, 20 MiB `max_download_size` cap, atomic binary replacement |
| [`semver`](https://crates.io/crates/semver) | `1.0.28` | `Apache-2.0 OR MIT` | SemVer parsing & comparison | Official Cargo Caret SemVer comparison logic |
| [`serde`](https://crates.io/crates/serde) | `1.0.230` | `Apache-2.0 OR MIT` | Generic data serialization (`derive`) | Struct serialization framework |
| [`serde_json`](https://crates.io/crates/serde_json) | `1.0.157` | `Apache-2.0 OR MIT` | JSON & NDJSON parsing | Sparse index lines, crates.io API metadata, RustSec advisories, and disk cache |
| [`simple_logger`](https://crates.io/crates/simple_logger) | `5.2.0` | `MIT` | Logger implementation | Timestamped colored console logging |
| [`sysinfo`](https://crates.io/crates/sysinfo) | `0.40.5` | `MIT` | System information gathering | Environment inspection for privacy-sanitized `--report` output |
| [`thiserror`](https://crates.io/crates/thiserror) | `2.0.23` | `Apache-2.0 OR MIT` | Ergonomic domain errors | Typed error hierarchies without panics |
| [`time`](https://crates.io/crates/time) | `0.3.55` | `Apache-2.0 OR MIT` | Timestamp formatting | UTC timestamp formatting for logs and archives |
| [`tokio`](https://crates.io/crates/tokio) | `1.55.0` | `MIT` | Asynchronous multi-threaded runtime (`full`) | Background trace logging worker, concurrent registry queries, and async tests |
| [`toml_edit`](https://crates.io/crates/toml_edit) | `0.25.22` | `Apache-2.0 OR MIT` | TOML AST parser and writer | Format-preserving manifest updater keeping all comments and indentation intact |
| [`ureq`](https://crates.io/crates/ureq) | `3.6.0` | `Apache-2.0 OR MIT` | Synchronous HTTP client (`rustls`, `json`) | Memory-safe HTTPS client without OpenSSL system dependencies |
| [`usize-conv`](https://crates.io/crates/usize-conv) | `0.1.1` | `MIT OR Apache-2.0` | Integer & `usize` conversion | Safe numerical conversions |

---

## Temporary Security Overrides

Minimum-version overrides pinned directly in `Cargo.toml` to remediate transitive RustSec advisories until upstream crates tighten their constraints:

| Crate | Version | License (SPDX) | Advisory / Purpose |
| :--- | :--- | :--- | :--- |
| [`rustls`](https://crates.io/crates/rustls) | `0.23.49` | `Apache-2.0 OR ISC OR MIT` | Transitive RustSec remediation for `ureq` / TLS layer |
| [`rustls-webpki`](https://crates.io/crates/rustls-webpki) | `0.103.17` | `ISC` | Mitigates `RUSTSEC-2026-0382` |
| [`rustix`](https://crates.io/crates/rustix) | `1.1.7` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Mitigates `RUSTSEC-2026-0486` |
| [`url`](https://crates.io/crates/url) | `2.5.9` | `MIT OR Apache-2.0` | Mitigates `RUSTSEC-2026-0592` |
| [`cookie`](https://crates.io/crates/cookie) | `0.18.4` | `MIT OR Apache-2.0` | Mitigates `RUSTSEC-2026-0594` |

---

## Development Dependencies

| Crate | Version | License (SPDX) | Role / Purpose |
| :--- | :--- | :--- | :--- |
| [`criterion`](https://crates.io/crates/criterion) | `0.8.2` | `Apache-2.0 OR MIT` | Micro-benchmarking framework with statistics and HTML reports |
| [`tempfile`](https://crates.io/crates/tempfile) | `3.27.0` | `Apache-2.0 OR MIT` | Isolated temporary directories for manifest, cache, and filesystem integration tests |

---

## License Notice for `comfy-table-inline`

`rrdu` utilizes `comfy-table-inline`, a customized edition of `comfy-table` published on crates.io by Dominic Seel:
- **Repository:** [https://github.com/AnnoDomine/comfy-table](https://github.com/AnnoDomine/comfy-table)
- **License:** Mozilla Public License 2.0 (MPL-2.0)
- **Modifications:** Extended the upstream table engine with first-class inline table rendering capabilities for cleaner multi-column dependency views, while strictly maintaining `Table::force_no_tty` to ensure 100% safe Rust without OS-level `ioctl` calls.
