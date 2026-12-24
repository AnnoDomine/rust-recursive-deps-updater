# Installation

`rrdu` is available as a pre-compiled standalone binary, via Cargo, and as a GitHub Marketplace Action.

---

## 1. Pre-Compiled Binaries (Linux, Windows & macOS)

Download the latest pre-compiled binary (with accompanying `.sha256` checksum file) matching your system architecture directly from the [GitHub Releases](https://github.com/AnnoDomine/rust-recursive-deps-updater/releases) page:

- **Linux (x86_64 glibc):** `rrdu-x86_64-unknown-linux-gnu.tar.gz`
- **Linux (x86_64 musl static):** `rrdu-x86_64-unknown-linux-musl.tar.gz`
- **Windows (x86_64 MSVC):** `rrdu-x86_64-pc-windows-msvc.zip`
- **macOS (Apple Silicon & Intel):** `rrdu-aarch64-apple-darwin.tar.gz` / `rrdu-x86_64-apple-darwin.tar.gz`

Extract the binary and place it in your `$PATH` (e.g. `~/.local/bin` or `/usr/local/bin`).

---

## 2. Via Cargo

Install `rrdu` using Cargo from `crates.io`:

```sh
cargo install rust-recursive-deps-updater
```

To update an existing installation:

```sh
cargo install rust-recursive-deps-updater --force
```

---

## 3. GitHub Actions Composite Action

You can integrate `rrdu` directly into your GitHub Actions CI/CD workflows (Linux and Windows runners):

```yaml
- name: Check Rust Dependencies
  uses: AnnoDomine/rust-recursive-deps-updater@v1
  with:
    version: 'latest' # Optional: pin to a release tag like v0.1.3
```

For security, pinning to full immutable commit SHAs is recommended.

---

## 4. In-Place Binary Self-Update (`--self-update`)

Once installed, you can update `rrdu` directly in-place to the newest GitHub Release or from crates.io without needing root or administrator privileges:

```sh
rrdu --self-update
```

- **Interactive Options:**
  - `g`: Download and install the newest pre-compiled binary directly from GitHub Releases (bounded by a 20 MiB `max_download_size` cap).
  - `c`: Compile and install the newest release from crates.io via `cargo install rust-recursive-deps-updater`.
  - `q` / `Esc`: Cancel and exit cleanly (code `0`); `Ctrl+C` aborts with code `2`.
- **Safety:** Replaces the binary atomically in user space.
- **Caching:** Self-update metadata is cached in `~/.rrdu/cache/rrdu_self_update_cache.bin` with a 24-hour TTL. Upgrading across `0.1.2` automatically invalidates `~/.rrdu/cache/rrdu_crates_io_api_cache.bin` to align with the updated crates.io API schema.
