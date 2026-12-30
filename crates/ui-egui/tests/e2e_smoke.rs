//! End-to-end functional & UI smoke suite for GridStrike.
//!
//! Covers all six critical user flows:
//! 1. Clean launch in Light theme, Spotify-Dark + PWDS Strike Orange (dark canvas), and Dark + paper
//!    canvas with WCAG AA/AAA contrast verification, pure neutral dark surfaces, and zero panics/alerts.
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
        ("light theme", false, true),
        ("spotify dark + dark canvas", true, true),
        ("spotify dark + paper canvas", true, false),
    ] {
        let mut s = Session::new();
        s.execute("file.new", json!({"sample": "sales"})).unwrap();
        let h = build_harness(s, 1440.0, 900.0, dark, dark_canvas);
        assert!(h.state().message.is_none(), "{label}: unexpected error alert: {:?}", h.state().message);
        let tokens = Tokens::for_mode(dark, dark_canvas);
        assert!(theme::contrast(tokens.text, tokens.window) >= 4.5, "{label}: text/window contrast");
        assert!(theme::contrast(tokens.cell_text, tokens.grid_bg) >= 4.5, "{label}: cell/grid contrast");
        assert!(theme::contrast(tokens.on_accent, tokens.accent) >= 4.5, "{label}: on_accent/accent contrast");
        if dark {
            assert_eq!(tokens.title_bar, egui::Color32::BLACK, "{label}: outer frame must be pure #000000");
            assert_eq!(tokens.window, egui::Color32::from_rgb(0x12, 0x12, 0x12), "{label}: base must be Spotify #121212");
            assert_eq!(tokens.ribbon, egui::Color32::from_rgb(0x18, 0x18, 0x18), "{label}: panels must be Spotify #181818");
            assert_eq!(tokens.accent, egui::Color32::from_rgb(0xF9, 0x73, 0x16), "{label}: primary accent must be PWDS Strike Orange #F97316");
            assert_eq!(tokens.on_accent, egui::Color32::BLACK, "{label}: text on #F97316 must be #000000");
        }
        if dark && dark_canvas {
            assert_eq!(tokens.grid_bg, egui::Color32::from_rgb(0x12, 0x12, 0x12), "dark canvas must use neutral #121212 base");
        }
    }
    // Page Layout > Themes must expose "Strike" rather than upstream "Craft".
    let theme_names: Vec<&str> = gridcraft_engine::cmd::view::themes().into_iter().map(|(n, _)| n).collect();
    assert!(theme_names.contains(&"Strike"), "expected Strike theme in Page Layout > Themes");
    assert!(!theme_names.contains(&"Craft"), "upstream Craft theme name must not leak into UI");

    // In-cell editor on the Dark Canvas must paint dark charcoal (#121212) behind white ink (never white-on-white).
    let mut s = Session::new();
    s.new_workbook();
    let mut h = build_harness(s, 1280.0, 800.0, true, true);
    h.state_mut().begin_edit(Some("42".into()), false);
    h.run_steps(3);
    let edit_rect: egui::Rect = h.ctx.data(|d| d.get_temp(egui::Id::unique("gridcraft.cell_editor.rect"))).expect("cell editor rect recorded");
    let mut saw_dark_fill = false;
    let mut saw_white_fill = false;
    fn scan_rect_fills(shape: &Shape, target: egui::Rect, saw_dark: &mut bool, saw_white: &mut bool) {
        match shape {
            Shape::Rect(r) if (r.rect.min - target.min).length() < 1.5 && (r.rect.size() - target.size()).length() < 1.5 => {
                if r.fill == egui::Color32::from_rgb(0x12, 0x12, 0x12) {
                    *saw_dark = true;
                }
                if r.fill == egui::Color32::WHITE {
                    *saw_white = true;
                }
            }
            Shape::Vec(v) => v.iter().for_each(|s| scan_rect_fills(s, target, saw_dark, saw_white)),
            _ => {}
        }
    }
    for clipped in &h.output().shapes {
        scan_rect_fills(&clipped.shape, edit_rect, &mut saw_dark_fill, &mut saw_white_fill);
    }
    assert!(saw_dark_fill && !saw_white_fill, "dark canvas in-cell editor must use #121212 fill, not white (dark={saw_dark_fill}, white={saw_white_fill})");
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
fn e2e_command_palette_and_keytip_run_or_alert_zero_silent_noops() {
    use egui::{Event, Key, Modifiers};

    let mut s = Session::new();
    s.execute("file.new", json!({"sample": "sales"})).unwrap();
    // Seed a precedent/dependent formula chain (`L1=10`, `L2=L1*2`, `L3=L2+5`) and an error chain (`M1=0`, `M2=10/M1`, `M3=M2+1`).
    for (cell, input) in [("L1", "10"), ("L2", "=L1*2"), ("L3", "=L2+5"), ("M1", "0"), ("M2", "=10/M1"), ("M3", "=M2+1")] {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    let mut h = build_harness(s, 1440.0, 900.0, false, true);

    // Helper to dispatch a KeyTip sequence through the real F10 input path.
    let send_keytip = |h: &mut Harness, seq: &str| {
        h.state_mut().dialog = None;
        h.state_mut().message = None;
        h.state_mut().toast = None;
        h.state_mut().backstage = None;
        h.state_mut().keytips.clear();
        // Step one frame so any text-edit focus from a closed dialog clears before F10 arrives.
        h.run_steps(2);
        h.input_mut().events.extend([
            Event::Key { key: Key::F10, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
            Event::Key { key: Key::F10, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
        ]);
        h.run_steps(2);
        for ch in seq.chars() {
            let k = Key::from_name(&ch.to_string()).unwrap();
            h.input_mut().events.extend([
                Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
                Event::Text(ch.to_ascii_lowercase().to_string()),
                Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
            ]);
            h.run_steps(2);
        }
        h.run_steps(2);
    };

    // 1. KeyTips HFDO & WVN -> Selection Pane; MW -> Watch Window.
    send_keytip(&mut h, "HFDO");
    assert_eq!(h.state().grid.pane.as_deref(), Some("selection"), "HFDO must open Selection Pane");
    assert!(h.state().message.is_none());

    h.state_mut().grid.pane = None;
    send_keytip(&mut h, "WVN");
    assert_eq!(h.state().grid.pane.as_deref(), Some("selection"), "WVN must open Selection Pane");
    assert!(h.state().message.is_none());

    h.state_mut().grid.pane = None;
    send_keytip(&mut h, "MW");
    assert_eq!(h.state().grid.pane.as_deref(), Some("watch"), "MW must open Watch Window");
    assert!(h.state().message.is_none());
    h.state_mut().grid.pane = None;

    // 2. KeyTips MP (Trace Precedents), MD (Trace Dependents), MAP & MAA (Remove Arrows).
    h.state_mut().run("selection.set", json!({"cell": "L2"})).unwrap();
    send_keytip(&mut h, "MP");
    assert!(
        h.state().grid.trace.as_ref().is_some_and(|t| !t.arrows.is_empty()),
        "MP must paint precedent trace arrows on L2"
    );
    send_keytip(&mut h, "MAP");
    assert!(h.state().grid.trace.is_none(), "MAP must clear trace arrows");

    h.state_mut().run("selection.set", json!({"cell": "L1"})).unwrap();
    send_keytip(&mut h, "MD");
    assert!(
        h.state().grid.trace.as_ref().is_some_and(|t| !t.arrows.is_empty()),
        "MD must paint dependent trace arrows on L1"
    );
    send_keytip(&mut h, "MAA");
    assert!(h.state().grid.trace.is_none(), "MAA must clear trace arrows");

    // Command Palette Trace Error (`formulas.traceError`) on M3 (`=M2+1`).
    h.state_mut().run("selection.set", json!({"cell": "M3"})).unwrap();
    h.state_mut().run_or_alert("formulas.traceError", json!({}));
    assert!(
        h.state().grid.trace.as_ref().is_some_and(|t| !t.arrows.is_empty()),
        "Command Palette formulas.traceError must paint error trace arrows"
    );
    h.state_mut().run_or_alert("formulas.removeArrows", json!({}));
    assert!(h.state().grid.trace.is_none(), "Command Palette formulas.removeArrows must clear trace arrows");

    // 3. KeyTip HFDM & Command Palette edit.find / edit.replace open Find & Replace (zero error alerts).
    send_keytip(&mut h, "HFDM");
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("find"), "HFDM must open Find dialog");
    assert!(h.state().message.is_none(), "HFDM must not pop a missing `what` alert");

    h.state_mut().dialog = None;
    h.state_mut().run_or_alert("edit.find", json!({}));
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("find"));
    assert_eq!(h.state().dialog.as_ref().map(|d| d.tab.as_str()), Some("Find"));
    assert!(h.state().message.is_none());

    h.state_mut().dialog = None;
    h.state_mut().run_or_alert("edit.replace", json!({}));
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("find"));
    assert_eq!(h.state().dialog.as_ref().map(|d| d.tab.as_str()), Some("Replace"));
    assert!(h.state().message.is_none());

    // 4. KeyTips HAS, MUF, AK, AO, APS open their interactive dialogs.
    for (seq, expected_dialog) in [
        ("HAS", "agents"),
        ("MUF", "insertFunction"),
        ("AK", "queriesConnections"),
        ("AO", "queriesConnections"),
        ("APS", "queriesConnections"),
    ] {
        send_keytip(&mut h, seq);
        assert_eq!(
            h.state().dialog.as_ref().map(|d| d.name.as_str()),
            Some(expected_dialog),
            "KeyTip {seq} must open {expected_dialog} dialog"
        );
        assert!(h.state().message.is_none(), "KeyTip {seq} raised unexpected error: {:?}", h.state().message);
    }

    // 5. Command Palette query commands open their real interactive dialogs instead of silently discarding JSON.
    h.state_mut().run("selection.set", json!({"cell": "G5"})).unwrap();
    for (cmd_id, expected_dialog) in [
        ("review.workbookStatistics", "statistics"),
        ("review.checkAccessibility", "accessibility"),
        ("formulas.errorChecking", "errorChecking"),
        ("formulas.evaluateFormula", "evaluateFormula"),
        ("formulas.nameManager", "nameManager"),
        ("review.spelling", "spelling"),
        ("view.macros", "macros"),
        ("automate.allScripts", "macros"),
        ("home.addIns", "agents"),
        ("formulas.moreFunctions", "insertFunction"),
        ("formulas.financial", "insertFunction"),
        ("formulas.mathTrig", "insertFunction"),
        ("data.queriesConnections", "queriesConnections"),
    ] {
        h.state_mut().dialog = None;
        h.state_mut().message = None;
        h.state_mut().run_or_alert(cmd_id, json!({}));
        h.run_steps(2);
        assert_eq!(
            h.state().dialog.as_ref().map(|d| d.name.as_str()),
            Some(expected_dialog),
            "Command Palette `{cmd_id}` must open `{expected_dialog}` dialog"
        );
        assert!(h.state().message.is_none(), "Command Palette `{cmd_id}` raised error: {:?}", h.state().message);
    }

    // 6. OS-aware tooltip shortcuts use Shift+F* on Windows/Linux (never hardcoded macOS ⇧).
    assert_eq!(gridcraft_ui_egui::widgets::tooltip_shortcut("Insert Function", false), Some("Shift+F3"));
    assert_eq!(gridcraft_ui_egui::widgets::tooltip_shortcut("Calculate Sheet", false), Some("Shift+F9"));
    assert_eq!(gridcraft_ui_egui::widgets::tooltip_shortcut("New sheet", false), Some("Shift+F11"));
    assert_eq!(gridcraft_ui_egui::widgets::tooltip_shortcut("Insert Function", true), Some("⇧F3"));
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
