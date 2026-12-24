# Project Roadmap & Technical Architecture for `rrdu`

This document serves as the central engineering specification, architecture manual, and active implementation roadmap for `rust-recursive-deps-updater` (`rrdu`). It tracks progress across development phases and provides the blueprint for design decisions.

---

## 1. Vision & Core Mission

`rust-recursive-deps-updater` (`rrdu`) is a fast, safe, zero-privilege CLI tool and GitHub Action tailored for developers and teams managing complex Rust workspaces and multi-crate repositories.

### Primary Objectives

1. **Transparent Discovery:** Automatically discover all `Cargo.toml` manifests across Cargo workspaces and nested standalone crates.
2. **Deterministic Configuration:** Support `rrdu.toml` (TOML) to define project boundaries and fine-grained exclude lists (with backwards-compatible in-memory fallback for deprecated `.rrduconfig`).
3. **Targeted Registry Queries:** Check dependencies exclusively against `crates.io` (`git`, `path`, custom `registry`, and inherited `workspace = true` dependencies are intentionally skipped).
4. **Accurate SemVer Classification:** Categorize updates following official Cargo Caret SemVer rules (`>= 1.0.0` major bumps, `0.x.y` minor/major bumps, and all `0.0.x` bumps require migration), displayed as `Is latest` / `Needs Migration` in `--headless` and `Update required` / `Update & Migration required` / `No action required` in interactive mode.
5. **Formatting Preservation:** Update `Cargo.toml` manifests via `toml_edit`, preserving 100% of indentation, inline tables, comments, and structure.
6. **Dual Execution Modes:**
   - Interactive terminal UI with pagination, keyboard navigation, and user-validated updates.
   - Headless CI/CD audit execution (`rrdu --headless`). All manifest updates require interactive user validation.

---

## 2. Technical Architecture & Component Specification

### 2.1 Configuration Layer (`rrdu.toml` & GitHub Action)

- **Primary Format:** TOML, parsed via `toml_edit` (pure Rust, `#![forbid(unsafe_code)]`, Serde-enabled AST parser).
- **Standard Location:** Workspace root (`./rrdu.toml`).
- **Legacy `.rrduconfig` Support (Deprecated):** Legacy YAML format (`.rrduconfig`) is **deprecated** and will be removed in a future release. For backwards compatibility, existing `.rrduconfig` files continue to be processed transparently in-memory if no `rrdu.toml` is found.
- **Configuration Migration (`--migrate`):** Users can migrate directory-local legacy `.rrduconfig` files to modern `rrdu.toml` via `rrdu --migrate`.
- **Schema Validation & Editor Autocompletion:** A JSON Schema is hosted at `https://annodomine.github.io/rust-recursive-deps-updater/schemas/rrdu.schema.json` and supported via `#:schema` directives (Taplo / Even Better TOML).
- **Static Configuration Only:** `rrdu` intentionally provides no dynamic CLI configuration override flags; operational settings live in directory-local `rrdu.toml` (or legacy `.rrduconfig`).
- **GitHub Action Integration (`action.yml`):**
  - Composite Action supporting `version` input (`latest` or a release tag such as `v0.1.2`).
  - Executes `rrdu --headless` against the repository's `rrdu.toml` (or legacy `.rrduconfig` / auto-discovery).
- **Security & Path Defense:**
  - Strict path validation (`validate_path_traversal` in `src/functions.rs`): Paths in `rrdu.toml` (or legacy `.rrduconfig`) must point to the current directory (`./`) or internal subdirectories (e.g. `crates/...`).
  - Parent directory references (`../`), absolute root paths (`/`), and Windows drive prefixes are rejected with `ConfigError::InsecurePath` and exit code `1`. Never panics.
- **Specification (`rrdu.toml`):**

```toml
#:schema https://annodomine.github.io/rust-recursive-deps-updater/schemas/rrdu.schema.json

[workspaces]
Root = { label = "Root", path = "./", exclude = { project = ["tokio"], section = { dev-dependencies = ["serde"], "dependencies.clap" = [] } } }

[configs]
WorkspaceCrate = "crates/workspace_crate"

[rrdu]
max-lines = 10
version = "0.1.2"
exclude = ["excluded_project"]
```

- `workspaces.<key>.label`: Human-readable name of the project.
- `workspaces.<key>.path`: Relative path to the project directory or `Cargo.toml` (e.g. `./`, `crates/...`).
- `workspaces.<key>.exclude`: Fine-grained exclusion configuration with project-wide (`project`) and section-specific (`section`) scopes.
- `configs.<key>`: Path to a sub-project directory providing its own `rrdu.toml` (or legacy `.rrduconfig`).
- `rrdu.exclude`: Optional list of `[workspaces]` project keys excluded completely from scanning and updates in this configuration file (does not affect `[configs]` sub-configs; folder ignoring during discovery is controlled via `.gitignore` and `.rrduignore`).
- `rrdu.max-lines`: Maximum entries per page during interactive pagination (default: `10`).
- `rrdu.version`: Version of `rrdu` the configuration file was created or migrated with.

### 2.2 Workspace & Crate Discovery Engine

- **Recursive Discovery (`src/workspace/discovery.rs`):** Recursively scans directories using `std::fs::read_dir` with scoped `.gitignore` and `.rrduignore` filtering, stopping traversal at directories containing their own sub-config (`rrdu.toml` or `.rrduconfig`).
- **Manifest Parsing (`src/workspace/project.rs`):** Extracts `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, `[workspace.dependencies]`, target-specific sections (`[target.*.dependencies]`), and explicit table dependencies (`[dependencies.<name>]`).
- **Non-crates.io Filtering:** Skips dependencies containing `git`, `path`, `registry`, or `workspace` keys (`UNSUPPORTED_DEPENDENCY_KEYS`).

### 2.3 Registry Client, Security & SemVer Classification Engine

- **Target Scope:** Strictly direct `crates.io` dependencies.
- **Two-Tier Registry & Security Communication (`src/registry/client.rs`):**
  - **Static Sparse Index (`https://index.crates.io/`):** Fast, CDN-backed NDJSON queries without rate limits. Used for crate availability checks and exclusively in headless CI audit mode (`--headless`).
  - **crates.io Web API (`https://crates.io/api/v1/crates/{crate}?include=keywords,categories,default_version,downloads`):** Queried in interactive mode and self-update checks, compliant with the crates.io `2027-02-01` API changes (nullable `versions`, `keywords`, and `categories` fields). Outgoing calls enforce strict **1-second throttling** (`TIME_BETWEEN_REQUESTS = Duration::from_millis(1000)`) adhering to the [crates.io Data Access Policy](https://crates.io/data-access).
  - **RustSec Security Advisories (`https://rustsec.org/packages/{crate}.json`):** Static JSON lookup returning vulnerability advisories (RUSTSEC/CVE IDs, CVSS, affected SemVer ranges, patched releases; HTTP `404` treated as empty advisory list).
  - Uses `ureq` with `rustls` (HTTPS without OpenSSL system dependencies) and compliant `User-Agent` headers (`rust-recursive-dependency-updater@<version> ...`).
- **Persistent User-Space Cache (`CacheRegistry<T>` in `src/registry/cache_registry.rs`):**
  - Stored in user space at `~/.rrdu/cache/`:
    - `rrdu_crates_io_index_cache.bin` (TTL: 24h)
    - `rrdu_crates_io_api_cache.bin` (TTL: 24h; automatically invalidated when self-updating across `0.1.2`)
    - `rrdu_rustsec_cache.bin` (TTL: 6h)
    - `rrdu_self_update_cache.bin` (TTL: 24h)
  - Strongly-typed JSON persistence via `serde_json` and `SystemTime` / `Duration` TTL evaluation.
- **Structured Status Codes (`StatusCodeSchema<T>`):**
  - Hierarchical module codes (`1YXX` - `8YXX`) with generic typed metadata (`meta: Option<T>`) for uniform logging and diagnostics.
- **Official Cargo Caret SemVer Rules (`DependencyEntry::check_if_latest` in `src/workspace/project.rs`):**
  - **`>= 1.0.0`:** Patch or minor bump (e.g. `1.54.1` -> `1.55.0`) -> compatible (`Needs Migration = False`); major bump (e.g. `1.8.0` -> `2.0.0`) -> breaking (`Needs Migration = True`).
  - **`0.x.y` (`x >= 1`):** Patch bump (e.g. `0.25.19` -> `0.25.22`) -> compatible (`Needs Migration = False`); minor or major bump (e.g. `0.1.2` -> `0.2.0`) -> breaking (`Needs Migration = True`).
  - **`0.0.x`:** Every bump (e.g. `0.0.60` -> `0.0.65`) -> breaking (`Needs Migration = True`).
  - SemVer 2.0 build metadata (e.g. `+spec-1.1.0`) is stripped prior to precedence comparison.

### 2.4 CLI Binary & Execution Modes

Binary executable: `rrdu` (Unix) and `rrdu.exe` (Windows).

#### Mode A: Interactive Terminal Interface (`rrdu`)

- **TTY Guard & Update Notification:**
  - Checks `std::io::stdin().is_terminal()` and `std::io::stdout().is_terminal()`; exits with code `1` and recommends `rrdu --headless` when piped.
  - Checks GitHub Releases and crates.io for newer `rrdu` versions; if outdated, displays a summary table recommending `rrdu --self-update` and waits for `Enter` to continue.
- **Pagination & Navigation (`src/interactivity/terminal.rs`):**
  - Projects, sections, and dependencies are paginated based on `rrdu.max-lines` (default `10`).
  - Keyboard navigation: `↑` / `↓` for items or scrolling, `PageUp` / `PageDown` for pages, `Home` / `End` for jump to start/end, `←` / `→` for switching tabs (`Index`, `crates.io`, `RustSec`) in the dependency detail view.
  - Action controls: `Enter` to open child view, `Backspace` to return to previous view, `u` to update the highlighted/active outdated dependency.
  - Process controls: `Esc` for clean exit (code `0`), `Ctrl+C` for interrupt (code `2`).

#### Mode B: Headless Scan (`rrdu --headless`)

- Designed for CI/CD pipelines and automated dependency audits.
- Scans all configured/discovered projects via the crates.io Sparse Index and renders a nested table hierarchy:
  `Project` -> `Section` -> `Dependency | Version | Latest | Is latest | Needs Migration`
- Rendered via `comfy-table-inline` in `src/cli/headless.rs` using `Table::force_no_tty` (100% safe Rust without unsafe `ioctl` calls).
- **Exit Codes:**
  - `0`: All dependencies are up to date.
  - `1`: Outdated dependencies found or execution/validation error.

#### Update Validation Requirement (Interactive Only)

- Manifest modification (`Cargo.toml`) is strictly interactive; unattended automated updates are intentionally excluded to protect repository stability.
- Every dependency update must be triggered explicitly by the user via key `u` in interactive mode.

#### Mode C: Configuration Generator (`rrdu --init`)

- Recursively scans the current directory, detects all `Cargo.toml` manifests, and generates a `rrdu.toml` configuration file.
- Prompts before overwriting an existing `rrdu.toml`.

#### Mode D: Binary Self-Update (`rrdu --self-update`)

- Queries GitHub Releases (`self_update 1.4.0` with a 20 MiB `max_download_size` cap) and crates.io (`CRATE_IO_API_QUERY`).
- Opens an interactive menu (`g` for GitHub Releases atomic binary replacement, `c` for `cargo install rust-recursive-deps-updater`, `q` or `Esc` to exit cleanly, `Ctrl+C` to abort with code `2`).
- Automatically invalidates `CacheType::CratesIOApi` when upgrading across schema-changing version jumps (such as `< 0.1.2` -> `>= 0.1.2`).

#### Mode E: Privacy-Sanitized Diagnostics (`rrdu --report`)

- Generates a sanitized diagnostic markdown summary for issue reporting (`src/report/report.rs`):
  - System architecture, OS, CPU/memory via `sysinfo`, `rrdu` version, and discovered workspace metadata.
  - Masks user home directory tokens to protect privacy.

#### Mode F: Trace File Logging (`rrdu --trace`)

- Enables asynchronous background trace file writing to `./audit/rrdu.log` with 1 MB rotation.

#### Mode G: Single-Level Configuration Migration (`rrdu --migrate`)

- Migrates a legacy `.rrduconfig` (YAML) at the current working directory level into modern `rrdu.toml` (TOML).
- Irrevocably deletes the legacy `.rrduconfig` file once `rrdu.toml` is written; create a manual backup beforehand if needed.

#### Mode H: Reference Help (`rrdu --help`, `rrdu -h`, `rrdu --version`)

- Prints CLI flag reference and version metadata generated by Clap derive (`src/args.rs`).

### 2.5 Comment-Preserving Manifest Updater (`toml_edit`)

- Implemented in `src/updater/engine.rs` (`UpdateEngine`) using `toml_edit`.
- Preserves 100% of user comments, formatting, indentation, and structure.
- Supports standard string versions (`dep = "1.0"`), inline tables (`dep = { version = "1.0", features = [...] }`), explicit table sections (`[dependencies.dep]`), target-specific dependencies, and `[workspace.dependencies]`.

### 2.6 Asynchronous Trace Logging & Structured Status Codes

- **Architecture:** Pure safe Rust asynchronous logging engine in `src/logger/`, backed by Tokio's multi-threaded runtime (`worker_threads = 3`).
- **Non-Blocking Channel:** Log records are dispatched via an in-memory Tokio MPSC channel (`mpsc::channel(5000)`).
- **Dedicated Background Worker:** Consumes log entries and writes sequentially to `./audit/rrdu.log`.
- **Automatic Log Splitting & Rotation:** When `./audit/rrdu.log` exceeds `max_size` (`1024 * 1024` bytes / 1 MB), the worker syncs, closes, and renames the file to `audit/rrdu_yyyy_mm_dd_hh_mm_ss_ms.log`.
- **Invocation Modes:** Enabled when `--trace` or `--report` CLI flags are specified.
- **Global Access & Status Codes:** Exposes a thread-safe `OnceLock<Logger>` singleton via `trace()`, paired with `StatusCodeSchema<T>`, `simple_status!`, and `meta_status!` across modules `1YXX` - `8YXX`.

---

## 3. Engineering & Security Standards

### 3.1 Security & Zero-Privilege

- **User-Space Operation:** Never requests or requires root or administrator privileges.
- **100% Safe Rust Core:** `#![forbid(unsafe_code)]` enforced at both crate roots (`src/lib.rs` and `src/main.rs`).
- **Path Traversal Defense:** All configured paths are validated via `validate_path_traversal` (`../`, `/`, and Windows drive prefixes rejected with `ConfigError::InsecurePath`).
- **Static Configuration:** No arbitrary CLI configuration override flags to prevent injection attacks.
- **Network Hardening:** HTTPS via `rustls`, compliant `User-Agent` headers, 1-second crates.io Web API throttling, and 20 MiB `max_download_size` cap for self-updates.

### 3.2 Code Quality & Error Handling

- **Toolchain:** Rust Edition 2024 (MSRV `1.100.1`), `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --no-deps`.
- **Error Types (`src/errors.rs`):** Domain-specific errors via `thiserror` (`ConfigError`, `FileError`, `CollectionVersionError`).
- **No Panics:** Production code paths forbid `unwrap()` and `expect()`.
- **Exit Codes:**
  - `0`: Success (up to date or clean exit).
  - `1`: Failure / validation error / outdated dependencies during `--headless`.
  - `2`: User cancellation (`Ctrl+C`).

### 3.3 Governance & Anti-Vibe-Coding Policy

- **License:** GNU General Public License v3.0 (`GPL-3.0-or-later`).
- **Conventional Commits:** Enforced on PR titles (`lint_pr.yml`) and local commits (`.githooks/commit-msg`).
- **Anti-Bot Rule:** Autonomous bot PRs or unsolicited automated reviews are strictly prohibited.
- **Anti-Vibe-Coding Policy:**
  - AI may assist with compiler/linter fixes, documentation, unit/integration tests, benchmarks, log blocks, or small targeted developer-requested integrations up to 4 lines.
  - Any larger full integration or bugfix generated by AI must terminate every single generated line with:
    `// I am an AI and i am dumb`

---

## 4. Module & Directory Layout

```text
rust-recursive-deps-updater/
├── .github/
│   ├── workflows/
│   │   ├── ci.yml                 # Format, clippy, docs, tests (Linux/Win), cargo-audit
│   │   ├── lint_pr.yml            # Semantic PR title validation with sticky comments
│   │   ├── pages.yml              # Criterion benchmarks + mdBook GitHub Pages deployment
│   │   ├── release.yml            # Cross-platform matrix release & crates.io publishing
│   │   └── rrdu.yml               # Multi-OS headless dependency audit verification
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md          # Bug report template with rrdu --report integration
│   │   ├── feature_request.md     # Feature request template with duplicate check
│   │   └── config.yml             # Community links & blank issue disabling
│   ├── copilot-instructions.md    # Copilot pointer to AGENTS.md
│   └── pull_request_template.md   # PR template with Human-in-the-Loop verification
├── .githooks/
│   ├── pre-commit                 # Local fmt, clippy, cargo doc, and test guard
│   └── commit-msg                 # Local Conventional Commits validator
├── benches/
│   └── rrdu_benchmarks.rs         # Criterion micro-benchmark suite
├── docs/
│   ├── book.toml                  # mdBook configuration
│   └── src/                       # Markdown chapters (4 mirrored from root by pages.yml)
├── schemas/
│   └── rrdu.schema.json           # JSON Schema for rrdu.toml editor validation
├── scripts/
│   ├── bundle_dev.sh              # Local release build helper (dev_rrdu)
│   └── init_dev_environment.sh    # Toolchain & dev tool setup script
├── src/
│   ├── lib.rs                     # #![forbid(unsafe_code)], library exports
│   ├── main.rs                    # #![forbid(unsafe_code)], CLI entry point & dispatcher
│   ├── args.rs                    # Clap derive CLI flags
│   ├── constants.rs               # Endpoints, CRATE_IO_API_QUERY, cache names, TTLs
│   ├── enums.rs                   # Shared domain enums and dependency types
│   ├── errors.rs                  # Typed thiserror errors (ConfigError, FileError, CollectionVersionError)
│   ├── functions.rs               # Path traversal validation and path helpers
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── headless.rs            # comfy-table-inline nested table renderer for --headless
│   │   └── interactive.rs         # Hierarchical interactive CLI controller & view state
│   ├── config/
│   │   ├── mod.rs
│   │   ├── rrdu_toml.rs           # Active rrdu.toml model & parser (toml_edit)
│   │   ├── migrate.rs             # Single-level .rrduconfig -> rrdu.toml migration engine
│   │   ├── rrdu_config.rs         # Deprecated legacy .rrduconfig YAML loader
│   │   └── model.rs               # Deprecated legacy YAML models & exclude logic
│   ├── interactivity/
│   │   ├── mod.rs
│   │   ├── progress.rs            # indicatif multi-progress bar manager
│   │   └── terminal.rs            # Terminal renderer, sliding-window pagination, key handling
│   ├── logger/
│   │   ├── mod.rs
│   │   ├── logger.rs              # LogWorker, Logger actor, 1 MB log rotation
│   │   └── status_codes.rs        # Module enum (1YXX-8YXX), StatusCodeSchema & status macros
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── cache_registry.rs      # Disk-backed TTL CacheRegistry<T> & invalidate_cache
│   │   ├── client.rs              # ureq HTTPS client for sparse index, crates.io API & RustSec
│   │   ├── crates_index_response_structs.rs # Sparse index NDJSON structs
│   │   ├── crates_io_response_structs.rs    # Nullable 2027-02-01 crates.io API structs
│   │   └── rust_sec_json_response_structs.rs # RustSec OSV/JSON advisory structs
│   ├── report/
│   │   ├── mod.rs
│   │   └── report.rs              # Privacy-sanitized system diagnostic reporter (--report)
│   ├── self_updater/
│   │   ├── mod.rs
│   │   ├── controller.rs          # Interactive self-update notification & menu UI
│   │   └── engine.rs              # GitHub Releases / crates.io checker, 20 MiB cap, cache invalidation
│   ├── updater/
│   │   ├── mod.rs
│   │   └── engine.rs              # toml_edit comment-preserving Cargo.toml UpdateEngine
│   └── workspace/
│       ├── mod.rs
│       ├── discovery.rs           # Recursive Cargo.toml discovery & ignore rule scoping
│       └── project.rs             # Project models, dependency mapping & Cargo SemVer checks
├── tests/
│   ├── e2e_fixtures_audit.rs      # Offline fixture & headless audit E2E test
│   ├── e2e_manifest_update.rs     # Comment-preserving manifest update E2E test
│   ├── e2e_self_updater.rs        # Self-updater cache, controller & negative E2E tests
│   ├── e2e_toml_config.rs         # TOML migration & sub-config exclusion E2E tests
│   ├── e2e_workspace_discovery.rs # Multi-crate discovery & ignore scoping E2E tests
│   └── fixtures/                  # 42 offline network fixtures across 14 crates + sample manifest
├── action.yml                     # Composite Action for GitHub Marketplace
├── .cursorrules                   # Cursor IDE directive (points to AGENTS.md)
├── .gitignore                     # Ignore rules for Cargo, OS, IDEs, local agent files
├── .windsurfrules                 # Windsurf IDE directive (points to AGENTS.md)
├── ACCESSIBILITY.md               # Accessibility statement & keyboard reference
├── AGENTS.md                      # Single Source of Truth for AI assistants & developers
├── CHANGELOG.md                   # Keep a Changelog release notes
├── CLAUDE.md                      # Claude Code directive (points to AGENTS.md)
├── Cargo.toml                     # Crate metadata, dependencies, security overrides, release profile
├── CODE_OF_CONDUCT.md             # Contributor Covenant v2.1
├── CONTRIBUTING.md                # Contributor workflow & anti-vibe-coding policy
├── GEMINI.md                      # Gemini CLI directive (points to AGENTS.md)
├── LICENSE                        # GNU General Public License v3.0 text
├── MIGRATION.md                   # Configuration migration guide
├── README.md                      # Official user manual & documentation
├── ROADMAP.md                     # This living roadmap & architecture specification
└── SECURITY.md                    # Security policy & vulnerability reporting
```

---

## 5. Crate Dependencies Overview

| Crate | Current Version | Purpose | Rationale |
| :--- | :--- | :--- | :--- |
| `clap` | `4.6.10` (`derive`) | CLI Argument Parsing | Robust flag parsing (`--init`, `--headless`, `--migrate`, `--report`, `--trace`, `--self-update`) |
| `colored` | `3.1.1` | Terminal Colors | ANSI color output for terminal interfaces |
| `comfy-table` (`comfy-table-inline`) | `8.0.2` | Table Formatter | Custom release adding inline table support and `force_no_tty` safety |
| `dialoguer` | `0.12.1` | Terminal Abstraction | Console manipulation and key event handling in interactive mode |
| `indicatif` | `0.18.6` | Progress Indicators | Multi-progress spinners during registry queries |
| `log` | `0.4.35` | Logging Facade | Structured status codes and module diagnostics |
| `noyalib` | `0.0.65` | YAML Parser | Pure safe Rust YAML 1.2 (`#![forbid(unsafe_code)]`) for legacy `.rrduconfig` |
| `self_update` | `1.4.0` | Binary Self-Update | GitHub Releases checking, 20 MiB `max_download_size` cap, atomic binary replacement |
| `semver` | `1.0.28` | SemVer Logic | Cargo SemVer parsing and compatibility comparison |
| `serde` | `1.0.230` (`derive`) | Serialization | Struct serialization/deserialization |
| `serde_json` | `1.0.157` | JSON Parser & Cache | crates.io Sparse Index (NDJSON), Web API, RustSec advisories, and disk cache |
| `simple_logger` | `5.2.0` | Logger Implementation | Colored timestamped console logging |
| `sysinfo` | `0.40.5` (`system`) | System Diagnostics | Hardware and OS information for privacy-sanitized `--report` output |
| `thiserror` | `2.0.23` | Error Handling | Typed domain error hierarchies without panics |
| `time` | `0.3.55` (`macros`) | Timestamp Formatting | UTC timestamp formatting for logs and archive names |
| `tokio` | `1.55.0` (`full`) | Async Runtime | Multi-threaded runtime for registry tasks, trace logger worker, and async tests |
| `toml_edit` | `0.25.22` (`serde`) | Manifest Editor | Official Cargo-team AST parser preserving comments, whitespace, and formatting |
| `ureq` | `3.6.0` (`rustls`, `json`) | HTTP Client | Lightweight HTTPS client without OpenSSL system dependencies |
| `usize-conv` | `0.1.1` | Numeric Conversions | Safe `usize` numeric conversions |
| `rustls` *(security override)* | `0.23.49` | TLS Override | Temporary minimum-version override for transitive RustSec advisories |
| `rustls-webpki` *(security override)* | `0.103.17` | X.509 Override | Temporary override mitigating `RUSTSEC-2026-0382` |
| `rustix` *(security override)* | `1.1.7` | Syscall Override | Temporary override mitigating `RUSTSEC-2026-0486` |
| `url` *(security override)* | `2.5.9` | URL Override | Temporary override mitigating `RUSTSEC-2026-0592` |
| `cookie` *(security override)* | `0.18.4` | Cookie Override | Temporary override mitigating `RUSTSEC-2026-0594` |
| `tempfile` *(dev)* | `3.27.0` | Integration Testing | Isolated temporary workspaces for manifest and cache tests |
| `criterion` *(dev)* | `0.8.2` | Micro-Benchmarking | Statistical micro-benchmarking suite |

---

## 6. Implementation Roadmap & Phases

### Phase 0: Setup, Governance, CI/CD & Marketplace Infrastructure

- [x] Create and clean Git repository.
- [x] Configure GNU General Public License v3.0 (`LICENSE`).
- [x] Establish governance documentation: `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CONTRIBUTING.md`.
- [x] Configure AI agent directives: `AGENTS.md`, `.cursorrules`, `.windsurfrules`, `CLAUDE.md`, `GEMINI.md`, `.github/copilot-instructions.md`.
- [x] Set up Semantic PR title validation workflow (`.github/workflows/lint_pr.yml`) with sticky comments and auto-deletion.
- [x] Set up CI workflow (`.github/workflows/ci.yml`) for `cargo fmt`, `cargo clippy`, Linux/Windows matrix tests, and `cargo-audit`.
- [x] Set up multi-platform release workflow (`.github/workflows/release.yml`) for Linux (GNU/musl) and Windows with SHA256 checksums and crates.io publishing.
- [x] Pin all GitHub Actions across all workflows to immutable full-length commit SHAs.
- [x] Implement GitHub Marketplace Composite Action (`action.yml`).
- [x] Configure native Git hooks in `.githooks/` (`pre-commit` and `commit-msg`).
- [x] Configure SSH commit signing and GitHub branch protection rules.
- [x] Finalize official user documentation in `README.md` and project assets.

### Phase 1: Configuration Layer (`.rrduconfig`) & `init` Command

- [x] Implement `src/config/model.rs` defining `RrduConfig`, `ProjectConfig`, and `UpdaterConfig`.
- [x] Implement YAML parsing via `noyalib` with comprehensive error mapping to `ConfigError`.
- [x] Implement path traversal validation (rejecting `../`, `/`, and Windows drive prefixes).
- [x] Implement `rrdu --init` generator creating a configuration template with overwrite protection.
- [x] Unit tests for configuration parsing, default values, and path validation.

### Phase 2: Workspace & Sub-Crate Discovery Engine (`workspace`)

- [x] Implement `src/workspace/project.rs` for crate and dependency representation.
- [x] Implement `src/workspace/discovery.rs` for recursive workspace and crate traversal.
- [x] Implement recursive directory search with scoped `.gitignore` and `.rrduignore` filtering using native `std::fs::read_dir`.
- [x] Implement exclusion filtering for project-wide and section-specific excludes.
- [x] Parse `dependencies`, `dev-dependencies`, `build-dependencies`, `workspace.dependencies`, target sections, and table sections.
- [x] Filter out and ignore `git`, `path`, `registry`, and inherited `workspace` dependencies (process direct crates.io dependencies only).
- [x] Unit tests for workspace discovery and ignore rule scoping.

### Phase 3: crates.io Registry Client, Security & SemVer Engine (`registry`)

- [x] Fix: Stop recursive discovery traversal on directories containing sub-configs ([#5](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/5)).
- [x] Implement structured `StatusCodeSchema<T>` and `Module` enumeration (`1YXX` - `8YXX`) for standardized diagnostic codes and uniform logging.
- [x] Implement generic `CacheRegistry<T>` with `SystemTime` / `Duration` TTL evaluation and persistent storage in `~/.rrdu/cache/`.
- [x] Implement response data models for crates.io Sparse Index (NDJSON), crates.io Web API, and RustSec security advisories.
- [x] Implement `Client` integrating persistent caches (`crates_io_index_cache`, `crates_io_api_cache`, `rustsec_json_cache`).
- [x] Implement network fetching in `client.rs` using `ureq` (`rustls`, `json`):
  - [x] Sparse Index fast queries for CI mode and availability checks.
  - [x] Web API fetching with 1-second rate-limiting delay between outgoing requests.
  - [x] RustSec advisory querying for security vulnerability audits.
- [x] Capture real-world offline fixture responses (42 fixtures across 14 crates for index, API, and RustSec) and implement automated schema validation tests.
- [x] Implement Cargo Caret SemVer comparison engine in `src/workspace/project.rs` (`>= 1.0.0`, `0.x.y`, and `0.0.x` rules).
- [x] Unit tests covering diverse SemVer comparison and build-metadata cases.

### Phase 4: Interactive CLI, Table Formatter & Headless Modes (`cli`)

- [x] Implement asynchronous trace logging engine in `src/logger/` with Tokio MPSC queuing, automatic 1 MB log splitting, and timestamped archive rotation (`rrdu_yyyy_mm_dd_hh_mm_ss_ms.log`).
- [x] Filter out yanked versions from registry responses when selecting latest versions for display and updates.
- [x] Implement interactive layout, status presentation, and `indicatif` multi-progress bars.
- [x] Implement table renderer in `src/cli/headless.rs` via `comfy-table-inline` (using `Table::force_no_tty` for zero unsafe).
- [x] Implement interactive pagination (`PageUp`/`PageDown`, `Home`/`End`, `rrdu.max-lines`) and detail tab switching (`←`/`→`).
- [x] Implement interactive keyboard controls: `↑`, `↓`, `Enter`, `Backspace`, `u`, `Esc`, `Ctrl+C`.
- [x] Implement headless mode `rrdu --headless` (nested formatted table output, exit code `0`/`1`).
- [x] Implement `rrdu --report` diagnostic report generator with privacy sanitization.
- [x] Implement `rrdu -h` / `--help` CLI documentation display via Clap derive.
- [x] Integration of Criterion micro-benchmarks.

### Phase 5: Comment-Preserving Manifest Updater (`updater`)

- [x] Fix UI bug (ellipsis) from [GitHub Issue #8](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/8).
- [x] Fix config bug (max-lines) from [GitHub Issue #9](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/9).
- [x] Fix sub-config bug from [GitHub Issue #10](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/10).
- [x] Fix UI bug (invalid deps) from [GitHub Issue #11](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/11).
- [x] Fix Terminal bug (blocking lines) from [GitHub Issue #13](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/13).
- [x] Implement `src/updater/engine.rs` (`UpdateEngine`) using `toml_edit`.
- [x] Support standard string versions (`dep = "1.0"`), inline tables, table dependencies, target-specific dependencies, and `[workspace.dependencies]`.
- [x] Ensure 100% preservation of comments, whitespaces, and indentation.
- [x] Unit and fixture tests verifying comment preservation.
- [x] Wire key `u` in interactive section and dependency views to the manifest updater.
- [x] Add `ACCESSIBILITY.md`.

### Phase 6: End-to-End Verification, Fixtures & Release v0.1.0

- [x] Implement integration tests in `tests/` using `tempfile` against fixture workspaces.
- [x] Test headless CI runs (`--headless`) on Linux, Windows, and macOS.
- [x] Verify clean `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
- [x] Verify `cargo-audit` passes with zero vulnerabilities.
- [x] Release `v0.1.0` on GitHub and `crates.io`.

### Phase 7: Post-v0.1.0 Enhancements (`v0.1.1` - `v0.1.2`)

- [ ] Transition crates.io publishing to Trusted Publishing (OIDC).
- [ ] Publish composite action to GitHub Marketplace.
- [x] Implement binary self-update (`rrdu --self-update`) against GitHub Releases API and crates.io with persistent user-space caching and 20 MiB download size cap.
- [x] Migrate configuration format from legacy `.rrduconfig` to modern `rrdu.toml` (`rrdu --migrate`) with JSON Schema validation.
- [x] Adopt crates.io `2027-02-01` API compatibility (`CRATE_IO_API_QUERY`, nullable response structs, `< 0.1.2` -> `>= 0.1.2` API cache invalidation, refreshed fixtures, and expanded negative test coverage).
- [x] Upgrade core dependencies (`ureq 3.6.0`, `tokio 1.55.0`, `self_update 1.4.0`) and remediate transitive RustSec advisories (`RUSTSEC-2026-0592`, `RUSTSEC-2026-0594`).

### Phase 8: Major Milestone v0.2.0 (Cargo Crate Core Refactor & Dioxus Desktop UI)

- [ ] **Core Cargo Crate Refactoring:**
  - [ ] Embed the official `cargo` binary/crate as a direct library dependency for workspace discovery and package dependency graph traversal.
  - [ ] Replace custom manifest walking with native Cargo workspace metadata resolution for maximum performance and native toolchain fidelity.
- [ ] **Interactive Dependency Management:**
  - [ ] Support adding new dependencies to workspace crates interactively (`Add/delete deps in workspace in interactive mode`).
  - [ ] Support removing existing dependencies across workspace crates interactively.
- [ ] **Desktop GUI via Dioxus (`--ui`):**
  - [ ] Implement an optional native Desktop GUI flag (`rrdu --ui`) built with Dioxus Desktop.
  - [ ] Rich graphical workspace tree visualization, interactive dependency inspector, and batch update trigger.
  - [ ] Advanced UX/UI design focusing on digital accessibility (keyboard accessibility, OS screen reader integration, dynamic text scaling, and high-contrast color palettes).
