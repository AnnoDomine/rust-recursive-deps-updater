# Use-Cases

`rrdu` accommodates workflows ranging from interactive local development to automated CI/CD pipelines.

---

## 1. Interactive Developer Workflow

Launch `rrdu` in your repository root without arguments:

```sh
rrdu
```

- **Hierarchical Inspection:** Navigate through workspace projects, inspect dependency sections (`[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`), and drill down into individual dependencies.
- **Visual Status & Counts:** Each project displays section counts and dependency tallies (e.g., `Sections: 2 / 2 | Total dependencies: 14 / 16`), with SemVer update statuses highlighted (`Update required`, `Update & Migration required`, `No action required`).
- **Context-Aware Keyboard Navigation:**

  | Key | Workspace, Project and Section overview | Dependency overview |
  | -- | -- | -- |
  | Esc / Ctrl+C / Cmd+C | Quit RRDU | Quit RRDU |
  | Backspace | Prev View | Prev View |
  | Enter / Return | Change view to selected Item | __n/a__ |
  | Arrow Up | Select prev item | Scroll up |
  | Arrow Down | Select next item | Scroll down |
  | Home | Select first item | Scroll to top |
  | End | Select last item | Scroll to bottom |
  | Page Up | Change to prev page | Scroll one page up |
  | Page down | Change to next page | Scroll one page down |
  | Arrow Left | __n/a__ | Select prev tab |
  | Arrow Right | __n/a__ | Select next tab |
  | Keyboard `u` | Update dependency | Update dependency |

---

## 2. Headless CI / Pull Request Gate (`--headless`)

Automate dependency health checks on Pull Requests:

```sh
rrdu --headless
```

Example output:
```bash
┌────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ rrdu workspace dependency audit                                                                                                                    │
╞════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╡
╞═══════════════════════════════════════════════════════════════════════════════════════════════════════╤══════════════════════╤═════════════════════╡
│ Project                                                                                               ┆ Sections             ┆ Dependencies        │
╞═══════════════════════════════════════════════════════════════════════════════════════════════════════╪══════════════════════╪═════════════════════╡
│ rust-recursive-deps-updater                                                                           ┆ 2                    ┆ 16                  │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════════════════════════════════════════════════════════╧═════════════════════╤╧═════════════════════╡
│ Section                                                                                                                     ┆ Dependencies         │
╞═════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╪══════════════════════╡
│ [dev-dependencies]                                                                                                          ┆ 2                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ tempfile                                          ┆ 3.27.0                      ┆ 3.27.0               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ criterion                                         ┆ 0.8.2                       ┆ 0.8.2                ┆ True                ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [dependencies]                                                                                                              ┆ 14                   │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ semver                                            ┆ 1.0.28                      ┆ 1.0.28               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ comfy-table-inline [Key: comfy-table]             ┆ Excluded project wide!      ┆ Not requested        ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ thiserror                                         ┆ 2.0.21                      ┆ 2.0.21               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ toml_edit                                         ┆ 0.25.16                     ┆ 0.25.16+spec-1.1.0   ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ indicatif                                         ┆ 0.18.6                      ┆ 0.18.6               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ ureq                                              ┆ 3.4.2                       ┆ 3.4.2                ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ log                                               ┆ 0.4.34                      ┆ 0.4.34               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ clap                                              ┆ 4.6.7                       ┆ 4.6.7                ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ serde_json                                        ┆ 1.0.151                     ┆ 1.0.151              ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ noyalib                                           ┆ 0.0.56                      ┆ 0.0.56               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ simple_logger                                     ┆ 5.2.0                       ┆ 5.2.0                ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ time                                              ┆ 0.3.55                      ┆ 0.3.55               ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ serde                                             ┆ 1.0.229                     ┆ 1.0.229              ┆ True                ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ colored                                           ┆ 3.1.1                       ┆ 3.1.1                ┆ True                ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
╞═══════════════════════════════════════════════════════════════════════════════════════════════════════╤═════════════════════╧╤═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ test-project                                                                                          ┆ 6                    ┆ 9                   │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════════════════════════════════════════════════════════╧═════════════════════╤╧═════════════════════╡
│ Section                                                                                                                     ┆ Dependencies         │
╞═════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╪══════════════════════╡
│ [dependencies]                                                                                                              ┆ 4                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ serde                                             ┆ 1.0.190 -> 1.0.229          ┆ 1.0.229              ┆ False               ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ tokio                                             ┆ 1.35.0 -> 1.53.2            ┆ 1.53.2               ┆ False               ┆ False               │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ colored [Key: my_colored]                         ┆ 2.1.0 -> 3.1.1              ┆ 3.1.1                ┆ False               ┆ True                │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ local_dep                                         ┆ Unsupported key: path       ┆ Not requested        ┆ True                ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [dev-dependencies]                                                                                                          ┆ 1                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ tempfile                                          ┆ 3.10.0 -> 3.27.0            ┆ 3.27.0               ┆ False               ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [build-dependencies]                                                                                                        ┆ 1                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ cc                                                ┆ 1.0.83 -> 1.6.0             ┆ 1.6.0                ┆ False               ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [workspace.dependencies]                                                                                                    ┆ 1                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ serde_json                                        ┆ 1.0.0 -> 1.0.151            ┆ 1.0.151              ┆ False               ┆ False               │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [target.cfg(windows).dependencies]                                                                                          ┆ 1                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ windows-sys                                       ┆ 0.52.0 -> 0.61.2            ┆ 0.61.2               ┆ False               ┆ True                │
╞═══════════════════════════════════════════════════╧═════════════════════════════╧══════════════════════╧════════════════════╤╧═════════════════════╡
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ [dependencies.clap]                                                                                                         ┆ 1                    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
╞═══════════════════════════════════════════════════╤═════════════════════════════╤══════════════════════╤════════════════════╧╤═════════════════════╡
│ Dependency                                        ┆ Version                     ┆ Latest               ┆ Is latest           ┆ Needs Migration     │
╞═══════════════════════════════════════════════════╪═════════════════════════════╪══════════════════════╪═════════════════════╪═════════════════════╡
│ clap                                              ┆ 4.4.18 -> 4.6.7             ┆ 4.6.7                ┆ False               ┆ False               │
└───────────────────────────────────────────────────┴─────────────────────────────┴──────────────────────┴─────────────────────┴─────────────────────┘
```

- Renders a clean audit formatted via `comfy-table-inline`.
- **Exit Code 0:** All dependencies are up to date.
- **Exit Code 1:** Outdated dependencies were discovered (or a validation error occurred).
- Fails the CI pipeline if dependencies require updating, preventing dependency drift.

## 3. Safe Manifest Updates (User-Validated)

To protect your codebase from unintended breaking changes, dependency updates to `Cargo.toml` manifests are strictly interactive:

- **Human Validation Requirement:** All version modifications must be reviewed and explicitly validated in interactive mode. Unattended automated writes are intentionally prohibited.
- **In-Place Updates via Key `u`:** In the interactive section or dependency detail view, pressing key `u` initiates the update procedure for the highlighted/active outdated dependency requirement.
- **SemVer Classification Awareness:** Following official Cargo Caret SemVer rules (`>= 1.0.0` major bumps, `0.x.y` minor/major bumps, and all `0.0.x` bumps require migration), the interface clearly distinguishes compatible updates (`Update required` / `Needs Migration: False`) from breaking bumps (`Update & Migration required` / `Needs Migration: True`), allowing developers to make informed upgrade choices.
- **100% Format Preservation:** Modifications are performed in-place using `toml_edit`, preserving all comments, indentation, whitespace, and table formatting in `Cargo.toml`.

---

## 4. Multi-Crate Monorepos and Nested Crates

In repositories containing mixed workspace members and standalone nested crates:
- `rrdu` identifies the root workspace members as well as independent sub-crates.
- Central `[workspace.dependencies]` entries are audited and updated in the workspace root manifest, while member entries using `dep = { workspace = true }` are intentionally skipped as inherited dependencies.

---

## 5. Diagnostic Reporting (`--report`)

Generate a privacy-sanitized system diagnostic report for issue reporting or troubleshooting:

```sh
rrdu --report
```

Output includes OS architecture, system CPU/memory details, Rust edition, `rrdu` version, and discovered workspaces, while automatically masking user home directories and sensitive tokens.

---

## 6. Configuration Migration (`--migrate`)

When upgrading repositories that previously used the legacy `.rrduconfig` (YAML) format, `rrdu` provides an automated single-level migration tool:

```sh
rrdu --migrate
```

- Converts the `.rrduconfig` file located at the current directory level into modern `rrdu.toml`.
- **Irrevocable Deletion:** The legacy `.rrduconfig` file is permanently deleted after the new `rrdu.toml` is written. It is strongly recommended to create your own manual backup before running `--migrate`.
- Legacy `.rrduconfig` files continue to work transparently in-memory, but migrating to `rrdu.toml` ensures future compatibility as `.rrduconfig` is deprecated.

---

## 7. In-Place Binary Self-Update (`--self-update`)

Keep `rrdu` current with official releases directly from the CLI:

```sh
rrdu --self-update
```

- **Interactive Notification:** In interactive mode, if a newer version of `rrdu` is found, a summary table displays available release details before proceeding.
- **Dedicated Update Interface:** Running `rrdu --self-update` opens a focused interactive screen allowing:
  - `g`: In-place binary self-update via GitHub Releases (downloads and replaces binary in user space with a 20 MiB `max_download_size` cap).
  - `c`: Update via `cargo install rust-recursive-deps-updater` from crates.io.
  - `q` / `Esc`: Abort and cleanly exit (code `0`); `Ctrl+C` exits with code `2`.
- **User-Space & Secure:** Operates strictly within user-space privileges without requiring root.
- **Persistent Caching & Invalidation:** Uses disk caching (`~/.rrdu/cache/rrdu_self_update_cache.bin`) with a 24-hour TTL and automatically invalidates `~/.rrdu/cache/rrdu_crates_io_api_cache.bin` when upgrading across `0.1.2`.

---

## 8. Upcoming: Desktop Graphical UI Mode (`--ui`) in v0.2.0

As part of the upcoming **Version 0.2.0** milestone, `rrdu` will deliver an optional Desktop GUI built with **Dioxus**:

```sh
# Future command in v0.2.0
rrdu --ui
```

- **Interactive Workspace Tree:** Visual dependency tree inspection with interactive add/delete dependency actions powered by the refactored native `cargo` crate integration.
- **Enhanced UX/UI & Accessibility:** Screen reader compatibility, native OS window integration, dynamic font scaling, and high-contrast color palettes for maximum visual accessibility.
- **Interactive Update Validation:** Graphical multi-select workflows with explicit confirmation dialogs before applying manifest updates to disk.

