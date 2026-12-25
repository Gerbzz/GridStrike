# GridStrike

GridStrike is a local, Rust-native desktop spreadsheet editor in the PWDS Strike Suite. It opens, edits, calculates, and saves multi-sheet XLSX workbooks, exports CSV tables, renders charts and sparklines, and provides explicit copy-based import for legacy `.gstrike` archives.

## Architecture

The workspace is a Rust 2024 multi-crate project (MSRV 1.95) with three runnable targets and a retained legacy reader:

| Path | Package / Target | Role |
| --- | --- | --- |
| `apps/gridcraft` | `gridcraft` -> `gridstrike.exe` | Native desktop app (`eframe` / `egui` / `wgpu` on DirectX 12 with OpenGL fallback on Windows) |
| `apps/gridcraft-cli` | `gridcraft-cli` -> `gridcraft-cli.exe` | Headless CLI for inspect, convert, evaluate, scripting, and MCP stdio bridge |
| `apps/gridcraft-web` | `gridcraft-web` | Browser build target (WebGPU / WebGL2) |
| `crates/core`, `numfmt`, `formula`, `dax`, `functions`, `calc`, `model` | Engine core crates | Cell types, number formats, parser, formula evaluation, DAX, workbook model |
| `crates/xlsx`, `chart`, `pdf`, `math`, `sandbox` | Format & rendering crates | OOXML/BIFF8/ODS/CSV I/O, charts, PDF export, equation layout, sandboxing |
| `crates/engine` | `gridcraft-engine` | Session state, command execution, undo/redo, pinned atomic save, legacy import bridge |
| `crates/ui-egui` | `gridcraft-ui-egui` | Ribbon, grid canvas, formula bar, backstage, dialogs, and localization |
| `crates/mcp` | `gridcraft-mcp` | JSON-RPC 2.0 MCP server (headless or connected to a running window) |
| `legacy/gridstrike` | `gridstrike` (path dependency) | Read-only `.gstrike` archive reader used solely by explicit copy-based import |

## Upstream Baseline

- **Donor repository:** `https://github.com/storytold/gridcraft`
- **Pinned commit:** `88c5a8e30b264381f103603d13d406a682449fa4` (v0.20.0)
- **License:** Dual-licensed under `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, and `UPSTREAM_ATTRIBUTION.md` are preserved).

## Strike Customizations & Hygiene

- **Identity & icons:** Windows executable `gridstrike.exe`, app ID `org.strike.gridstrike`, geometric icon assets in `assets/app-icon/gridstrike-geometric.*` and `assets/branding/`, and Pro Web Dev Solutions publisher metadata.
- **Settings directory:** `%APPDATA%\GridStrike` (Windows), `~/Library/Application Support/GridStrike` (macOS), and `$XDG_CONFIG_HOME/gridstrike` or `~/.config/gridstrike` (Linux).
- **Auto-updates disabled:** `SheetApp::disable_updates()` permanently disables upstream `craft-update` startup checks, manual checks, tick polling, and self-update helpers.
- **Upstream links & CI removed:** Upstream GitHub Actions workflows, SonarCloud config, CodeRabbit config, and ArtCraft external menu links are removed or replaced with GridStrike / PWDS destinations.
- **Save safety & AutoSave:** Retains upstream `cap_std` atomic workbook writer plus GridStrike's case-insensitive `.xlsx`/`.XLSX` AutoSave matching and pause-on-error behavior.
- **Legacy `.gstrike` import:** Copy-based conversion via `legacy/gridstrike` without modifying the original archive or silently associating `.gstrike` files.
- **Launcher metadata:** Canonical catalog metadata lives in `strike-app.json` at the repository root.

## Build & Validation

### Local checks

```powershell
cargo metadata --no-deps --format-version 1
cargo build --locked --release -p gridcraft --bin gridstrike -p gridcraft-cli --bin gridcraft-cli
cargo test --locked -p gridcraft-engine --test legacy_import
```

### Windows Release Workflow

`.github/workflows/release-windows.yml` runs on `windows-latest` for `workflow_dispatch` and `v*` tag pushes:

1. Installs the stable Rust toolchain with target `x86_64-pc-windows-msvc`.
2. Builds `gridstrike.exe` and `gridcraft-cli.exe` with `--locked --release` and `GRIDCRAFT_REQUIRE_WINRES=1`.
3. Stages binaries, docs, licenses, and `strike-app.json` into `GridStrike-windows-x64.zip`.
4. Generates `build-manifest.json` with version, commit, `binary_name`, per-file SHA-256 hashes, and `archive_sha256`.
5. Uploads both files as the `GridStrike-windows-x64` workflow artifact and publishes them to the GitHub Release on `v*` tags.
