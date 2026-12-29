//! User-facing interactive inspector dialogs (Workbook Statistics, Accessibility, Error Checking,
//! Evaluate Formula, Action Journal, Agent Control, Keyboard Shortcuts) and plain-language sheet /
//! header-footer / progressive-disclosure form renderers.

use egui::{RichText, ScrollArea, Stroke, Ui, vec2};
use serde_json::{Value as Json, json};

use super::show::{ok_cancel, ok_cancel_enabled};
use super::{Dialog, SheetApp};
use crate::theme::{self, Tokens};

/// Workbook Statistics: structured current-sheet and whole-workbook summary with clickable jump
/// to the end-of-sheet cell, Refresh and Copy Summary.
pub(super) fn statistics(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    if d.result.is_none() {
        d.result = app.session.run("review.workbookStatistics", json!({})).ok();
    }
    let Some(data) = d.result.clone() else {
        ui.label(lang.tr("No active workbook."));
        return;
    };
    let sh = &data["sheet"];
    let wb = &data["workbook"];
    let sheet_name = sh["name"].as_str().unwrap_or("Sheet1").to_string();
    let end_cell = sh["endOfSheet"].as_str().unwrap_or("A1").to_string();

    ui.label(RichText::new(format!("{} — {sheet_name}", lang.tr("Current Sheet"))).font(theme::ui_bold(13.5)).color(t.text));
    ui.add_space(4.0);
    egui::Frame::NONE
        .fill(t.window)
        .corner_radius(6.0)
        .inner_margin(10.0)
        .stroke(Stroke::new(1.0, t.ribbon_border))
        .show(ui, |ui| {
            egui::Grid::new("stats_sheet_grid").num_columns(2).spacing(vec2(24.0, 6.0)).striped(true).show(ui, |ui| {
                ui.label(RichText::new(lang.tr("End of sheet")).color(t.text_dim));
                if ui.link(RichText::new(&end_cell).strong()).on_hover_text("Jump to last used cell").clicked() {
                    let _ = app.run("selection.set", json!({"cell": end_cell}));
                    app.grid.ensure_visible = true;
                }
                ui.end_row();
                for (label, key) in [
                    ("Cells with data", "cellsWithData"),
                    ("Formulas", "formulas"),
                    ("Tables", "tables"),
                    ("Charts", "charts"),
                    ("Comments & notes", "comments"),
                ] {
                    ui.label(RichText::new(lang.tr(label)).color(t.text_dim));
                    ui.label(RichText::new(sh[key].as_u64().unwrap_or(0).to_string()).strong());
                    ui.end_row();
                }
            });
        });

    ui.add_space(10.0);
    ui.label(RichText::new(lang.tr("Entire Workbook")).font(theme::ui_bold(13.5)).color(t.text));
    ui.add_space(4.0);
    egui::Frame::NONE
        .fill(t.window)
        .corner_radius(6.0)
        .inner_margin(10.0)
        .stroke(Stroke::new(1.0, t.ribbon_border))
        .show(ui, |ui| {
            egui::Grid::new("stats_wb_grid").num_columns(2).spacing(vec2(24.0, 6.0)).striped(true).show(ui, |ui| {
                for (label, key) in [
                    ("Worksheets", "sheets"),
                    ("Cells with data", "cellsWithData"),
                    ("Tables", "tables"),
                    ("Charts", "charts"),
                    ("Defined names", "names"),
                ] {
                    ui.label(RichText::new(lang.tr(label)).color(t.text_dim));
                    ui.label(RichText::new(wb[key].as_u64().unwrap_or(0).to_string()).strong());
                    ui.end_row();
                }
            });
        });

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.button(lang.tr("Refresh")).clicked() {
            d.result = app.session.run("review.workbookStatistics", json!({})).ok();
        }
        if ui.button(lang.tr("Copy Summary")).clicked() {
            let summary = format!(
                "Workbook Statistics — {sheet_name}\n\
                 Current Sheet: End {end_cell}, Data cells {}, Formulas {}, Tables {}, Charts {}, Comments {}\n\
                 Workbook: Sheets {}, Data cells {}, Tables {}, Charts {}, Names {}",
                sh["cellsWithData"].as_u64().unwrap_or(0),
                sh["formulas"].as_u64().unwrap_or(0),
                sh["tables"].as_u64().unwrap_or(0),
                sh["charts"].as_u64().unwrap_or(0),
                sh["comments"].as_u64().unwrap_or(0),
                wb["sheets"].as_u64().unwrap_or(0),
                wb["cellsWithData"].as_u64().unwrap_or(0),
                wb["tables"].as_u64().unwrap_or(0),
                wb["charts"].as_u64().unwrap_or(0),
                wb["names"].as_u64().unwrap_or(0),
            );
            ui.ctx().copy_text(summary);
            app.toast = Some(("Workbook statistics copied.".into(), crate::now_ms()));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

/// Accessibility Checker: actionable list of findings with Go to Sheet, Rename Sheet… and Selection Pane actions.
pub(super) fn accessibility(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    if d.result.is_none() {
        d.result = app.session.run("review.checkAccessibility", json!({})).ok();
    }
    let issues = d.result.as_ref().and_then(Json::as_array).cloned().unwrap_or_default();
    if issues.is_empty() {
        egui::Frame::NONE
            .fill(t.accent_soft)
            .corner_radius(6.0)
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.label(RichText::new("No accessibility issues found in this workbook.").strong().color(t.text));
                ui.label(RichText::new("Sheets have meaningful names and objects carry descriptive alt text.").small().color(t.text_dim));
            });
    } else {
        ui.label(RichText::new(format!("{} accessibility {} found", issues.len(), if issues.len() == 1 { "issue" } else { "issues" })).strong().color(t.text));
        ui.add_space(6.0);
        let mut jump_sheet: Option<String> = None;
        let mut rename_sheet: Option<String> = None;
        let mut open_selection_pane = false;
        ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
            for item in &issues {
                let sheet = item["sheet"].as_str().unwrap_or("").to_string();
                let issue = item["issue"].as_str().unwrap_or("Accessibility warning").to_string();
                let object = item.get("object").and_then(Json::as_str).map(str::to_string);
                let count = item.get("count").and_then(Json::as_u64);
                egui::Frame::NONE
                    .fill(t.window)
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .stroke(Stroke::new(1.0, t.ribbon_border))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&issue).strong().color(t.text));
                            if let Some(n) = count {
                                ui.label(RichText::new(format!("({n})")).small().color(t.text_dim));
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if !sheet.is_empty() {
                                ui.label(RichText::new(format!("Sheet: {sheet}")).small().color(t.text_dim));
                            }
                            if let Some(obj) = &object {
                                ui.label(RichText::new(format!("· Object: {obj}")).small().color(t.text_dim));
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if !sheet.is_empty() && ui.small_button("Go to Sheet").clicked() {
                                jump_sheet = Some(sheet.clone());
                            }
                            if issue.to_ascii_lowercase().contains("default sheet name") && !sheet.is_empty() && ui.small_button("Rename Sheet…").clicked() {
                                rename_sheet = Some(sheet.clone());
                            }
                            if object.is_some() && ui.small_button("Selection Pane").clicked() {
                                jump_sheet = Some(sheet.clone());
                                open_selection_pane = true;
                            }
                        });
                    });
                ui.add_space(6.0);
            }
        });
        if let Some(name) = jump_sheet {
            let _ = app.run("sheet.activate", json!({"sheet": name}));
        }
        if let Some(name) = rename_sheet {
            let _ = app.run("sheet.activate", json!({"sheet": name}));
            *open = false;
            app.open_dialog("renameSheet", json!({}));
        }
        if open_selection_pane {
            app.grid.pane = Some("selection".into());
        }
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.button(lang.tr("Re-check")).clicked() {
            d.result = app.session.run("review.checkAccessibility", json!({})).ok();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

fn explain_formula_error(code: &str) -> &'static str {
    match code {
        "#DIV/0!" => "A formula divides by zero or an empty cell.",
        "#VALUE!" => "A formula uses the wrong type of value or argument.",
        "#REF!" => "A formula references a cell or range that was deleted or moved out of bounds.",
        "#NAME?" => "GridStrike did not recognize a function name or defined range name.",
        "#NUM!" => "A numeric calculation overflowed or received an invalid numeric domain.",
        "#N/A" => "A lookup function could not find a matching value.",
        "#NULL!" => "An intersection of two ranges does not overlap.",
        "#SPILL!" => "A dynamic array result is blocked by non-empty cells in the spill area.",
        "#CALC!" => "A calculation error occurred (for example, an empty array result).",
        _ => "This formula evaluates to an error value.",
    }
}

/// Jump selection to a `(sheet, cell)` target and ensure it is visible.
fn jump_to_sheet_cell(app: &mut SheetApp, sheet: &str, cell: &str) {
    if !sheet.is_empty() {
        let _ = app.run("sheet.activate", json!({"sheet": sheet}));
    }
    if !cell.is_empty() {
        let _ = app.run("selection.set", json!({"cell": cell}));
        app.grid.ensure_visible = true;
    }
}

/// Error Checking: step-through formula error & circular reference inspector with Jump, Edit,
/// Trace Error, Evaluate Formula and Re-check controls.
pub(super) fn error_checking(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    if d.result.is_none() {
        d.result = app.session.run("formulas.errorChecking", json!({})).ok();
    }
    let data = d.result.clone().unwrap_or(Json::Null);
    let errors = data["errors"].as_array().cloned().unwrap_or_default();
    let circular = data["circular"].as_array().cloned().unwrap_or_default();

    if errors.is_empty() && circular.is_empty() {
        egui::Frame::NONE
            .fill(t.accent_soft)
            .corner_radius(6.0)
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.label(RichText::new("Error check complete.").strong().color(t.text));
                ui.label(RichText::new("No formula errors or circular references were found on this workbook.").small().color(t.text_dim));
            });
    } else {
        if !circular.is_empty() {
            egui::Frame::NONE
                .fill(t.notice_warn_bg)
                .corner_radius(6.0)
                .inner_margin(8.0)
                .stroke(Stroke::new(1.0, t.notice_warn_border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("Circular references ({})", circular.len())).strong().color(t.text));
                    ui.horizontal_wrapped(|ui| {
                        for item in &circular {
                            if let Some(target) = item.as_str()
                                && ui.small_button(target).clicked()
                            {
                                let (sh, cell) = target.rsplit_once('!').unwrap_or(("", target));
                                jump_to_sheet_cell(app, sh.trim_matches('\''), cell);
                            }
                        }
                    });
                });
            ui.add_space(6.0);
        }

        if !errors.is_empty() {
            d.list_index = d.list_index.min(errors.len().saturating_sub(1));
            if let Some(cur) = errors.get(d.list_index) {
                let sheet = cur["sheet"].as_str().unwrap_or("").to_string();
                let cell = cur["cell"].as_str().unwrap_or("").to_string();
                let code = cur["error"].as_str().unwrap_or("#ERROR").to_string();
                let formula = cur["formula"].as_str().unwrap_or("").to_string();

                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Error {} of {}", d.list_index + 1, errors.len())).strong().color(t.text));
                    ui.label(RichText::new(format!("· {sheet}!{cell}")).color(t.text_dim));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&code).strong().color(t.danger));
                    });
                });
                ui.add_space(4.0);
                egui::Frame::NONE
                    .fill(t.window)
                    .corner_radius(6.0)
                    .inner_margin(10.0)
                    .stroke(Stroke::new(1.0, t.ribbon_border))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(explain_formula_error(&code)).color(t.text));
                        if !formula.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(&formula).monospace().color(t.text));
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(d.list_index > 0, egui::Button::new("Previous")).clicked() {
                        d.list_index = d.list_index.saturating_sub(1);
                    }
                    if ui.add_enabled(d.list_index + 1 < errors.len(), egui::Button::new("Next")).clicked() {
                        d.list_index = (d.list_index + 1).min(errors.len().saturating_sub(1));
                    }
                    if ui.button("Go to Cell").clicked() {
                        jump_to_sheet_cell(app, &sheet, &cell);
                    }
                    if ui.button("Edit in Formula Bar").clicked() {
                        jump_to_sheet_cell(app, &sheet, &cell);
                        *open = false;
                        app.begin_edit(None, false);
                    }
                    if ui.button("Trace Error").clicked() {
                        jump_to_sheet_cell(app, &sheet, &cell);
                        match app.run("formulas.traceError", json!({})) {
                            Ok(r) if r["arrows"].as_array().is_some_and(|a| !a.is_empty()) => {
                                app.grid.trace = crate::grid::Trace::new(app, r);
                                *open = false;
                                app.toast = Some((format!("Tracing error precedents for {sheet}!{cell}."), crate::now_ms()));
                            }
                            Ok(_) => {
                                app.toast = Some((format!("No traceable formula precedents for {sheet}!{cell}."), crate::now_ms()));
                            }
                            Err(e) => {
                                app.message = Some(("GridStrike".into(), crate::clean_error(&e)));
                            }
                        }
                    }
                    if ui.button("Evaluate…").clicked() {
                        jump_to_sheet_cell(app, &sheet, &cell);
                        app.open_dialog("evaluateFormula", json!({}));
                    }
                });
            }

            if errors.len() > 1 {
                ui.add_space(8.0);
                ui.separator();
                ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                    for (i, err) in errors.iter().enumerate() {
                        let sheet = err["sheet"].as_str().unwrap_or("");
                        let cell = err["cell"].as_str().unwrap_or("");
                        let code = err["error"].as_str().unwrap_or("");
                        let formula = err["formula"].as_str().unwrap_or("");
                        let label = format!("{sheet}!{cell}  {code}  {formula}");
                        if ui.selectable_label(i == d.list_index, label).clicked() {
                            d.list_index = i;
                            jump_to_sheet_cell(app, sheet, cell);
                        }
                    }
                });
            }
        }
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.button(lang.tr("Re-check")).clicked() {
            d.result = app.session.run("formulas.errorChecking", json!({})).ok();
            d.list_index = 0;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

fn format_eval_number(n: f64) -> String {
    if !n.is_finite() {
        return n.to_string();
    }
    let neg = n < 0.0;
    let abs = n.abs();
    let raw = if abs.fract() == 0.0 && abs < 1e15 {
        format!("{:.0}", abs)
    } else {
        let s = format!("{abs:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (raw.as_str(), None),
    };
    let mut with_commas = String::with_capacity(int_part.len() + int_part.len() / 3 + 2);
    if neg {
        with_commas.push('-');
    }
    for (idx, ch) in int_part.chars().enumerate() {
        if idx > 0 && (int_part.len() - idx) % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    if let Some(frac) = frac_part {
        with_commas.push('.');
        with_commas.push_str(frac);
    }
    with_commas
}

fn format_eval_value(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        Json::Null => "(empty)".into(),
        Json::Bool(b) => if *b { "TRUE".into() } else { "FALSE".into() },
        Json::Number(n) => n.as_f64().map(format_eval_number).unwrap_or_else(|| n.to_string()),
        Json::Array(rows) => {
            if rows.is_empty() {
                return "{}".into();
            }
            if rows.iter().all(Json::is_array) {
                let row_strs: Vec<String> = rows
                    .iter()
                    .filter_map(Json::as_array)
                    .map(|row| row.iter().map(format_eval_value).collect::<Vec<_>>().join(", "))
                    .collect();
                format!("{{{}}}", row_strs.join("; "))
            } else {
                let items: Vec<String> = rows.iter().map(format_eval_value).collect();
                format!("{{{}}}", items.join(", "))
            }
        }
        other => other.to_string(),
    }
}

/// Evaluate Formula: step-by-step evaluator with Step Back, Evaluate Next, Show All, Restart and Refresh.
pub(super) fn evaluate_formula(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let active_cell = d.values.get("cell").and_then(Json::as_str).unwrap_or("A1").to_string();

    if let Some(data) = d.result.clone() {
        let formula = data["formula"].as_str().unwrap_or("").to_string();
        let steps = data["steps"].as_array().cloned().unwrap_or_default();
        let final_val = format_eval_value(&data["result"]);
        let total = steps.len();
        d.list_index = d.list_index.min(total);

        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Reference: {active_cell}")).strong().color(t.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let status = if d.list_index >= total {
                    format!("Final result ({total} {})", if total == 1 { "step" } else { "steps" })
                } else {
                    format!("Step {} of {total}", d.list_index + 1)
                };
                ui.label(RichText::new(status).small().color(t.text_dim));
            });
        });
        ui.add_space(4.0);
        egui::Frame::NONE
            .fill(t.input_bg)
            .corner_radius(6.0)
            .inner_margin(10.0)
            .stroke(Stroke::new(1.0, t.input_border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&formula).monospace().color(t.text));
            });

        ui.add_space(8.0);
        if let Some(step) = steps.get(d.list_index) {
            let expr = step["expression"].as_str().unwrap_or("");
            let val = format_eval_value(&step["value"]);
            egui::Frame::NONE
                .fill(t.window)
                .corner_radius(6.0)
                .inner_margin(10.0)
                .stroke(Stroke::new(1.0, t.ribbon_border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Evaluating expression").small().color(t.text_dim));
                    ui.label(RichText::new(expr).monospace().strong().color(t.accent));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Result:").color(t.text_dim));
                        ui.label(RichText::new(val).monospace().strong().color(t.text));
                    });
                });
        } else {
            egui::Frame::NONE
                .fill(t.accent_soft)
                .corner_radius(6.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Final evaluated result").small().color(t.text_dim));
                    ui.label(RichText::new(&final_val).font(theme::ui_bold(15.0)).color(t.text));
                });
        }

        if !steps.is_empty() {
            ui.add_space(8.0);
            ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                egui::Grid::new("eval_steps_grid").num_columns(3).spacing(vec2(12.0, 4.0)).striped(true).show(ui, |ui| {
                    ui.strong("#");
                    ui.strong("Expression");
                    ui.strong("Value");
                    ui.end_row();
                    let shown = (d.list_index + 1).min(total);
                    for (i, st) in steps.iter().take(shown).enumerate() {
                        let current = i == d.list_index;
                        let col = if current { t.accent } else { t.text };
                        ui.label(RichText::new((i + 1).to_string()).color(t.text_dim));
                        ui.label(RichText::new(st["expression"].as_str().unwrap_or("")).monospace().color(col));
                        ui.label(RichText::new(format_eval_value(&st["value"])).monospace().color(col));
                        ui.end_row();
                    }
                });
            });
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let next_btn = egui::Button::new(RichText::new("Evaluate Next").color(t.on_accent)).fill(t.accent);
            if ui.add_enabled(d.list_index < total, next_btn).clicked() {
                d.list_index = (d.list_index + 1).min(total);
            }
            if ui.add_enabled(d.list_index > 0, egui::Button::new("Step Back")).clicked() {
                d.list_index = d.list_index.saturating_sub(1);
            }
            if ui.add_enabled(d.list_index > 0, egui::Button::new("Restart")).clicked() {
                d.list_index = 0;
            }
            ui.menu_button("More", |ui| {
                if ui.add_enabled(d.list_index < total, egui::Button::new("Show Final Result")).clicked() {
                    d.list_index = total;
                    ui.close();
                }
                if ui.button("Refresh Active Cell").clicked() {
                    refresh_evaluate_formula(app, d);
                    ui.close();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(lang.tr("Close")).clicked() {
                    *open = false;
                }
            });
        });
    } else {
        egui::Frame::NONE
            .fill(t.window)
            .corner_radius(6.0)
            .inner_margin(12.0)
            .stroke(Stroke::new(1.0, t.ribbon_border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("Cell {active_cell} does not contain a formula.")).strong().color(t.text));
                ui.add_space(4.0);
                ui.label(RichText::new("Select a cell containing a formula (starting with =), then click Refresh to step through its calculation.").color(t.text_dim));
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button(lang.tr("Refresh")).clicked() {
                refresh_evaluate_formula(app, d);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(lang.tr("Close")).clicked() {
                    *open = false;
                }
            });
        });
    }
}

fn refresh_evaluate_formula(app: &mut SheetApp, d: &mut Dialog) {
    let active = app.session.active().map(|doc| doc.selection.active.a1()).unwrap_or_else(|| "A1".into());
    d.values.insert("cell".into(), json!(active));
    d.result = app.session.run("formulas.evaluateFormula", json!({})).ok();
    d.list_index = 0;
}

/// Action Journal: searchable, copyable, clearable, and replayable command log.
pub(super) fn journal(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut d.search).desired_width((ui.available_width() - 160.0).max(140.0)).hint_text("Filter commands…"));
        if !d.search.is_empty() && ui.small_button("Clear filter").clicked() {
            d.search.clear();
        }
    });
    ui.add_space(4.0);
    let q = d.search.trim().to_ascii_lowercase();
    let total = app.session.journal.len();
    let filtered: Vec<(String, Json)> = app
        .session
        .journal
        .iter()
        .rev()
        .filter(|(id, p)| q.is_empty() || id.to_ascii_lowercase().contains(&q) || p.to_string().to_ascii_lowercase().contains(&q))
        .take(500)
        .cloned()
        .collect();

    ui.label(RichText::new(format!("Showing {} of {total} session commands (most recent first)", filtered.len())).small().color(t.text_dim));
    ui.add_space(4.0);

    let mut replay: Option<(String, Json)> = None;
    if filtered.is_empty() {
        egui::Frame::NONE.fill(t.window).corner_radius(6.0).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(if total == 0 { "No commands have been recorded in this session yet." } else { "No recorded commands match your filter." }).color(t.text_dim));
        });
    } else {
        ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
            egui::Grid::new("journal_grid").num_columns(3).spacing(vec2(10.0, 4.0)).striped(true).show(ui, |ui| {
                ui.strong("Command");
                ui.strong("Parameters");
                ui.strong("Action");
                ui.end_row();
                for (id, p) in &filtered {
                    ui.label(RichText::new(id).monospace().color(t.text));
                    let summary = p.to_string();
                    let clipped = if summary.chars().count() > 54 {
                        format!("{}…", summary.chars().take(54).collect::<String>())
                    } else {
                        summary.clone()
                    };
                    ui.label(RichText::new(clipped).monospace().small().color(t.text_dim)).on_hover_text(summary);
                    if ui.small_button("Replay").clicked() {
                        replay = Some((id.clone(), p.clone()));
                    }
                    ui.end_row();
                }
            });
        });
    }
    if let Some((id, p)) = replay {
        app.run_or_alert(&id, p);
        app.toast = Some((format!("Replayed {id}"), crate::now_ms()));
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.add_enabled(!filtered.is_empty(), egui::Button::new("Copy Log")).clicked() {
            let text = filtered.iter().map(|(id, p)| format!("{id} {p}")).collect::<Vec<_>>().join("\n");
            ui.ctx().copy_text(text);
            app.toast = Some(("Action journal copied.".into(), crate::now_ms()));
        }
        if ui.add_enabled(total > 0, egui::Button::new("Clear Journal")).clicked() {
            app.session.journal.clear();
            app.toast = Some(("Action journal cleared.".into(), crate::now_ms()));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

/// Agent Control: live automation/control-channel status, copyable CLI snippets and quick jumps.
pub(super) fn agents(app: &mut SheetApp, ui: &mut Ui, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let cmd_count = gridcraft_engine::command_specs().len();
    let journal_count = app.session.journal.len();

    #[cfg(not(target_arch = "wasm32"))]
    let live_info = app.agents.as_ref().map(|a| (a.allowed(), a.settings().control_port, a.status().clone()));
    #[cfg(target_arch = "wasm32")]
    let live_info: Option<(bool, u16, ())> = None;

    egui::Frame::NONE
        .fill(t.window)
        .corner_radius(6.0)
        .inner_margin(10.0)
        .stroke(Stroke::new(1.0, t.ribbon_border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Control Channel Status").strong().color(t.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (badge, color) = match &live_info {
                        Some((true, port, _)) => (format!("Listening (port {port})"), t.accent),
                        _ => ("Standby (launch with --control)".into(), t.text_dim),
                    };
                    ui.label(RichText::new(badge).strong().color(color));
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{cmd_count} engine commands registered · {journal_count} actions recorded in this session."
                ))
                .small()
                .color(t.text_dim),
            );
        });

    ui.add_space(8.0);
    ui.label(RichText::new("Automation Commands").strong().color(t.text));
    ui.add_space(4.0);
    for (desc, cmd) in [
        ("Start GridStrike with the loopback JSON-lines control channel:", "gridstrike --control 7979"),
        ("Bridge an MCP client to this running desktop window:", "gridcraft-cli mcp --connect 7979"),
        ("Run GridStrike's engine as a headless local MCP server:", "gridcraft-cli mcp"),
    ] {
        ui.label(RichText::new(desc).small().color(t.text_dim));
        ui.horizontal(|ui| {
            egui::Frame::NONE
                .fill(t.input_bg)
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .stroke(Stroke::new(1.0, t.input_border))
                .show(ui, |ui| {
                    ui.label(RichText::new(cmd).monospace().color(t.text));
                });
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(cmd.to_string());
                app.toast = Some((format!("Copied: {cmd}"), crate::now_ms()));
            }
        });
        ui.add_space(4.0);
    }

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("Command Palette…").clicked() {
            *open = false;
            app.open_dialog("commandSearch", json!({}));
        }
        if ui.button("Action Journal…").clicked() {
            *open = false;
            app.open_dialog("journal", json!({}));
        }
        if ui.button("File › Options").clicked() {
            *open = false;
            app.open_backstage(crate::backstage::Page::Options);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

/// Keyboard Shortcuts & Quick Start guide (F1 / Automate › Keyboard Shortcuts).
pub(super) fn shortcuts(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
    let m = if mac { "⌘" } else { "Ctrl+" };

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut d.search)
                .desired_width((ui.available_width() - 90.0).max(160.0))
                .hint_text("Filter shortcuts (e.g. sum, freeze, undo, format)…"),
        );
        if !d.search.is_empty() && ui.small_button("Clear").clicked() {
            d.search.clear();
        }
    });
    ui.add_space(6.0);

    let sections: [(&str, Vec<(String, &str)>); 5] = [
        (
            "Navigation & Selection",
            vec![
                (format!("{m}Arrows"), "Jump to the edge of the current data region"),
                (format!("{m}Home / {m}End"), "Jump to cell A1 / last used cell"),
                ("Shift+Space / Ctrl+Space".into(), "Select entire row / entire column"),
                (format!("{m}G  or  F5"), "Open Go To dialog"),
                ("Alt then ribbon letter".into(), "Activate Excel-compatible KeyTips"),
            ],
        ),
        (
            "Editing & Data",
            vec![
                ("F2".into(), "Edit active cell in place"),
                (format!("{m}Z / {m}Y"), "Undo / Redo"),
                (format!("{m}D / {m}R"), "Fill Down / Fill Right"),
                (format!("{m}E"), "Flash Fill pattern from adjacent column"),
                (format!("{m}T"), "Convert range into a structured Table"),
                (format!("{m}Shift+L"), "Toggle AutoFilter dropdowns"),
            ],
        ),
        (
            "Formulas & Auditing",
            vec![
                (if mac { "⌘⇧T".into() } else { "Alt+=".into() }, "Insert AutoSum formula"),
                ("Shift+F3".into(), "Insert Function wizard"),
                (format!("{m}`"), "Toggle Show Formulas on active sheet"),
                ("F9 / Shift+F9".into(), "Calculate Workbook / Calculate Active Sheet"),
                ("Ctrl+[ / Ctrl+]".into(), "Select formula precedents / dependents"),
            ],
        ),
        (
            "Formatting",
            vec![
                (format!("{m}1"), "Open Format Cells dialog"),
                (format!("{m}B / {m}I / {m}U"), "Bold / Italic / Underline"),
                ("Ctrl+Shift+$ / % / !".into(), "Currency / Percentage / Number format"),
                (format!("{m}K"), "Insert or edit Hyperlink"),
            ],
        ),
        (
            "Sheets, Files & Workspace",
            vec![
                ("Shift+F11".into(), "Insert new worksheet"),
                (format!("{m}S / {m}Shift+S"), "Save / Save As"),
                (format!("{m}F / {m}H"), "Find / Find & Replace"),
                (format!("{m}Shift+P"), "Open Command Palette (search any command)"),
                ("F1".into(), "Open this Keyboard Shortcuts & Quick Start guide"),
            ],
        ),
    ];

    let q = d.search.trim().to_ascii_lowercase();
    let scroll_h = (ui.ctx().content_rect().height() - 210.0).clamp(130.0, 300.0);
    ScrollArea::vertical().max_height(scroll_h).show(ui, |ui| {
        for (heading, rows) in &sections {
            let matching: Vec<&(String, &str)> = rows
                .iter()
                .filter(|(k, desc)| q.is_empty() || k.to_ascii_lowercase().contains(&q) || desc.to_ascii_lowercase().contains(&q) || heading.to_ascii_lowercase().contains(&q))
                .collect();
            if matching.is_empty() {
                continue;
            }
            ui.label(RichText::new(*heading).font(theme::ui_bold(13.0)).color(t.accent));
            ui.add_space(2.0);
            egui::Grid::new(("shortcuts_sec", *heading))
                .num_columns(2)
                .min_col_width(175.0)
                .spacing(vec2(16.0, 4.0))
                .striped(true)
                .show(ui, |ui| {
                for (keys, desc) in matching {
                    ui.label(RichText::new(keys).monospace().strong().color(t.text));
                    ui.label(RichText::new(*desc).color(t.text));
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
        }
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.button("Command Palette…").clicked() {
            *open = false;
            app.open_dialog("commandSearch", json!({}));
        }
        if ui.button("Sample Workbooks…").clicked() {
            *open = false;
            app.open_dialog("start", json!({}));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang.tr("Close")).clicked() {
                *open = false;
            }
        });
    });
}

/// Plain-language Move or Copy Sheet dialog using a selectable sheet list instead of a 0-based number.
pub(super) fn move_sheet(app: &SheetApp, ui: &mut Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let sheets: Vec<String> = app.session.active().map(|doc| doc.wb.sheets.iter().map(|s| s.name.clone()).collect()).unwrap_or_default();
    let mut to = d.values.get("to").and_then(Json::as_u64).unwrap_or(0) as usize;
    let mut copy = d.values.get("copy").and_then(Json::as_bool).unwrap_or(false);

    ui.label(RichText::new(lang.tr("Before sheet:")).color(t.text));
    ui.add_space(4.0);
    egui::Frame::NONE
        .fill(t.input_bg)
        .corner_radius(4.0)
        .inner_margin(6.0)
        .stroke(Stroke::new(1.0, t.input_border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for (i, name) in sheets.iter().enumerate() {
                    if ui.selectable_label(to == i, name).clicked() {
                        to = i;
                    }
                }
                if ui.selectable_label(to >= sheets.len(), lang.tr("(move to end)")).clicked() {
                    to = sheets.len();
                }
            });
        });
    ui.add_space(6.0);
    ui.checkbox(&mut copy, lang.tr("Create a copy"));
    d.values.insert("to".into(), json!(to));
    d.values.insert("copy".into(), json!(copy));
    ok_cancel(ui, confirm, open);
}

/// Plain-language Unhide Sheet dialog using a selectable list of hidden sheets instead of typing by memory.
pub(super) fn unhide_sheet(app: &SheetApp, ui: &mut Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let hidden: Vec<String> = d
        .values
        .get("hiddenSheets")
        .and_then(Json::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_else(|| {
            app.session
                .active()
                .map(|doc| {
                    doc.wb
                        .sheets
                        .iter()
                        .filter(|s| s.visibility == gridcraft_engine::model::Visibility::Hidden)
                        .map(|s| s.name.clone())
                        .collect()
                })
                .unwrap_or_default()
        });
    let mut selected = d.values.get("sheet").and_then(Json::as_str).unwrap_or("").to_string();
    if selected.is_empty()
        && let Some(first) = hidden.first()
    {
        selected = first.clone();
    }

    ui.label(RichText::new(lang.tr("Select a hidden sheet to unhide:")).color(t.text));
    ui.add_space(4.0);
    if hidden.is_empty() {
        ui.label(RichText::new("There are no hidden sheets in this workbook.").italics().color(t.text_dim));
    } else {
        egui::Frame::NONE
            .fill(t.input_bg)
            .corner_radius(4.0)
            .inner_margin(6.0)
            .stroke(Stroke::new(1.0, t.input_border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    for name in &hidden {
                        let resp = ui.selectable_label(selected == *name, name);
                        if resp.clicked() {
                            selected = name.clone();
                        }
                        if resp.double_clicked() {
                            selected = name.clone();
                            *confirm = true;
                        }
                    }
                });
            });
    }
    d.values.insert("sheet".into(), json!(selected));
    ok_cancel_enabled(ui, confirm, open, !hidden.is_empty() && !selected.is_empty());
}

fn split_hf_sections(raw: &str) -> (String, String, String) {
    let mut left = String::new();
    let mut center = String::new();
    let mut right = String::new();
    // Default unprefixed text belongs to center, matching Excel's convention.
    let mut cur = 'C';
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '&'
            && let Some(&next) = chars.peek()
            && matches!(next, 'L' | 'C' | 'R' | 'l' | 'c' | 'r')
        {
            chars.next();
            cur = next.to_ascii_uppercase();
            continue;
        }
        match cur {
            'L' => left.push(ch),
            'R' => right.push(ch),
            _ => center.push(ch),
        }
    }
    (left, center, right)
}

fn join_hf_sections(left: &str, center: &str, right: &str) -> String {
    let mut out = String::new();
    if !left.is_empty() {
        out.push_str("&L");
        out.push_str(left);
    }
    if !center.is_empty() {
        out.push_str("&C");
        out.push_str(center);
    }
    if !right.is_empty() {
        out.push_str("&R");
        out.push_str(right);
    }
    out
}

/// Plain-language Header & Footer dialog with Left / Center / Right sections and one-click token buttons.
pub(super) fn header_footer(ui: &mut Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let mut active_slot = d.values.get("_hfSlot").and_then(Json::as_str).unwrap_or("h_center").to_string();

    let h_raw = d.values.get("header").and_then(Json::as_str).unwrap_or("").to_string();
    let f_raw = d.values.get("footer").and_then(Json::as_str).unwrap_or("").to_string();
    let (mut hl, mut hc, mut hr) = split_hf_sections(&h_raw);
    let (mut fl, mut fc, mut fr) = split_hf_sections(&f_raw);

    ui.label(RichText::new("Insert dynamic field into active box:").small().color(t.text_dim));
    let mut insert_tok: Option<&str> = None;
    ui.horizontal_wrapped(|ui| {
        for (label, code) in [
            ("Page #", "&P"),
            ("Total Pages", "&N"),
            ("Date", "&D"),
            ("Time", "&T"),
            ("Sheet Name", "&A"),
            ("File Name", "&F"),
        ] {
            if ui.small_button(label).clicked() {
                insert_tok = Some(code);
            }
        }
    });
    if let Some(tok) = insert_tok {
        match active_slot.as_str() {
            "h_left" => hl.push_str(tok),
            "h_right" => hr.push_str(tok),
            "f_left" => fl.push_str(tok),
            "f_center" => fc.push_str(tok),
            "f_right" => fr.push_str(tok),
            _ => hc.push_str(tok),
        }
    }

    ui.add_space(6.0);
    ui.label(RichText::new("Header").strong().color(t.text));
    ui.columns(3, |cols| {
        cols[0].label(RichText::new("Left").small().color(t.text_dim));
        if cols[0].add(egui::TextEdit::singleline(&mut hl).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "h_left".into();
        }
        cols[1].label(RichText::new("Center").small().color(t.text_dim));
        if cols[1].add(egui::TextEdit::singleline(&mut hc).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "h_center".into();
        }
        cols[2].label(RichText::new("Right").small().color(t.text_dim));
        if cols[2].add(egui::TextEdit::singleline(&mut hr).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "h_right".into();
        }
    });

    ui.add_space(8.0);
    ui.label(RichText::new("Footer").strong().color(t.text));
    ui.columns(3, |cols| {
        cols[0].label(RichText::new("Left").small().color(t.text_dim));
        if cols[0].add(egui::TextEdit::singleline(&mut fl).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "f_left".into();
        }
        cols[1].label(RichText::new("Center").small().color(t.text_dim));
        if cols[1].add(egui::TextEdit::singleline(&mut fc).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "f_center".into();
        }
        cols[2].label(RichText::new("Right").small().color(t.text_dim));
        if cols[2].add(egui::TextEdit::singleline(&mut fr).desired_width(f32::INFINITY)).has_focus() {
            active_slot = "f_right".into();
        }
    });

    d.values.insert("_hfSlot".into(), json!(active_slot));
    d.values.insert("header".into(), json!(join_hf_sections(&hl, &hc, &hr)));
    d.values.insert("footer".into(), json!(join_hf_sections(&fl, &fc, &fr)));
    ok_cancel(ui, confirm, open);
}

fn forecast_text_field(ui: &mut Ui, values: &mut serde_json::Map<String, Json>, key: &str, label: &str, hint: &str) {
    ui.label(label);
    let mut s = values.get(key).and_then(Json::as_str).unwrap_or("").to_string();
    if ui.add(egui::TextEdit::singleline(&mut s).desired_width(f32::INFINITY).hint_text(hint)).changed() {
        values.insert(key.into(), json!(s));
    }
}

/// Progressive-disclosure Forecast Sheet dialog.
pub(super) fn forecast_sheet(ui: &mut Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    forecast_text_field(ui, &mut d.values, "timeline", "Timeline range:", "Blank uses the first column of the selection");
    forecast_text_field(ui, &mut d.values, "values", "Values range:", "Blank uses the second column of the selection");
    forecast_text_field(ui, &mut d.values, "end", "Forecast end:", "Date or number (blank extends by one-third)");
    ui.horizontal(|ui| {
        ui.label("Chart style:");
        let mut chart = d.values.get("chart").and_then(Json::as_str).unwrap_or("line").to_string();
        for (val, label) in [("line", "Line chart"), ("column", "Column chart")] {
            ui.selectable_value(&mut chart, val.to_string(), label);
        }
        d.values.insert("chart".into(), json!(chart));
    });
    ui.add_space(6.0);
    egui::CollapsingHeader::new(RichText::new("Advanced forecast options").color(t.text)).default_open(false).show(ui, |ui| {
        forecast_text_field(ui, &mut d.values, "forecastStart", "Forecast start:", "Optional date or number inside history");
        let mut ci = d.values.get("confidenceInterval").and_then(Json::as_bool).unwrap_or(true);
        if ui.checkbox(&mut ci, "Include confidence interval").changed() {
            d.values.insert("confidenceInterval".into(), json!(ci));
        }
        if ci {
            forecast_text_field(ui, &mut d.values, "confidence", "Confidence level (%):", "95");
        }
        forecast_text_field(ui, &mut d.values, "seasonality", "Seasonality:", "auto, 0 for none, or season length");
        ui.horizontal(|ui| {
            let lbl = ui.label("Missing points:");
            let mut fill = d.values.get("fillMissing").and_then(Json::as_str).unwrap_or("interpolate").to_string();
            egui::ComboBox::from_id_salt("forecast_fill_missing")
                .selected_text(if fill == "zeros" { "Zeros" } else { "Interpolation" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut fill, "interpolate".into(), "Interpolation");
                    ui.selectable_value(&mut fill, "zeros".into(), "Zeros");
                })
                .response
                .labelled_by(lbl.id);
            d.values.insert("fillMissing".into(), json!(fill));
        });
        ui.horizontal(|ui| {
            let lbl = ui.label("Duplicate timestamps:");
            let mut agg = d.values.get("aggregate").and_then(Json::as_str).unwrap_or("average").to_string();
            let opts = [("average", "Average"), ("sum", "Sum"), ("median", "Median"), ("min", "Min"), ("max", "Max"), ("count", "Count"), ("counta", "CountA")];
            let shown = opts.iter().find(|(k, _)| *k == agg).map_or("Average", |(_, l)| *l);
            egui::ComboBox::from_id_salt("forecast_aggregate")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (k, l) in opts {
                        ui.selectable_value(&mut agg, k.into(), l);
                    }
                })
                .response
                .labelled_by(lbl.id);
            d.values.insert("aggregate".into(), json!(agg));
        });
        let mut stats = d.values.get("statistics").and_then(Json::as_bool).unwrap_or(false);
        if ui.checkbox(&mut stats, "Include forecast statistics table").changed() {
            d.values.insert("statistics".into(), json!(stats));
        }
    });
    ok_cancel(ui, confirm, open);
}

/// Clean scrollable Protect Sheet dialog with quick preset toggles.
pub(super) fn protect_sheet(ui: &mut Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let lang = crate::i18n::current(ui.ctx());
    const PERMS: [(&str, &str); 11] = [
        ("selectLockedCells", "Select locked cells"),
        ("selectUnlockedCells", "Select unlocked cells"),
        ("formatCells", "Format cells"),
        ("formatColumns", "Format columns"),
        ("formatRows", "Format rows"),
        ("insertColumns", "Insert columns"),
        ("insertRows", "Insert rows"),
        ("deleteColumns", "Delete columns"),
        ("deleteRows", "Delete rows"),
        ("sort", "Sort"),
        ("autofilter", "Use AutoFilter"),
    ];
    ui.label(lang.tr("Password to unprotect sheet (optional):"));
    let mut pw = d.values.get("password").and_then(Json::as_str).unwrap_or("").to_string();
    if ui.add(egui::TextEdit::singleline(&mut pw).password(!d.show_password).desired_width(f32::INFINITY)).changed() {
        d.values.insert("password".into(), json!(pw));
    }
    ui.checkbox(&mut d.show_password, lang.tr("Show password"));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(lang.tr("Allow all users of this worksheet to:")).strong().color(t.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Defaults").clicked() {
                for (k, _) in PERMS {
                    d.values.insert(k.into(), json!(matches!(k, "selectLockedCells" | "selectUnlockedCells")));
                }
            }
            if ui.small_button("Allow All").clicked() {
                for (k, _) in PERMS {
                    d.values.insert(k.into(), json!(true));
                }
            }
        });
    });
    egui::Frame::NONE
        .fill(t.input_bg)
        .corner_radius(4.0)
        .inner_margin(6.0)
        .stroke(Stroke::new(1.0, t.input_border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for (key, label) in PERMS {
                    let mut checked = d.values.get(key).and_then(Json::as_bool).unwrap_or(false);
                    if ui.checkbox(&mut checked, lang.tr(label)).changed() {
                        d.values.insert(key.into(), json!(checked));
                    }
                }
            });
        });
    ok_cancel(ui, confirm, open);
}

/// Interactive Queries & Connections dialog listing workbook tables and imported data sources.
pub(super) fn queries_connections(app: &mut SheetApp, ui: &mut Ui, d: &mut Dialog, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let items: Vec<Json> = d.result.as_ref().and_then(Json::as_array).cloned().unwrap_or_default();

    ui.horizontal(|ui| {
        let count_text = match items.len() {
            0 => "No imported tables or data connections in this workbook.".to_string(),
            1 => "1 table / data connection in this workbook".to_string(),
            n => format!("{n} tables & data connections in this workbook"),
        };
        ui.label(RichText::new(count_text).strong().color(t.text));
    });
    ui.add_space(6.0);

    if items.is_empty() {
        egui::Frame::NONE
            .fill(t.input_bg)
            .corner_radius(6.0)
            .inner_margin(12.0)
            .stroke(Stroke::new(1.0, t.ribbon_border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Imported CSV, TSV, and JSON files—along with worksheet tables—appear here so you can jump to them or refresh PivotTables.",
                        )
                        .color(t.text_dim),
                    )
                    .wrap(),
                );
            });
    } else {
        let mut jump: Option<(String, String)> = None;
        egui::Frame::NONE
            .fill(t.input_bg)
            .corner_radius(6.0)
            .inner_margin(8.0)
            .stroke(Stroke::new(1.0, t.ribbon_border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for (idx, item) in items.iter().enumerate() {
                        let name = item["name"].as_str().unwrap_or("Table");
                        let sheet = item["sheet"].as_str().unwrap_or("");
                        let range = item["range"].as_str().unwrap_or("");
                        let rows = item["rows"].as_u64().unwrap_or(0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(name).strong().color(t.text));
                                ui.label(
                                    RichText::new(format!("{sheet}!{range}  ·  {rows} data {}", if rows == 1 { "row" } else { "rows" }))
                                        .small()
                                        .color(t.text_dim),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Go to Table").clicked() {
                                    jump = Some((sheet.to_string(), range.to_string()));
                                }
                            });
                        });
                        if idx + 1 < items.len() {
                            ui.separator();
                        }
                    }
                });
            });
        if let Some((sheet, range)) = jump {
            app.run_or_alert("selection.set", json!({"sheet": sheet, "range": range}));
            app.grid.ensure_visible = true;
            *open = false;
        }
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.add(egui::Button::new(RichText::new("Import Text/CSV…").color(t.on_accent)).fill(t.accent)).clicked() {
            *open = false;
            app.open_dialog("getData", json!({}));
        }
        if ui.button("Refresh All").clicked() {
            app.run_or_alert("data.refreshAll", json!({}));
            d.result = app.session.run("data.queriesConnections", json!({})).ok();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Close").clicked() {
                *open = false;
            }
        });
    });
}
