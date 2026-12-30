# GridStrike source and asset attribution

The editor foundation derives from [GridCraft](https://github.com/storytold/gridcraft) at `88c5a8e30b264381f103603d13d406a682449fa4` (v0.20.0, upgraded from `3926d21aa9a79d272b9f71ae60d67d7d7e5bd2c2`), by the ArtCraft Team and GridCraft contributors. The donor `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` are included byte for byte. [UPSTREAM_ATTRIBUTION.md](UPSTREAM_ATTRIBUTION.md) preserves the donor's historical asset table; its brand, icon and screenshot rows describe upstream files that are absent here.

The earlier first-party GridStrike archive reader is included under `legacy/gridstrike`, with its own package metadata declaring MIT OR Apache-2.0. The native app's GridStrike identity, legacy bridge and CSV safety changes are local adaptations. Upstream contributor metadata is omitted, so the About contributor table uses the build script's empty fallback.

The only committed image assets are the three GridStrike adaptation icons below. They depict a plain spreadsheet glyph, have no donor or third-party mark, and were added to the local adaptation. Their separate authorship record should be checked before binary packaging.

| Included file | Source | Use |
|---|---|---|
| `assets/app-icon/gridstrike-1024.png` | GridStrike adaptation | window/icon source |
| `assets/app-icon/gridstrike-256.png` | GridStrike adaptation | window icon |
| `assets/app-icon/gridstrike.ico` | GridStrike adaptation | Windows resource |
| `docs/assets/gridstrike-sales-dashboard.png` | GridStrike Windows capture | GitHub Pages / README showcase |
| `docs/assets/gridstrike-dark-mode.png` | GridStrike Windows capture | GitHub Pages / README Dark Mode showcase |
| `docs/assets/gridstrike-budget-analysis.png` | GridStrike Windows capture | GitHub Pages / README budget showcase |
| `docs/assets/gridstrike-chart-designer.png` | GridStrike Windows capture | GitHub Pages / README chart designer showcase |
| `docs/assets/gridstrike-formulas-gradebook.png` | GridStrike Windows capture | GitHub Pages / README formulas showcase |
| `docs/assets/gridstrike-pivot-table.png` | GridStrike Windows capture | GitHub Pages / README PivotTable showcase |
| `docs/screenshots/live-windows-light.png` | Live `gridstrike.exe --control` capture | E2E smoke Light + PWDS Strike Orange visual proof |
| `docs/screenshots/live-windows-dark.png` | Live `gridstrike.exe --control` capture | E2E smoke Spotify-Dark + PWDS Strike Orange visual proof |
| `docs/screenshots/automate-tab.png` | GridStrike Windows capture | Automate ribbon visual proof |
| `docs/screenshots/dialog-scenario-manager.png` | GridStrike Windows capture | Interactive Scenario Manager visual proof |
| `docs/screenshots/dialog-cf-new-rule.png` | GridStrike Windows capture | Conditional Formatting New Rule visual proof |
| `docs/screenshots/dialog-evaluate-formula.png` | GridStrike Windows capture | Interactive Evaluate Formula visual proof |
| `docs/screenshots/dialog-queries-connections.png` | GridStrike Windows capture | Interactive Queries & Connections visual proof |
| `docs/screenshots/compact-640x420-dark.png` | GridStrike Windows capture | Compact 640×420 Spotify-Dark & Shortcuts proof |

No external font files or third-party artwork are committed. All screenshots above are generated directly from the GridStrike app (`gridstrike.exe --control` and `crates/ui-egui/examples/snapshot.rs`) using original sample data. Optional `CRAFT_FONTS_DIR` fonts are not part of this source boundary. A complete transitive dependency license/notice inventory remains a release task.
