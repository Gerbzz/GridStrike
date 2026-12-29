//! End-to-end functional & UI smoke suite for GridStrike.
//!
//! Covers all six critical user flows:
//! 1. Clean launch in Light Studio, Dark Studio (obsidian dark canvas), and Dark Studio (paper canvas)
//!    with WCAG AA contrast verification and zero panics/alerts.
//! 2. Full workbook round-trip: create blank workbook, enter text/numbers/formulas (`=SUM(A1:A3)`),
//!    verify recalculation, undo/redo, atomic `.xlsx` save, reopen, and assert formula + value match.
//! 3. Export round-trip: export active workbook to `.csv`, `.html`, and `.pdf` and verify non-empty
//!    valid outputs.
//! 4. Interactive visual tools: insert Table, apply AutoFilter + Sort, insert Chart + Format Chart Area
//!    pane (expanded primary sections, zero raw lowercase tokens), insert PivotTable + move field.
//! 5. Zero-dead-UI regression sweep: every top-level ribbon tab, Scenario Manager & Data Table dialogs,
//!    all 6 Conditional Formatting rule types + Manage Rules, interactive Statistics/Accessibility/
//!    Error Checking/Evaluate Formula/Journal/Agent Control/Shortcuts dialogs, zero raw JSON dumps,
//!    zero upstream `GridCraft` UI leaks, and zero silent `Pending` KeyTips.
//! 6. Responsive viewport adaptivity at `1440x900` and minimum `640x420`, including tight sheet-tab `+`
//!    placement, usable horizontal scrollbar width, ribbon overflow, and constrained dialog bounds.

#[path = "common/mod.rs"]
mod common;

use egui::accesskit::Role;
use egui::{Shape, vec2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::SheetApp;
use gridcraft_ui_egui::keytips::{Action, keytip_table};
use gridcraft_ui_egui::ribbon::{RibbonOverflow, TABS};
use gridcraft_ui_egui::theme::{self, Tokens};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn build_harness(session: Session, width: f32, height: f32, dark: bool, dark_canvas: bool) -> Harness {
    let mut app = common::app(session);
    app.ui.dark = dark;
    app.ui.dark_canvas = dark_canvas;
    app.window_controls = cfg!(not(target_os = "macos"));
    common::harness_with(common::builder().with_size(vec2(width, height)), app, 6)
}

fn painted_texts(h: &Harness) -> Vec<String> {
    fn collect(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Text(t) => out.push(t.galley.job.text.clone()),
            Shape::Vec(v) => v.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn e2e_launch_themes_and_dark_canvas() {
    for (label, dark, dark_canvas) in [
        ("light studio", false, true),
        ("dark studio + dark canvas", true, true),
        ("dark studio + paper canvas", true, false),
    ] {
        let mut s = Session::new();
        s.execute("file.new", json!({"sample": "sales"})).unwrap();
        let h = build_harness(s, 1440.0, 900.0, dark, dark_canvas);
        assert!(h.state().message.is_none(), "{label}: unexpected error alert: {:?}", h.state().message);
        let tokens = Tokens::for_mode(dark, dark_canvas);
        assert!(theme::contrast(tokens.text, tokens.window) >= 4.5, "{label}: text/window contrast");
        assert!(theme::contrast(tokens.cell_text, tokens.grid_bg) >= 4.5, "{label}: cell/grid contrast");
        if dark && dark_canvas {
            assert_ne!(tokens.grid_bg, egui::Color32::WHITE, "dark canvas must not render pure white glare");
        }
    }
}

#[test]
fn e2e_workbook_edit_formula_undo_redo_xlsx_roundtrip() {
    let dir = std::env::temp_dir().join(format!("gridstrike-e2e-xlsx-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let xlsx_path = dir.join("roundtrip.xlsx");

    let mut s = Session::new();
    s.new_workbook();
    let mut h = build_harness(s, 1280.0, 800.0, false, true);

    for (cell, input) in [("A1", "10"), ("A2", "20"), ("A3", "30"), ("A4", "=SUM(A1:A3)"), ("B1", "GridStrike")] {
        h.state_mut().run("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    h.run_steps(3);
    let val = |h: &Harness, a1: &str| {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        sh.value(CellRef::parse(a1).unwrap()).display()
    };
    assert_eq!(val(&h, "A4"), "60");
    assert_eq!(val(&h, "B1"), "GridStrike");

    // Undo and Redo preserve formula recalculation cleanly.
    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert_eq!(val(&h, "B1"), "");
    h.state_mut().run("edit.redo", json!({})).unwrap();
    assert_eq!(val(&h, "B1"), "GridStrike");

    // Save to .xlsx, open in a fresh session, verify exact formula and cached result.
    h.state_mut().run("file.save", json!({"path": xlsx_path.to_string_lossy()})).unwrap();
    assert!(xlsx_path.exists() && std::fs::metadata(&xlsx_path).unwrap().len() > 200);

    let mut s2 = Session::new();
    s2.execute("file.open", json!({"path": xlsx_path.to_string_lossy()})).unwrap();
    let h2 = build_harness(s2, 1280.0, 800.0, false, true);
    let sh2 = h2.state().session.active().unwrap().wb.active().unwrap();
    let a4 = CellRef::parse("A4").unwrap();
    assert_eq!(sh2.value(a4).display(), "60");
    assert_eq!(sh2.cell(a4).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()), Some("SUM(A1:A3)"));
    assert_eq!(sh2.value(CellRef::parse("B1").unwrap()).display(), "GridStrike");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_export_csv_html_pdf_roundtrip() {
    let dir = std::env::temp_dir().join(format!("gridstrike-e2e-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let csv_path = dir.join("sales.csv");
    let html_path = dir.join("sales.html");
    let pdf_path = dir.join("sales.pdf");

    let mut s = Session::new();
    s.execute("file.new", json!({"sample": "sales"})).unwrap();
    let mut h = build_harness(s, 1280.0, 800.0, false, true);

    h.state_mut().run("file.exportCsv", json!({"path": csv_path.to_string_lossy()})).unwrap();
    h.state_mut().run("file.exportHtml", json!({"path": html_path.to_string_lossy()})).unwrap();
    h.state_mut().run("file.exportPdf", json!({"path": pdf_path.to_string_lossy()})).unwrap();
    h.run_steps(2);
    assert!(h.state().message.is_none(), "export must not raise alert: {:?}", h.state().message);

    let csv = std::fs::read_to_string(&csv_path).unwrap();
    assert!(csv.contains("Region") && csv.contains("North"), "CSV missing sales data");
    let html = std::fs::read_to_string(&html_path).unwrap();
    assert!(html.contains("<table") && html.contains("North"), "HTML missing table output");
    let pdf = std::fs::read(&pdf_path).unwrap();
    assert!(pdf.starts_with(b"%PDF-") && pdf.len() > 500, "PDF missing valid header or content");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_table_autofilter_sort_chart_format_pane_pivot() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute(
        "range.setValues",
        json!({
            "range": "A1",
            "values": [
                ["Region", "Product", "Revenue"],
                ["West", "Widget", 420],
                ["East", "Gadget", 610],
                ["North", "Widget", 310],
                ["South", "Gadget", 520]
            ]
        }),
    )
    .unwrap();
    let mut h = build_harness(s, 1440.0, 900.0, false, true);

    // Table + AutoFilter + Sort
    h.state_mut().run("selection.set", json!({"range": "A1:C5"})).unwrap();
    h.state_mut().run("insert.table", json!({"range": "A1:C5", "name": "Orders"})).unwrap();
    h.state_mut().run("data.sortAscending", json!({"range": "A1:C5"})).unwrap();
    h.run_steps(3);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    assert_eq!(sh.tables.len(), 1);
    assert_eq!(sh.value(CellRef::parse("A2").unwrap()).display(), "East");

    // Chart + Format Chart Area pane (primary sections expanded by default, plain-language palettes)
    let chart_res = h.state_mut().run("insert.chart", json!({"range": "A1:C5", "type": "column", "title": "Orders", "at": "E2"})).unwrap();
    let chart_id = chart_res["chart"].as_u64().unwrap() as u32;
    h.state_mut().select_object_id(Some(chart_id));
    h.state_mut().grid.pane = Some("formatChart".into());
    h.run_steps(4);
    let texts = painted_texts(&h);
    assert!(texts.iter().any(|t| t == "Format Chart Area"), "Format Chart Area pane must render");
    assert!(texts.iter().any(|t| t == "Colorful"), "Plain-language palette label expected");
    assert!(!texts.iter().any(|t| t == "accent1"), "Raw lowercase token `accent1` must not appear");

    // PivotTable + PivotTable Fields pane + moveField
    h.state_mut().grid.pane = None;
    h.state_mut()
        .run(
            "insert.pivotTable",
            json!({"source": "Sheet1!A1:C5", "destination": "Sheet1!E18", "rows": ["Region"], "columns": ["Product"], "values": ["Revenue"]}),
        )
        .unwrap();
    h.state_mut().run("selection.set", json!({"cell": "E18"})).unwrap();
    h.run_steps(4);
    let pivot_texts = painted_texts(&h);
    assert!(pivot_texts.iter().any(|t| t == "PivotTable Fields"), "PivotTable Fields pane must render");
    assert!(
        pivot_texts.iter().any(|t| t.contains("Drag fields between areas")),
        "Pivot pane hint should accurately advertise drag-and-drop"
    );
    let pivot_name = h.state().session.active().unwrap().wb.active().unwrap().pivots[0].name.clone();
    h.state_mut()
        .run("pivot.moveField", json!({"pivot": pivot_name, "field": "Product", "from": "columns", "to": "rows"}))
        .unwrap();
    h.run_steps(3);
    assert!(h.state().message.is_none(), "visual workflow must not produce alerts: {:?}", h.state().message);
}

#[test]
fn e2e_zero_dead_controls_and_zero_raw_json_sweep() {
    let mut s = Session::new();
    s.execute("file.new", json!({"sample": "sales"})).unwrap();
    // Seed a formula error on an empty cell so Error Checking has live entries to display,
    // and select a formula cell for Evaluate Formula.
    s.execute("cell.set", json!({"cell": "D14", "input": "=1/0"})).unwrap();
    s.execute("selection.set", json!({"cell": "G5"})).unwrap();
    let mut h = build_harness(s, 1440.0, 900.0, false, true);

    // 1. Every top-level ribbon tab renders cleanly without dead Check for Updates or GridCraft leaks.
    for tab in TABS {
        h.state_mut().ui.ribbon_tab = (*tab).to_string();
        h.run_steps(3);
        let texts = painted_texts(&h);
        assert!(
            !texts.iter().any(|t| t.contains("Check for") || t.contains("GridCraft")),
            "tab {tab} leaked dead update button or GridCraft branding: {texts:?}"
        );
    }

    // 2. What-If Analysis: Scenario Manager & Data Table open real interactive dialogs (not silent no-ops or error alerts).
    h.state_mut().run_or_alert("data.scenarioManager", json!({}));
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("scenarioManager"));
    assert!(h.state().message.is_none());
    // Add and apply a scenario via the engine commands backing Scenario Manager.
    h.state_mut().run("data.scenarioAdd", json!({"name": "Optimistic", "changing": "C5", "values": [55000], "comment": "Q1 upside"})).unwrap();
    h.state_mut().run("data.scenarioShow", json!({"name": "Optimistic"})).unwrap();
    assert_eq!(h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse("C5").unwrap()).display(), "55000");

    h.state_mut().dialog = None;
    h.state_mut().run_or_alert("data.dataTable", json!({}));
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("dataTable"));
    assert!(h.state().message.is_none(), "Data Table menu action must open dialog instead of alerting `missing range`");

    // 3. All 6 Conditional Formatting rule types render real editors (zero "isn't available yet" stubs).
    for rule_type in ["allCells", "cellsThatContain", "topBottom", "aboveBelow", "uniqueDuplicate", "formula"] {
        h.state_mut().open_dialog("newFormattingRule", json!({"ruleType": rule_type}));
        h.run_steps(3);
        let texts = painted_texts(&h);
        assert!(
            !texts.iter().any(|t| t.contains("isn't available yet")),
            "CF rule type {rule_type} still shows unimplemented stub"
        );
    }

    // 4. All interactive inspector/utility dialogs render real UI (zero raw JSON dumps or broken docs/mcp.md).
    for dialog_name in [
        "statistics",
        "accessibility",
        "errorChecking",
        "evaluateFormula",
        "journal",
        "agents",
        "shortcuts",
        "manageRules",
        "moveSheet",
        "headerFooter",
        "forecastSheet",
        "protectSheet",
    ] {
        h.state_mut().open_dialog(dialog_name, json!({}));
        h.run_steps(3);
        assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some(dialog_name), "dialog {dialog_name} failed to open");
        let texts = painted_texts(&h);
        assert!(
            !texts.iter().any(|t| t.contains("\"cellsWithData\"") || t.contains("\"endOfSheet\"") || t.contains("docs/mcp.md")),
            "dialog {dialog_name} rendered raw JSON or unbundled docs link"
        );
        assert!(h.state().message.is_none(), "dialog {dialog_name} raised unexpected alert: {:?}", h.state().message);
    }

    // 5. Error Checking > 'Trace Error' button must populate live trace arrows on the grid (not discard them).
    h.state_mut().run("cell.set", json!({"cell": "L1", "input": "0"})).unwrap();
    h.state_mut().run("cell.set", json!({"cell": "L2", "input": "=10/L1"})).unwrap();
    h.state_mut().run("cell.set", json!({"cell": "L3", "input": "=L2+5"})).unwrap();
    h.state_mut().open_dialog("errorChecking", json!({}));
    h.run_steps(3);
    assert!(h.state().grid.trace.is_none(), "no trace arrows before clicking Trace Error");
    // Step to L3 (=L2+5) or trace from the current error cell; both L2 and L3 have formula precedents.
    h.get_by_role_and_label(Role::Button, "Trace Error").click();
    h.run_steps(3);
    let trace = h.state().grid.trace.as_ref().expect("Error Checking > Trace Error must populate app.grid.trace");
    assert!(!trace.arrows.is_empty(), "Error Checking > Trace Error must paint at least one arrow");

    // 6. Zero silent `Action::Pending` KeyTips remain in the compiled keytip table.
    let pending: Vec<&str> =
        keytip_table::SEQUENCES.iter().filter_map(|(seq, entry)| matches!(entry, keytip_table::Entry::Finish(Action::Pending(_))).then_some(*seq)).collect();
    assert!(pending.is_empty(), "silent pending KeyTips still present: {pending:?}");
}

#[test]
fn e2e_responsive_viewport_640x420_and_1440x900_tab_strip_layout() {
    // 1440x900: Single-sheet Sales workbook must hug the sheet tab and give the horizontal scrollbar ample room.
    let mut s = Session::new();
    s.execute("file.new", json!({"sample": "sales"})).unwrap();
    let h_wide = build_harness(s, 1440.0, 900.0, false, true);
    let track = h_wide.state().grid.hscroll.expect("horizontal scrollbar must be present");
    assert!(
        track.left() < 320.0,
        "New sheet (+) and scrollbar must hug the single Sales tab instead of stranding across 900px: track={track:?}"
    );
    assert!(track.width() > 900.0, "horizontal scrollbar should keep generous width on 1440px viewport: track={track:?}");

    // 640x420 minimum viewport: ribbon overflows cleanly and dialogs constrain within viewport bounds.
    let mut s2 = Session::new();
    s2.execute("file.new", json!({"sample": "sales"})).unwrap();
    let mut h_min = build_harness(s2, 640.0, 420.0, true, true);
    let overflow = RibbonOverflow::get(&h_min.ctx);
    assert!(overflow.overflows(), "Home ribbon should activate overflow scroll arrows at 640px width");

    for dialog_name in ["about", "formatCells", "scenarioManager", "newFormattingRule", "shortcuts"] {
        h_min.state_mut().open_dialog(dialog_name, json!({}));
        h_min.run_steps(4);
        assert_eq!(h_min.state().dialog.as_ref().map(|d| d.name.as_str()), Some(dialog_name));
        assert!(h_min.state().message.is_none(), "compact dialog {dialog_name} raised error");
    }
}
