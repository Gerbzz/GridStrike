<p align="center">
  <a href="https://gerbzz.github.io/GridStrike/"><strong>GridStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/GridStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/GridStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <img src="assets/branding/GridStrike.png" alt="GridStrike v2 instant-recognition logo" width="144" height="144">
</p>

<h1 align="center">GridStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="PWDS company logo" width="116">
  </picture></a>
</p>

<p align="center">
  <strong>Make room for the numbers. A local Rust spreadsheet editor for everyday XLSX, formula, chart, and CSV workbook work.</strong>
</p>

<p align="center">
  Native Rust &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/GridStrike/actions/workflows/release-windows.yml">Windows builds</a> &nbsp; · &nbsp; <a href="ADAPTATION.md">Adaptation notes</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/GridStrike/#ch-timeline"><img src="docs/assets/gridstrike-sales-dashboard.png" width="100%" alt="Live Windows GridStrike window displaying the Quarterly Sales Dashboard with formula totals, sparklines, and charts" /></a>
</p>

*A live Windows GridStrike window displaying its original Quarterly Sales Dashboard sample. See [Screenshot provenance](docs/SCREENSHOT_PROVENANCE.md).*

## Quick start

<p align="center">
  <img src="docs/assets/gridstrike-overview.svg" alt="Edit formulas, build charts and PivotTables, and save clean XLSX or CSV workbooks locally." width="100%" />
</p>

1. Download the [latest portable Windows ZIP](https://github.com/Gerbzz/GridStrike/releases/latest) (`GridStrike-windows-x64.zip`), extract it, and run `gridstrike.exe`.
2. Open an existing `.xlsx` workbook or start from a built-in sample, edit cells and formulas with undo/redo, and save back to `.xlsx` or export table values to `.csv`.
3. Use the bundled `gridcraft-cli.exe` to inspect sheets, evaluate formulas, convert formats, or run local stdio MCP automation without opening a window.
4. Verify your download in PowerShell against `archive_sha256` in the release's `build-manifest.json`:

```powershell
Get-FileHash .\GridStrike-windows-x64.zip -Algorithm SHA256
```

> Settings stay isolated in `%APPDATA%\GridStrike` and background auto-update checks are permanently disabled. Earlier `.gstrike` archives use a separate format and require the explicit copy-based legacy importer so original files are never modified.

## Workspace gallery

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/gridstrike-budget-analysis.png"><img src="docs/assets/gridstrike-budget-analysis.png" width="100%" alt="Live Windows GridStrike window showing a Household Budget with conditional formatting and comparison chart" /></a>
      <br/><strong>Conditional formatting &amp; budgets</strong><br/>
      Live Windows capture in the Insert workspace with category totals, color-scale variance cues, and a budget versus actual bar chart.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/gridstrike-dark-mode.png"><img src="docs/assets/gridstrike-dark-mode.png" width="100%" alt="GridStrike dark mode showing the Insert ribbon and Quarterly Sales Dashboard" /></a>
      <br/><strong>Light &amp; dark workspace themes</strong><br/>
      Switch between daylight and low-glare dark chrome while keeping tables, sparklines, and chart canvases sharp.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/gridstrike-pivot-table.png"><img src="docs/assets/gridstrike-pivot-table.png" width="100%" alt="GridStrike PivotTable Fields inspector cross-tabulating regional sales revenue" /></a>
      <br/><strong>PivotTables &amp; field zones</strong><br/>
      Cross-tabulate columns into Filters, Columns, Rows, and Values from the interactive PivotTable Fields side panel.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/gridstrike-chart-designer.png"><img src="docs/assets/gridstrike-chart-designer.png" width="100%" alt="GridStrike Chart Design ribbon and Format Chart Area side panel" /></a>
      <br/><strong>Charts, sparklines &amp; formula auditing</strong><br/>
      Tune chart types, legends, and series in the Format Chart Area panel alongside 505+ working worksheet functions.
    </td>
  </tr>
</table>

*The Quarterly Sales Dashboard and Household Budget captures are live Windows runs documented in [docs/SCREENSHOT_PROVENANCE.md](docs/SCREENSHOT_PROVENANCE.md); the dark-mode, PivotTable, and Chart Design views come from the repository's offscreen `crates/ui-egui` snapshot renders documented in [UPSTREAM_ATTRIBUTION.md](UPSTREAM_ATTRIBUTION.md).*

## Workbook formats & earlier `.gstrike` projects

- **Editable workbooks & exchange:** Save and reopen editable `.xlsx` workbooks with formula source and calculated values intact; export table data to `.csv`, `.tsv`, `.json`, `.html`, or `.pdf`; and import legacy `.xls`, `.xlsb`, and `.ods` worksheet data.
- **Bounded verification scope:** Earlier bounded Windows checks verified edit, save, reopen (cell `G5` formula `=SUM(C5:F5)` = `$217,420`), formula evaluation, chart/XLSX round-trip, and CSV export workflows. Broad XLSX fidelity, crash recovery, native screen-reader accessibility, and non-Windows platforms remain active engineering tracks.
- **Earlier `.gstrike` archives:** The earlier GridStrike archive is a separate format. The explicit copy-based legacy import command uses the in-repository [`legacy/gridstrike`](legacy/gridstrike/) reader; ordinary Open and file associations do not reinterpret `.gstrike`. It maps sheet order/names, active sheet, sparse values, and formula source, recalculates formulas, and refuses unsupported or mismatched results rather than silently altering them—leaving the original archive untouched.

## Development

<details>
<summary><strong>Workspace guide</strong> · Rust 2024 multi-crate architecture</summary>

| Path | Package / Target | Role |
| --- | --- | --- |
| [`apps/gridcraft`](apps/gridcraft) | `gridcraft` → `gridstrike.exe` | Native desktop spreadsheet app (`eframe` / `egui` / `wgpu` on DX12 with OpenGL fallback) |
| [`apps/gridcraft-cli`](apps/gridcraft-cli) | `gridcraft-cli` → `gridcraft-cli.exe` | Headless CLI for `info`, `cat`, `eval`, `convert`, `check`, scripting, and stdio MCP |
| [`apps/gridcraft-web`](apps/gridcraft-web) | `gridcraft-web` | Browser target (`eframe` web runner on WebGPU / WebGL2) |
| [`crates/core`](crates/core), `numfmt`, `formula`, `dax`, `functions`, `calc`, `model` | Calculation & model core | Cell types, Excel number formats, formula/DAX parsers, 514 named functions, dependency graph, dynamic arrays |
| [`crates/xlsx`](crates/xlsx), `chart`, `pdf`, `math`, `sandbox` | Formats & rendering | SpreadsheetML XLSX/CSV/XLS/XLSB/ODS I/O, charts & sparklines, PDF 1.7 writer, RaTeX/OMML equations, helper sandboxing |
| [`crates/engine`](crates/engine) | `gridcraft-engine` | Session state, commands, undo/redo, pinned `cap_std` atomic save, explicit legacy `.gstrike` import bridge |
| [`crates/ui-egui`](crates/ui-egui) | `gridcraft-ui-egui` | Ribbon, grid canvas, formula bar, PivotTable & chart inspectors, themes, backstage, localization |
| [`crates/mcp`](crates/mcp) | `gridcraft-mcp` | JSON-RPC 2.0 MCP server for headless workbooks or controlled live windows |
| [`legacy/gridstrike`](legacy/gridstrike) | `gridstrike` | Read-only `.gstrike` archive reader used solely by explicit copy-based import |

</details>

<details>
<summary><strong>Build and verify on Windows</strong></summary>

Use Rust 1.95 or newer with the pinned `Cargo.lock` lockfile. The legacy reader is included inside this repository, so no sibling checkout is needed.

```powershell
cargo metadata --no-deps --format-version 1
cargo fetch --locked --target x86_64-pc-windows-msvc
cargo build --locked --release -p gridcraft --bin gridstrike -p gridcraft-cli --bin gridcraft-cli
cargo test --locked -p gridcraft-engine --test legacy_import
```

Official Windows x64 bundles (`GridStrike-windows-x64.zip` + `build-manifest.json`) are built on GitHub-hosted `windows-latest` runners via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml), with `GRIDCRAFT_REQUIRE_WINRES=1` and optional Azure Artifact Signing.

</details>

## Attribution, provenance & licensing

GridStrike adapts the complete [GridCraft](https://github.com/storytold/gridcraft) Rust source at `88c5a8e30b264381f103603d13d406a682449fa4` (v0.20.0; upgraded from `3926d21aa9a79d272b9f71ae60d67d7d7e5bd2c2`). The desktop binary is `gridstrike`; retained `gridcraft-*` crate names, CLI, and web sources remain workspace targets.

- **Dual license & notices:** The original GridCraft [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE), and [`NOTICE`](NOTICE) are preserved byte for byte.
- **Adaptation & asset ledgers:** [`ADAPTATION.md`](ADAPTATION.md) describes local source changes, [`ATTRIBUTION.md`](ATTRIBUTION.md) distinguishes included assets from donor history, [`UPSTREAM_ATTRIBUTION.md`](UPSTREAM_ATTRIBUTION.md) retains the donor asset inventory, and [`PROJECT.md`](PROJECT.md) documents Strike Suite packaging and hygiene. A complete transitive dependency and binary notice audit remains a release checklist item.
- **Branding & screenshots:** The current GridStrike app mark is the approved v2 instant-recognition PWDS Strike logo (`assets/branding/GridStrike.png`; original geometric vector source preserved in [`assets/branding/`](assets/branding/)). The historical spider mark and its provenance remain preserved. The PWDS company mark is the official logo from [PWDS-Website](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png); its orange variant is the [official site asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg). [Screenshot provenance](docs/SCREENSHOT_PROVENANCE.md) records the live Windows capture and sample round-trip workflow.
