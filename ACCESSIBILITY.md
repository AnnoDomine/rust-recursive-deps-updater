# Accessibility Statement for `rust-recursive-deps-updater` (`rrdu`)

`rust-recursive-deps-updater` (`rrdu`) is committed to ensuring digital accessibility for people with disabilities. We continually improve the user experience for everyone and apply relevant accessibility standards to our command-line interface, terminal abstractions, and documentation.

---

## 1. Keyboard Navigation & Motor Accessibility

`rrdu` is 100% operable via keyboard without requiring any pointing device or mouse input.

### Keybindings Reference

| Keystroke | Scope | Function |
| :--- | :--- | :--- |
| `↑` | List & Detail Views | Move selection up by one item (list) or scroll up by one line (detail) |
| `↓` | List & Detail Views | Move selection down by one item (list) or scroll down by one line (detail) |
| `PageUp` | List & Detail Views | Move to previous page (list) or scroll up by one full page (detail) |
| `PageDown` | List & Detail Views | Move to next page (list) or scroll down by one full page (detail) |
| `Home` | List & Detail Views | Jump directly to the first item or top line |
| `End` | List & Detail Views | Jump directly to the last item or bottom line |
| `←` | Dependency Detail View | Switch to previous metadata tab (`Index`, `crates.io`, `RustSec`) |
| `→` | Dependency Detail View | Switch to next metadata tab (`Index`, `crates.io`, `RustSec`) |
| `Enter` | List Views | Select highlighted item and open child view |
| `u` | Section & Dependency Views | Execute manifest dependency update on highlighted/active crate (when updateable) |
| `g` | Self-Update Menu (`--self-update`) | Trigger in-place binary update via GitHub Releases |
| `c` | Self-Update Menu (`--self-update`) | Trigger binary update via Cargo from crates.io |
| `Backspace` | Project, Section & Dependency Views | Navigate back up to the parent view level |
| `Esc` / `Ctrl+C` | All Interactive Views | Cleanly restore terminal state and exit (code `0` for `Esc`, code `2` for `Ctrl+C`) |
| `q` | Self-Update Menu (`--self-update`) | Abort self-update and exit cleanly (code `0`) |

---

## 2. Terminal State & Screen Restoration

- **Alternate Screen Buffer:** In interactive mode, `rrdu` enters an alternate screen buffer (`\x1b[?1049h`). Upon exit or user cancellation (`Esc` / `Ctrl+C`, plus `q` in `--self-update`), the alternate buffer is closed (`\x1b[?1049l`), restoring the user's previous terminal buffer.
- **Cursor Restoration:** The terminal cursor is hidden during dependency detail scrolling and automatically shown again upon leaving the alternate screen buffer, preventing broken terminal sessions.
- **Defensive TTY Fallback:** If `rrdu` is executed in a non-interactive environment (pipes, redirected streams, or CI pipelines without a TTY), it detects this condition via `std::io::IsTerminal` and exits with code `1` and an informative error message recommending `rrdu --headless`.

---

## 3. Visual Accessibility & Screen Reader Support

### Color Independence
Information is never conveyed solely through color:
- Interactive list views include explicit textual indicators: trailing `*` on outdated crate names alongside `Update required`, `Update & Migration required`, `No action required`, `Excluded`, and `Not requested`.
- Headless audit tables (`--headless`) provide explicit boolean columns (`Is latest`: `True` / `False`, `Needs Migration`: `True` / `False`) and explicit status messages (`Excluded project wide!`, `Excluded in section!`, `Section excluded!`, `Unsupported key: ...`).
- Dependency detail views mark yanked releases explicitly with `[YANKED]`.
- Active selections and tabs are delimited by high-contrast ASCII markers (`|-> 1 ... <-|`, `[  Index   ]`, `[crates.io ]`, `[ RustSec  ]`).
- Pagination bars provide explicit numerical indicators (`Highlighted: 1`, `Items: 1-10 / 45`).

### Headless & Screen Reader Friendly Mode (`--headless`)
For users relying on screen readers or terminal accessibility utilities, `rrdu --headless` provides:
- Clean, non-interactive Unicode table output directly to `stdout` using `comfy-table-inline` with `Table::force_no_tty`.
- Complete elimination of in-place line overwriting, cursor repositioning escape codes, and animation spinners.
- Full compatibility with piped streams, terminal speech synthesizers, and braille displays.

---

## 4. Cognitive Accessibility & Predictable Layouts

- **Hierarchical Breadcrumb Navigation:** Menus follow a predictable hierarchical mental model: `Workspace` -> `Project` -> `Section` -> `Dependency`.
- **Cognitive Load Reduction:** Screen clutter is bounded by configurable pagination (`rrdu.max-lines` in `rrdu.toml`, default `10`, or legacy `updater.max-lines` in deprecated `.rrduconfig`), ensuring that large dependency trees are presented in digestible chunks.
- **Explicit Instructions:** Every list view level displays a contextual instruction prompt (`Select project:`, `Select dependency section:`, `Select dependency:`).

---

## 5. Future Accessibility: Desktop GUI via Dioxus (`--ui`) in v0.2.0

As part of the upcoming major version **v0.2.0**, `rrdu` will introduce an optional Desktop Graphical User Interface (`rrdu --ui`) built with **Dioxus Desktop**:
- **Native OS Accessibility Tree:** Direct integration with OS accessibility APIs (Orca on Linux, UI Automation on Windows, VoiceOver on macOS) for screen reader accessibility beyond the terminal.
- **Dynamic Text Scaling & Theming:** Full support for system font scaling, adjustable UI density, and WCAG AAA high-contrast color modes.
- **Full Keyboard Operability:** Complete keyboard navigation parity with the terminal interface, providing clear focus rings, accessible shortcut bindings, and predictable tab navigation.

---

## 6. Feedback & Reporting Accessibility Barriers

We welcome feedback on the accessibility of `rrdu`. If you encounter accessibility barriers or have suggestions for improvement, please open an issue on GitHub:
- **Repository Issues:** [https://github.com/AnnoDomine/rust-recursive-deps-updater/issues](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues)
