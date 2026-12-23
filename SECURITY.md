# Security Policy

The security and supply chain integrity of `rust-recursive-deps-updater` (`rrdu`) are paramount. This document outlines our security principles, supported versions, and the process for reporting vulnerabilities.

---

## Security Principles

- **Zero-Privilege Execution:** `rrdu` operates strictly within the user's privilege domain. It does not require, request, or attempt to acquire elevated (root or administrator) permissions on any operating system.
- **100% Safe Rust Core Logic:** The `rrdu` codebase strictly enforces `#![forbid(unsafe_code)]` at the crate root (`src/main.rs` and `src/lib.rs`). No `unsafe` blocks, traits, or foreign function interfaces (FFI) are permitted in `rrdu`'s own business logic.
- **Zero-Unsafe Headless Execution:** In non-interactive CI execution (`--headless`), all interactive TTY features are disabled and tables are formatted using `Table::force_no_tty` in `comfy-table-inline`. This completely avoids any underlying `unsafe` `libc`/`ioctl` calls, ensuring that automated workflows and headless gates run entirely free of unsafe code paths.
- **Audited Interactive Mode & Defensive Fallbacks:** Interactive terminal capabilities (arrow keys, pagination, spinners, and in-place overwriting) rely on audited terminal dependencies (`dialoguer`, `indicatif`). Because their underlying layers (`console`, `libc`, `windows-sys`) interact with OS TTY modes via FFI, `rrdu` actively minimizes potential risks through defensive fallbacks:
  - **TTY Attachment Checks:** Proactively verifies interactive terminal availability (`std::io::IsTerminal` on `stdin` and `stdout`) to avoid raw-mode and `ioctl` errors in piped or redirected environments.
  - **State Recovery & Exit Handling:** Actively intercepts user cancellation (`Ctrl+C`) and exit keys (`Esc`, plus `q` in the `--self-update` menu) to leave the alternate screen buffer, restore cursor visibility, and terminate cleanly with exit code `2` (interrupt) or `0` (clean exit), preventing broken terminal sessions.
- **Path Traversal Defense:** All paths read from configuration files (`rrdu.toml` or legacy `.rrduconfig`) are strictly validated (`validate_path_traversal`). Directory traversal attempts (e.g. `../`, `/`, or Windows drive prefixes) are rejected immediately with `ConfigError::InsecurePath`.
- **Static Operational Configuration:** `rrdu` forbids arbitrary CLI override flags to eliminate argument injection vulnerabilities. All configuration is bound to statically validated files (`rrdu.toml` or legacy `.rrduconfig`).
- **Encrypted Networking & Bounded Self-Updates:** All communication with external registries (`index.crates.io`, `crates.io`, `rustsec.org`) and GitHub Releases uses HTTPS (`rustls`) with compliant `User-Agent` headers, 1-second rate limiting for crates.io Web API calls, and a 20 MiB `max_download_size` cap on GitHub Release self-update downloads.

---

## Supported Versions

Only the latest release of `rrdu` receives active security patches.

| Version | Supported |
| ------- | --------- |
| 0.1.x   | Yes       |
| < 0.1.0 | No        |

For older releases you can request a security patch inside the Issues. But based on the request it could be closed as 'legacy version request'.

---

## Reporting a Vulnerability

If you discover a security vulnerability within this project, please report it privately:

1. **GitHub Security Advisory (Preferred):**  
   Open a private report via the [GitHub Security Advisory](https://github.com/AnnoDomine/rust-recursive-deps-updater/security/advisories/new) page.
2. **Email Disclosure:**  
   Alternatively, contact the maintainers directly via email. Please include detailed steps to reproduce the issue, proof of concept code, and potential impact.

### Disclosure Timeline
- We will acknowledge receipt of your report within 48 hours.
- We will provide a status update or assessment within 5 business days.
- Once a fix is verified, a patch release and public security advisory will be issued simultaneously.

Please do not open public issues or pull requests for undisclosed security vulnerabilities.
