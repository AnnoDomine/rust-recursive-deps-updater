# Agent Guidelines & Engineering Standards for `rrdu`

This document serves as the single source of truth and directive for all AI agents, automated assistants, and developers contributing to `rust-recursive-deps-updater` (`rrdu`).

---

## 1. Project Overview & Mission

`rust-recursive-deps-updater` (`rrdu`) is a fast, safe, zero-privilege CLI and GitHub Action tool designed to:

- Discover all `Cargo.toml` manifests across Rust workspaces and nested standalone crates.
- Check dependencies exclusively against `crates.io` (ignoring git, path, custom registry, and inherited workspace dependencies).
- Accurately categorize version differences according to official Cargo Caret SemVer rules (`>= 1.0.0` major bumps, `0.x.y` minor/major bumps, and all `0.0.x` bumps require migration; rendered as `Is latest` / `Needs Migration` in `--headless` and `Update required` / `Update & Migration required` / `No action required` in interactive mode).
- Preserve 100% of formatting, indentation, and comments in `Cargo.toml` files using `toml_edit`.
- Provide an interactive terminal interface (with pagination, arrow keys `↑`/`↓` for items/scrolling, `PageUp`/`PageDown` for pages, `Home`/`End` for jump to start/end, `←`/`→` for tab navigation in detail view, `Backspace` for previous view, `u` for updates, `Esc` or `Ctrl+C` for exit), as well as headless CI execution (`rrdu --headless`). All manifest updates must be explicitly validated and confirmed by the user in interactive mode.

---

## 2. Core Architectural & Security Rules

- **Zero-Privilege / Pure User-Space:**
  - The tool must never require or attempt to request elevated (root or administrator) privileges on any operating system (Linux or Windows).
- **100% Safe Rust Core & Execution Boundaries:**
  - `#![forbid(unsafe_code)]` must remain active at the root of the binary crate (`src/main.rs`) and library crate (`src/lib.rs`). Under no circumstances should `unsafe` blocks, traits, or FFI be introduced into `rrdu`'s own codebase.
  - **Headless Mode (`--headless`):** Completely eliminates unsafe code and low-level TTY interactions. It enforces `Table::force_no_tty` by default in `comfy-table-inline` to avoid all underlying `unsafe` `libc`/`ioctl` calls, ensuring 100% safe, non-interactive execution for CI and automated pipelines.
  - **Interactive Mode:** Utilizes established terminal abstractions (`dialoguer`, `indicatif`) for rich interactive navigation, in-place line overwriting, and visual progress spinners. While these specific dependencies internally rely on low-level OS FFI/`unsafe` within their dependency trees (`console`, `libc`, `windows-sys`) to manage raw TTY modes, `rrdu` actively minimizes and mitigates potential issues through defensive fallbacks:
    - **TTY Verification Fallback:** Proactively checks whether standard input/output is a genuine interactive terminal (`std::io::IsTerminal` via `stdin().is_terminal()` and `stdout().is_terminal()`). If executed in non-TTY environments, pipes, or redirected streams, it safely aborts with an informative message pointing to `--headless` rather than risking low-level `ioctl` errors.
    - **Signal & Cancellation Trapping:** Actively intercepts user interruptions (`Ctrl+C`) and exit keys (`Esc`, plus `q` in `--self-update`) to restore terminal state (leaving alternate screen, unhiding the cursor) and exit cleanly with code `2` on interrupt or `0` on clean exit, preventing corrupted terminal sessions.
- **Path Traversal Defense:**
  - All paths from configuration files (`rrdu.toml` or legacy `.rrduconfig`) or user inputs must be strictly validated.
  - Only the current directory (`./`) or internal subdirectories (e.g. `crates/...`) are permitted.
  - Any attempt to reference parent paths (`../`) or root paths (`/`) must be rejected with a typed `ConfigError::InsecurePath` and exit code `1`. Never panic!
- **Zero Injections / Static Configuration:**
  - Dynamic configuration overrides via arbitrary CLI flags are prohibited. All operational settings are defined via `rrdu.toml` (or legacy `.rrduconfig`) or validated action inputs.
- **Network Safety:**
  - Outgoing HTTP queries to crates.io, RustSec, and GitHub Releases must use HTTPS (`ureq` with `rustls`; `self_update` with a 20 MiB `max_download_size` cap), 1-second rate limiting (`TIME_BETWEEN_REQUESTS`) for crates.io Web API calls, and a compliant `User-Agent` header (`rust-recursive-dependency-updater@<version> ...`).

---

## 3. Engineering & Code Quality Standards

- **Rust Toolchain:**
  - Rust Edition 2024.
  - Clean formatting via `cargo fmt --check`.
  - Zero warnings on `cargo clippy --all-targets -- -D warnings`.
- **Error Handling (No Panics):**
  - No `unwrap()` or `expect()` calls in production code paths.
  - Domain-specific error hierarchies using `thiserror` (`ConfigError`, `FileError`, `CollectionVersionError` in `src/errors.rs`).
  - Standardized process exit codes:
    - `0`: Success (all dependencies up to date or updates completed successfully).
    - `1`: Failure (validation error, network failure, or outdated dependencies in `--headless`).
    - `2`: User cancellation (Ctrl+C).
- **Logging & Diagnostics (No raw `println!`):**
  - Raw `println!` and `eprintln!` calls are strictly forbidden in production code paths to prevent polluting interactive terminal views or breaking CI table reporting.
  - All status reporting, diagnostic messages, and operational events must use the structured logging macros (`simple_status!`, `meta_status!`) with typed `Module` categories and standardized status codes (`1YXX` - `8YXX`) defined in `src/logger/status_codes.rs`.
  - Background trace file logging is handled asynchronously by `src/logger/logger.rs` via an in-memory Tokio MPSC queue (`mpsc::channel(5000)`). When enabled via `--trace` or `--report`, records are written to `./audit/rrdu.log` with automatic 1 MB log splitting into timestamped archives (`rrdu_yyyy_mm_dd_hh_mm_ss_ms.log`).
- **Language Standards:**
  - All source code identifiers (variables, functions, structs, enums, modules), comments, documentation, commit messages, and pull request descriptions must be in **English**.
- **Documentation Standards:**
  - Every public module, struct, enum, trait, and function must have descriptive English `///` doc comments following Rustdoc conventions (with `# Arguments`, `# Returns`, `# Errors` where applicable).
  - The official user and project documentation is hosted via mdBook in `docs/` and deployed to GitHub Pages. All documentation pages must be maintained in English and reflect the active release version.
- **Dependency Management & Up-to-Date Versions:**
  - Whenever introducing, modifying, or managing dependencies in `Cargo.toml`, agents must verify and use the **latest stable version** available on `crates.io`. As a tool dedicated to updating dependencies, `rrdu` itself must maintain exemplary dependency hygiene and never ship with outdated dependencies.
  - Dependencies must strictly originate from `crates.io` (no `git` or `path` dependencies for released artifacts).
- **Git & Conventional Commits:**
  - All git commit messages must strictly follow the Conventional Commits specification: `feat:`, `fix:`, `docs:`, `style:`, `refactor:`, `perf:`, `test:`, `ci:`, `chore:`.
  - Pull request titles must also comply with Conventional Commits (enforced by `lint_pr.yml`).
  - **Git Operations & Bot Prohibition Rule:**
    - AI agents and automated tools are **strictly forbidden** from autonomously creating git commits, pushing branches, opening pull requests, or submitting code reviews.
    - All git operations require explicit human confirmation. Autonomous bot PRs or unsolicited AI reviews will be marked as spam and rejected immediately.
    - **Drafting Pull Request Descriptions:** When requested to draft a pull request description, the agent must save the generated description directly into the file `PREPARED_PR_DESCIPTION.md` in the workspace root, formatted according to `.github/pull_request_template.md`. This file is ignored by `.gitignore` (`PREPARED_PR_*.md`) and serves as an untracked scratchpad for the human developer to review and copy.
- **AI Assistance, Anti-Vibe-Coding & Anti-Credit-Crawling Policy:**
  - To safeguard this repository against vibe-coding, unverified code bloat, and automated credit crawling, AI assistance is permitted exclusively under the following strict conditions:
    1. **Allowed without watermarking:**
       - Assisting with resolving compiler, linter, or check errors (`cargo check`, `cargo clippy`, `cargo fmt`).
       - Drafting and maintaining documentation (Rustdoc `///` comments, Markdown specifications, guides, and the mdBook GitHub Pages documentation in `docs/`). The agent is explicitly authorized to autonomously create, complete, and update these documentation files to reflect the current release version and repository state.
         - `docs/src/history/changelog.md`, `docs/src/history/migration.md`, `docs/src/accessibility.md`, and `docs/src/quality/security.md` are automatically overwritten from their root Markdown counterparts (`CHANGELOG.md`, `MIGRATION.md`, `ACCESSIBILITY.md`, `SECURITY.md`) by the CI `pages.yml` workflow; maintain only the root files for these four documents.
       - Small, targeted code integrations explicitly requested by the human developer, strictly up to a maximum length of **4 lines**.
       - Unit-tests even above the maximum length restriction.
       - Generating benchmarks.
       - Add log-blocks based on the [Structured Logging Guidelines](./CONTRIBUTING.md) from the contributing guideline.
    2. **Mandatory Line-by-Line Watermark for Full Integrations & Bugfixes:**
       - If an AI agent is instructed to generate full integrations, complex modules, or complete bugfixes (any code exceeding the 4-line developer limit), the agent **MUST** terminate every single generated line with the exact string:
         `// I am an AI and i am dumb`
       - Any AI-generated code violating this requirement is considered non-compliant vibe-coding and will be rejected.

---

## 4. Module & Directory Structure

```bash
rust-recursive-deps-updater/
├── .github/workflows/   # CI (ci.yml), PR title linting (lint_pr.yml), Releases (release.yml), Pages (pages.yml), Headless audit (rrdu.yml)
├── .githooks/           # Git hooks (pre-commit, commit-msg)
├── benches/             # Criterion micro-benchmarks
├── docs/                # mdBook user documentation & GitHub Pages source
│   ├── book.toml        # mdBook configuration
│   └── src/             # Markdown documentation chapters
├── schemas/             # JSON Schema for rrdu.toml (rrdu.schema.json)
├── src/
│   ├── lib.rs           # #![forbid(unsafe_code)], core library exports
│   ├── main.rs          # #![forbid(unsafe_code)], CLI entry point & dispatcher
│   ├── args.rs          # Clap CLI argument definitions
│   ├── constants.rs     # Global constants, endpoints, cache filenames, TTLs
│   ├── enums.rs         # Shared domain enums and data types
│   ├── errors.rs        # Typed thiserror hierarchies (ConfigError, FileError, CollectionVersionError)
│   ├── functions.rs     # Path traversal validation and path helpers
│   ├── cli/             # Interactive CLI controller (interactive.rs) and headless audit table (headless.rs)
│   ├── config/          # rrdu.toml (toml_edit) & legacy .rrduconfig model, migration engine
│   ├── interactivity/   # Terminal renderer, pagination, key handlers (terminal.rs) and spinners (progress.rs)
│   ├── logger/          # Trace logging engine, background Tokio worker & status codes
│   ├── registry/        # crates.io sparse index & REST API client, RustSec client, tri-cache, response models
│   ├── report/          # Privacy-sanitized system diagnostics reporting engine
│   ├── self_updater/    # GitHub Releases & crates.io update checker, cache invalidation, binary self-replacement
│   ├── updater/         # toml_edit based Cargo.toml updater engine
│   └── workspace/       # Recursive Cargo.toml discovery, dependency mapping, and SemVer classification
├── scripts/             # Developer utility and bundling scripts (bundle_dev.sh, init_dev_environment.sh)
├── tests/               # Integration tests and offline fixture responses
├── action.yml           # GitHub Composite Action for the GitHub Marketplace
├── .cursorrules         # Cursor IDE directive (points to AGENTS.md)
├── .windsurfrules       # Windsurf IDE directive (points to AGENTS.md)
├── ACCESSIBILITY.md     # Accessibility statement and navigation guide
├── AGENTS.md            # This specification document (Single Source of Truth)
├── CHANGELOG.md         # Keep a Changelog release notes
├── CLAUDE.md            # Claude Code directive (points to AGENTS.md)
├── Cargo.toml           # Package metadata, GPL-3.0-or-later, dependencies
├── CODE_OF_CONDUCT.md   # Contributor Covenant v2.1
├── CONTRIBUTING.md      # Contribution guidelines
├── GEMINI.md            # Gemini CLI directive (points to AGENTS.md)
├── LICENSE              # GNU General Public License v3.0 text
├── MIGRATION.md         # Configuration schema migration guide
├── README.md            # Official user manual and documentation
├── ROADMAP.md           # Living design and architecture document
└── SECURITY.md          # Security policy and disclosure process
```

---

## 5. Testing & Verification

- Unit tests live next to the code in `src/` inside `#[cfg(test)] mod tests`.
- **Async Tokio Tests Requirement:** Due to the intensive usage of the Tokio runtime across the codebase (including background trace logging and async registry/workspace operations), all unit and integration tests must generally be declared as `async` functions using `#[tokio::test]` rather than synchronous `#[test]`. This ensures that a Tokio 1.x runtime/reactor is always active whenever status macros or background services are exercised.
- Integration tests live in `tests/` and use `tempfile` to verify manifest editing, comment preservation, and full end-to-end workflows.
- Always run `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --no-deps` before declaring any task complete.
