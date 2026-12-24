# Changelog

All notable changes to `rust-recursive-deps-updater` (`rrdu`) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and [Conventional Commits](https://www.conventionalcommits.org/).

## [v0.1.3] - 2026-12-24

### Fixed
- **Configuration Documentation & Schema (`[rrdu].exclude`):** Corrected `[rrdu].exclude` documentation, examples, JSON Schema (`schemas/rrdu.schema.json`), and Rustdoc (`src/config/rrdu_toml.rs`, `src/workspace/project.rs`) to accurately state that `[rrdu].exclude` excludes entire `[workspaces]` projects by key within the active configuration file without affecting `[configs]` sub-configs (directory ignoring during recursive discovery is controlled via `.gitignore` and `.rrduignore`). Also removed a stray control character from `schemas/rrdu.schema.json`.

### Changed
- **Dependency Upgrades:** Upgraded `thiserror` (`2.0.23` -> `2.0.24`).

## [v0.1.2] - 2026-12-23

### Added
- **Self-Updater Cache Invalidation:** Added `CacheRegistry::invalidate_cache` and version-jump tracking (`SelfUpdateEngine.version_cache`) to invalidate the local `crates.io` API cache (`CacheType::CratesIOApi`) automatically when upgrading from `< 0.1.2` to `>= 0.1.2`.
- **Negative & API Compatibility Test Suite:** Expanded `#[tokio::test]` unit and E2E test coverage across `crates_io_response_structs`, `client`, `cache_registry`, `self_updater::engine`, `terminal`, and `tests/e2e_self_updater.rs` for `null`/omitted fields, malformed JSON, URI injection rejection, TTL clock-skew/corruption handling, and SemVer edge cases.

### Changed
- **Minimum Supported Rust Version (MSRV):** Updated `rust-version` in `Cargo.toml` to `1.100.1` (Rust Edition 2024) and resolved new Rust `1.100.1` Clippy diagnostics (`src/interactivity/terminal.rs`).
- **crates.io API Compatibility (`2027-02-01`):** Migrated `CratesIOResponse` and `Crate` fields (`versions`, `keywords`, `categories`) to `#[serde(default)] Option<Vec<...>>`, unified all crates.io API requests onto `CRATE_IO_API_QUERY` (`?include=keywords,categories,default_version,downloads`), updated interactive metadata rendering in `src/interactivity/terminal.rs`, and refreshed all 14 offline `tests/fixtures/*_api.json` fixtures (more details see: [crates.io API Changes for Crate Versions](https://blog.rust-lang.org/2026/12/18/crates-io-api-crate-versions/) and [crates.io#15347](https://github.com/rust-lang/crates.io/issues/15347)).
- **Documentation Realignment:** Audited and aligned all root Markdown files (`AGENTS.md`, `SECURITY.md`, `ACCESSIBILITY.md`, `README.md`, `CONTRIBUTING.md`, `MIGRATION.md`, `ROADMAP.md`), mdBook chapters (`docs/src/`), and `--init` CLI help text (`src/args.rs`) with the verified `v0.1.2` codebase, removing outdated claims and documenting official Cargo Caret SemVer (`0.0.x` included), test coverage (92 unit / 8 E2E), all 6 Criterion benchmark groups, and current dependencies/licenses.
- **Dependency Upgrades:**
  - Upgrading `ureq` `3.5.2` to `3.6.0` (more details see: [ureq 3.6.0 Changelog](https://github.com/algesten/ureq/blob/main/CHANGELOG.md#360)).
  - Upgrading `tokio` `1.54.1` to `1.55.0` (more details see: [Tokio Changelog](https://raw.githubusercontent.com/tokio-rs/tokio/refs/heads/master/tokio/CHANGELOG.md)).
  - Upgrading `self_update` `1.3.3` to `1.4.0` (more details see: [self_update Changelog](https://raw.githubusercontent.com/jaemk/self_update/refs/heads/master/CHANGELOG.md)).
  - Upgrading `clap` (`4.6.7` -> `4.6.10`), `dialoguer` (`0.12.0` -> `0.12.1`), `noyalib` (`0.0.60` -> `0.0.65`), `serde` (`1.0.229` -> `1.0.230`), `serde_json` (`1.0.154` -> `1.0.157`), `sysinfo` (`0.40.3` -> `0.40.5`), `thiserror` (`2.0.21` -> `2.0.23`), and `toml_edit` (`0.25.19` -> `0.25.22`).

### Security
- **Self-Update Download Cap:** Enforced a 20 MiB `max_download_size(20_971_520)` cap in `SelfUpdateEngine::get_update_builder` using `self_update` `1.4.0` alongside `zipsign-api` `0.3.0`.
- **Remediated Transitive Advisories:** Added `url` `2.5.9` (`RUSTSEC-2026-0592`) and `cookie` `0.18.4` (`RUSTSEC-2026-0594`) security overrides in `Cargo.toml` and `rrdu.toml`, updated `rustls` (`0.23.49`), `rustls-webpki` (`0.103.17`), `rustix` (`1.1.7`), and refreshed yanked `pin-project-lite` in `Cargo.lock` (`cargo audit`: 0 vulnerabilities, 0 warnings).

## [v0.1.1] - 2026-11-12

### Added
- **Modern TOML Configuration (`rrdu.toml`):** Fully migrated configuration system from legacy YAML (`.rrduconfig`) to `rrdu.toml` with strict validation via `toml_edit` AST parser and serde support.
- **Automated Configuration Migration (`rrdu --migrate`):** Single-level CLI migration command to automatically convert legacy `.rrduconfig` files to modern `rrdu.toml`.
- **JSON Schema Validation:** Hosted JSON Schema (`schemas/rrdu.schema.json`) on GitHub Pages with editor autocompletion (`Taplo` / `Even Better TOML`).
- **Binary Self-Update Engine (`rrdu --self-update`):** In-place self-updater querying GitHub Releases API and crates.io, cached in `~/.rrdu/cache/rrdu_self_update_cache.bin` with a 24-hour TTL.
- **E2E TOML Test Suite:** Added `tests/e2e_toml_config.rs` covering configuration migration and sub-config exclusion handling.

### Changed
- **Deprecated Legacy `.rrduconfig`:** Marked YAML configuration models as deprecated in preparation for removal in a future major release.
- **Dependency Upgrades:** Upgraded `log`, `noyalib`, `sysinfo`, `tokio`, `toml_edit`, and `ureq` to their latest stable releases.

### Planned for v0.2.0
- **Cargo Crate Integration:** Refactoring core workspace traversal to embed the `cargo` crate as a dependency for performance and native Cargo accuracy.
- **Interactive Workspace Dependency Management:** Add and delete dependencies across workspace crates interactively.
- **Dioxus Desktop GUI (`--ui`):** Native desktop GUI built with Dioxus for enhanced UX/UI and accessibility.

## [v0.1.0] - 2026-10-15

### Added
- **End-to-End Integration Test Suite:** Comprehensive integration tests in `tests/` validating full workflows using `tempfile`:
  - `tests/e2e_manifest_update.rs`: Verifies manifest editing, atomic replacement on disk, and 100% preservation of comments, whitespaces, and formatting across 8 distinct dependency formats.
  - `tests/e2e_workspace_discovery.rs`: Verifies recursive multi-crate discovery, `.gitignore`/`.rrduignore` ignore rules, sub-config delegation, and path alignment across nested crates.
  - `tests/e2e_fixtures_audit.rs`: Verifies SemVer evaluation against real-world offline crates.io index/API fixtures and non-interactive headless table rendering.
- **Multi-OS Headless CI Verification Workflow:** Added `.github/workflows/rrdu.yml` to automatically verify `--headless` execution on Ubuntu, Windows, and macOS runners.

### Changed
- **First Stable Release v0.1.0:** Concluded Phase 6 roadmap milestones. Production-ready fast, safe, zero-privilege recursive Cargo dependency updater for Rust workspaces and standalone crates.

## [v0.0.6] - 2026-10-15

### Added
- **Comment-Preserving Manifest Updates:** In-place `Cargo.toml` dependency updating engine (`src/updater/engine.rs`) powered by `toml_edit`, supporting standard version strings, inline table dependencies (`{ version = "...", features = [...] }`), and workspace-level dependencies (`[workspace.dependencies]`) with 100% preservation of formatting, indentation, and comments.
- **Interactive Update Trigger:** Wired keyboard input `u` in terminal views to interactively update selected dependency requirements with automatic cascading history updates.
- **Accessibility Statement (`ACCESSIBILITY.md`):** Comprehensive digital accessibility documentation covering keyboard navigation standards, screen reader compatibility via `--headless`, cognitive predictability, and feedback reporting.
- **Dynamic mdBook Versioning:** Integrated `mdbook-variables` preprocessor supporting dynamic `{{RRDU_VERSION}}` placeholder substitution from the build environment.

### Changed
- **Composite Action Parameter Cleanup:** Removed the legacy `config` input from `action.yml`, standardizing on directory-local `.rrduconfig` manifests or in-memory auto-discovery.

### Security
- **Remediated Transitive `rustls` Advisories:** Upgraded `rustls` to `0.23.46` in `Cargo.lock` addressing RUSTSEC-2026-0346, RUSTSEC-2026-0347, RUSTSEC-2026-0348, and RUSTSEC-2026-0349.

## [v0.0.5] - 2026-10-11

### Added
- **Interactive TUI & Sliding-Window Pagination:** Terminal interface with directional pagination (`←`/`→`), item navigation (`↑`/`↓`), line filler padding calculation, and keyboard navigation controls (`Enter`, `Backspace`, `u`, `Esc`).
- **Headless Audit Mode (`--headless`):** Pure-safe non-interactive CI execution displaying formatted dependency audit tables with exit code `0` (clean) or `1` (updates pending/error).
- **Diagnostics Reporting (`--report`):** Hardware and OS diagnostic markdown report using `sysinfo` with privacy sanitization of user home directory tokens.
- **CLI Reference Help (`--help` / `-h`):** Detailed CLI argument help texts powered by Clap derive.
- **Criterion Benchmark Suite:** Comprehensive performance benchmarks (`benches/rrdu_benchmarks.rs`) across sample sizes of 10, 20, 50, 100, 500, and 1000 items.
- **CI Documentation & Benchmark Pipeline:** Automated GitHub Actions workflow (`pages.yml`) building mdBook and embedding interactive Criterion benchmark reports on GitHub Pages.
- **Non-TTY Stream Protection:** Proactively detects non-interactive streams in interactive mode and exits with a guidance message pointing to `--headless`.

### Changed
- **Legacy Configuration Cleanup:** Removed `updater.auto-update` and `updater.auto-scan` from config models with backwards-compatible, non-breaking deserialization.
- **Default Viewport Size:** Reduced default `updater.max-lines` from 50 to 10 entries for responsive terminal rendering.

## [v0.0.4] - 2026-09-30

### Added
- **Two-Tier Registry Client:** High-performance crates.io integration querying the sparse index (`https://index.crates.io/`) for crate availability and web API (`/api/v1/crates/<crate>`) for detailed metadata.
- **Security Vulnerability Auditing:** Direct integration with RustSec OSV advisory database (`https://rustsec.org/packages/<crate>.json`) to identify security advisories and vulnerable dependency versions.
- **Persistent Tri-Cache Engine:** Generic disk-backed caching layer (`CacheRegistry<T>`) stored in `~/.rrdu/cache/` with individual TTL policies (24 hours for index/API metadata, 6 hours for RustSec advisories).
- **Rate Limiting & Compliant HTTP:** Outgoing crates.io request throttling with a 1-second cooldown (`TIME_BETWEEN_REQUESTS`) and compliant `User-Agent` headers.
- **Standardized Structured Logging:** Structured logging architecture with standardized 4-digit status codes (`1YXX` - `6YXX`) and typed status macros (`simple_status!`, `meta_status!`) backed by the `log` facade and `simple_logger`.
- **Rustdoc Documentation Enforcement:** 100% Rustdoc documentation coverage across all public APIs, strictly enforced via `.githooks/pre-commit` and GitHub Actions `docs` CI workflow.
- **Real-World Test Fixtures:** Comprehensive offline test suite featuring captured index, API, and RustSec responses across 14 diverse crates.

### Changed
- **Zero Raw Console Output:** Replaced all raw `println!` and `eprintln!` calls across production code paths with structured status logging macros to prevent terminal output pollution and CI reporting corruption.
- **Configuration Schema Update:** Updated `updater.auto-update` options in `.rrduconfig` to support `none`, `semver-safe`, and `full`.
- **Crate Metadata Links:** Added explicit `homepage` (releases) and `documentation` links to `Cargo.toml`.

### Fixed
- **Nested Sub-Config Discovery Recursion:** Prevented recursive traversal from entering subdirectories containing their own `.rrduconfig`, respecting sub-project boundaries (fixes #5).
- **Sparse Index 3-Letter Path Resolution:** Corrected sparse index directory prefix resolution for 3-letter crate names (`3/<first-char>/<crate>`).
- **Defensive Deserialization:** Made nullable and missing API and RustSec response fields optional (`Option<T>`) to prevent deserialization failures on edge cases.

## [v0.0.3] - 2026-09-27

### Added
- **Workspace & Standalone Crate Discovery:** Native recursive filesystem traversal discovering all `Cargo.toml` manifests across cargo workspaces and nested standalone crates.
- **Hierarchical Ignore Engine:** Scoped ignore handling supporting `.gitignore`, `.rrduignore`, hidden directory exclusions (`.*`), and automatic crate build/source folder filtering (`target`, `src`).
- **Dependency AST Representation:** Support for all Cargo dependency definitions (simple strings, inline tables, explicit table sections, workspace dependencies, and target-specific dependencies).
- **SemVer Classification Engine:** Built-in Cargo SemVer comparison categorizing updates into compatible bumps (`[No migration needed]`) and breaking bumps (`[Need manual migration]`).
- **Granular Exclusion Schema:** Support for project-wide and section-specific dependency exclusions in `.rrduconfig`.
- **Sub-Config Support:** Ability to delegate sub-crate configuration via `sub-config: true`.
- **Zero External Traversal Dependencies:** Eliminated `walkdir` in favor of pure standard library `std::fs::read_dir`.
- **Unit Test Coverage:** 23 passing unit tests verifying discovery, path resolution, ignore scoping, and dependency parsing.

### Changed
- Migrated `.rrduconfig` schema: `toml` renamed to `path`, introduced granular `exclude.project` and `exclude.section` mapping, added `updater.version`.

## [v0.0.2] - 2026-09-21

### Added
- Configuration engine with YAML parsing via `noyalib` (`#![forbid(unsafe_code)]`).
- Path traversal defense rejecting parent references (`../`) and root paths (`/`).
- Initial CLI configuration generator (`rrdu --init`).
- Domain-specific typed error hierarchy (`ConfigError`).

## [v0.0.1] - 2026-09-20

### Added
- Project foundation, governance, GitHub Actions CI/CD workflows, and GPL-3.0 licensing.