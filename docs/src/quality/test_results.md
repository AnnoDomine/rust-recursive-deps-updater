# Test Results & Verification

`rrdu` maintains unit and end-to-end integration test coverage across all core subsystems, including negative-security and malformed-input tests (`#[tokio::test]`).

---

## Current Test Status (Verified for `v0.1.2`)

- **Unit Tests:** 92 async unit tests covering configuration parsing, path traversal rejection, ignore rules, workspace discovery, terminal pagination, API metadata rendering, domain models, Cargo Caret SemVer categorization, cache TTL/corruption handling, self-updater version-jump logic, log archive rotation naming, and comment-preserving manifest updates.
- **Integration Tests:** 8 end-to-end integration tests across 5 suites (`e2e_fixtures_audit`, `e2e_manifest_update`, `e2e_self_updater`, `e2e_toml_config`, `e2e_workspace_discovery`).
- **Fixture Tests:** Real-world registry response schemas verified against 42 offline network fixtures across 14 crates (Sparse Index, crates.io `2027-02-01` API format, and RustSec advisories).
- **Safe Execution:** `#![forbid(unsafe_code)]`, zero panics, zero `unwrap()` or `expect()` calls in production code paths.

---

## Test Execution Matrix

| Test Suite | Module | Status | Details |
| :--- | :--- | :--- | :--- |
| Config Model & TOML/YAML | `rrdu::config` | Passing | `rrdu.toml` formatting/migration, deprecated `.rrduconfig` YAML fallback |
| Path Traversal Defense | `rrdu::functions` | Passing | Rejection of `../`, `/`, Windows drive prefixes, invalid filenames |
| Discovery & Ignore Scoping | `rrdu::workspace` | Passing | Recursive traversal, `.gitignore` / `.rrduignore` scoping, nested sub-configs |
| Cargo Caret SemVer Rules | `rrdu::workspace` | Passing | `>= 1.0.0`, `0.x.y`, `0.0.x`, and SemVer 2.0 build-metadata comparisons |
| Registry, Cache & Fixtures | `rrdu::registry` | Passing | Sparse index, `2027-02-01` nullable API structs, URI injection guards, TTL/clock-skew/corrupted-cache rejection, 42 offline fixtures |
| Self-Updater Engine & UI | `rrdu::self_updater` | Passing | Version comparison, `version_cache` jumps, `v`-prefix handling, malformed SemVer rejection, controller rendering |
| Terminal & Pagination | `rrdu::interactivity` | Passing | Sliding-window pagination, `Home`/`End`, detail tabs, partial/null API metadata rendering, malformed timestamp handling |
| Trace Logger | `rrdu::logger` | Passing | UTC timestamped archive filename generation |
| Domain Models & Enums | `rrdu::enums` | Passing | Boolean logic, section map counts, project exclusion states |
| Manifest Updater | `rrdu::updater` | Passing | In-place `toml_edit` AST updates, atomic writes, 100% comment/formatting preservation |

---

## Running Tests Locally

```sh
cargo test
cargo test --doc
```
