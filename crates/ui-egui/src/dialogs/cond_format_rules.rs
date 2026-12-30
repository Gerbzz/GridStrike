//! Conditional formatting dialogs: the rules manager, and the full New / Edit Formatting Rule
//! editor supporting all six rule types (color scales, data bars, icon sets, cell conditions,
//! top/bottom ranks, above/below average, unique/duplicate, and custom formulas).

use super::show::{ok_cancel_enabled, track_pick};
use super::{Dialog, Json, RefPick, SheetApp, json};
use crate::theme::Tokens;
use egui::{Color32, Sense, Stroke, StrokeKind, vec2};
use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::{CfOperator, CfRule, CfValueKind, Color as CellColor, Theme};

/// The list scrolls inside the dialog: a sheet read from a file can carry thousands of rules, and
/// a list laid out in full made the window as tall as all of them (issue #3321).
const LIST_HEIGHT: f32 = 340.0;

/// Human-readable description of a conditional formatting rule for Manage Rules.
fn describe_cf_rule(rule: &CfRule) -> String {
    match rule {
        CfRule::CellIs { op, a, b, .. } => match op {
            CfOperator::Between => format!("Cell Value between {a} and {}", b.as_deref().unwrap_or("")),
            CfOperator::NotBetween => format!("Cell Value not between {a} and {}", b.as_deref().unwrap_or("")),
            CfOperator::Equal => format!("Cell Value = {a}"),
            CfOperator::NotEqual => format!("Cell Value ≠ {a}"),
            CfOperator::Greater => format!("Cell Value > {a}"),
            CfOperator::Less => format!("Cell Value < {a}"),
            CfOperator::GreaterOrEqual => format!("Cell Value ≥ {a}"),
            CfOperator::LessOrEqual => format!("Cell Value ≤ {a}"),
        },
        CfRule::Expression { formula, .. } => format!("Formula: ={formula}"),
        CfRule::ContainsText { text, .. } => format!("Text contains \"{text}\""),
        CfRule::NotContainsText { text, .. } => format!("Text does not contain \"{text}\""),
        CfRule::BeginsWith { text, .. } => format!("Text begins with \"{text}\""),
        CfRule::EndsWith { text, .. } => format!("Text ends with \"{text}\""),
        CfRule::Blanks { .. } => "Blank cells".into(),
        CfRule::NoBlanks { .. } => "Non-blank cells".into(),
        CfRule::Errors { .. } => "Cells with errors".into(),
        CfRule::NoErrors { .. } => "Cells without errors".into(),
        CfRule::Duplicate { .. } => "Duplicate values".into(),
        CfRule::Unique { .. } => "Unique values".into(),
        CfRule::Top10 { bottom, percent, rank, .. } => {
            format!("{} {rank}{}", if *bottom { "Bottom" } else { "Top" }, if *percent { "%" } else { "" })
        }
        CfRule::AboveAverage { below, .. } => if *below { "Below average" } else { "Above average" }.into(),
        CfRule::TimePeriod { period, .. } => format!("Date occurring: {period}"),
        CfRule::ColorScale { stops } => format!("{}-Color Scale", stops.len()),
        CfRule::DataBar { gradient, .. } => if *gradient { "Data Bar (Gradient)" } else { "Data Bar (Solid)" }.into(),
        CfRule::IconSet { set, .. } => format!("Icon Set ({set})"),
    }
}

pub(super) fn manage_rules(app: &mut SheetApp, ui: &mut egui::Ui) {
    let lang = app.ui.language;
    let t = Tokens::get(ui.ctx());
    ui.horizontal(|ui| {
        if ui.button(lang.tr("New Rule…")).clicked() {
            app.open_dialog("newFormattingRule", json!({}));
        }
    });
    ui.add_space(4.0);
    // Read the rules in place: running `home.manageRules` for them each frame copied and
    // serialised every rule and journaled a step 60 times a second.
    let count = app.session.active().and_then(|d| d.wb.active()).map_or(0, |sh| sh.cond_formats.len());
    if count == 0 {
        ui.label(egui::RichText::new(lang.tr("There are no conditional formatting rules on this sheet.")).color(t.text_dim));
        return;
    }
    let mut action: Option<Json> = None;
    let mut edit: Option<(usize, Json, String)> = None;
    let row_height = ui.spacing().interact_size.y.max(24.0);
    egui::ScrollArea::both().max_height(LIST_HEIGHT).auto_shrink([false, true]).show_rows(ui, row_height, count, |ui, rows| {
        let Some(sh) = app.session.active().and_then(|d| d.wb.active()) else { return };
        for i in rows {
            let Some(cf) = sh.cond_formats.get(i) else { break };
            let rule = serde_json::to_value(&cf.rule).unwrap_or(Json::Null);
            let desc = describe_cf_rule(&cf.rule);
            let ranges = cf.ranges.iter().map(|r| r.a1()).collect::<Vec<_>>().join(",");
            ui.horizontal(|ui| {
                ui.label(format!("{}. {desc}  applies to {ranges}", i + 1));
                if ui.small_button(lang.tr("Edit")).clicked() {
                    edit = Some((i, rule.clone(), ranges.clone()));
                }
                if crate::widgets::icon_button(ui, crate::icons::Icon::ChevronUp, t.text_dim, "Move rule up", vec2(20.0, 20.0)).clicked() {
                    action = Some(json!({"moveUp": i}));
                }
                if crate::widgets::icon_button(ui, crate::icons::Icon::Chevron, t.text_dim, "Move rule down", vec2(20.0, 20.0)).clicked() {
                    action = Some(json!({"moveDown": i}));
                }
                if ui.small_button(lang.tr("Delete")).clicked() {
                    action = Some(json!({"delete": i}));
                }
            });
        }
    });
    if let Some((i, rule, ranges)) = edit {
        app.open_dialog("newFormattingRule", json!({"edit": i, "rule": rule, "range": ranges}));
    }
    if let Some(params) = action {
        app.run_or_alert("home.manageRules", params);
    }
}

/// The New Formatting Rule dialog, or the rule editor Manage Rules opens on any existing rule
/// (`edit` and `rule` in the params).
pub(super) fn new_rule_dialog(app: &mut SheetApp, params: &Json) -> Dialog {
    let theme = app.session.active().map(|d| d.wb.theme.clone()).unwrap_or_default();
    let editing = params.get("edit").is_some();
    let title = if editing { "Edit Formatting Rule" } else { "New Formatting Rule" };
    let mut d = Dialog::custom("newFormattingRule", title, new_rule_defaults(params, &theme));
    d.command = Some(if editing { "home.manageRules" } else { "home.conditionalFormat" });
    // The sheet and selection the rule was opened on: Excel's "Applies to" stays put
    // even if the selection moves or another sheet is shown before OK.
    let (sheet, sel_applies) = app
        .session
        .active()
        .map(|doc| {
            (
                doc.wb.active().map(|sh| sh.name.clone()).unwrap_or_default(),
                doc.selection.ranges.iter().map(RangeRef::a1).collect::<Vec<_>>().join(","),
            )
        })
        .unwrap_or_default();
    let applies_to = params
        .get("range")
        .and_then(Json::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .unwrap_or(sel_applies);
    d.values.insert("sheet".into(), json!(sheet));
    d.values.insert("applies_to".into(), json!(applies_to));
    sync_rule_pick(&mut d);
    d
}

/// The command params OK sends: the rule the editor describes, on the scope it opened with.
pub(super) fn rule_params(d: &Dialog) -> Json {
    let s = |k: &str, default: &str| d.values.get(k).and_then(Json::as_str).unwrap_or(default).to_string();
    let preset = s("preset", "lightRedFillDarkRedText");
    let rule = match s("ruleType", "allCells").as_str() {
        "formula" => {
            json!({"type": "expression", "formula": s("formula", ""), "preset": preset})
        }
        "cellsThatContain" => match s("containKind", "cellValue").as_str() {
            "specificText" => {
                let op = s("textOp", "containsText");
                json!({"type": op, "text": s("textValue", ""), "preset": preset})
            }
            "dates" => {
                json!({"type": "timePeriod", "period": s("datePeriod", "today"), "preset": preset})
            }
            "blanks" => json!({"type": "blanks", "preset": preset}),
            "noBlanks" => json!({"type": "noBlanks", "preset": preset}),
            "errors" => json!({"type": "errors", "preset": preset}),
            "noErrors" => json!({"type": "noErrors", "preset": preset}),
            _ => {
                let op = s("cellOp", "between");
                let v1 = s("val1", "0");
                let v2 = s("val2", "100");
                if matches!(op.as_str(), "between" | "notBetween") {
                    json!({"type": "cellIs", "operator": op, "value": v1, "value2": v2, "preset": preset})
                } else {
                    json!({"type": "cellIs", "operator": op, "value": v1, "preset": preset})
                }
            }
        },
        "topBottom" => {
            let bottom = s("topBottomDir", "top") == "bottom";
            let rank = d.values.get("rank").and_then(Json::as_u64).unwrap_or(10).clamp(1, 1000);
            let percent = d.values.get("rankPercent").and_then(Json::as_bool).unwrap_or(false);
            json!({"type": "top10", "bottom": bottom, "rank": rank, "percent": percent, "preset": preset})
        }
        "aboveBelow" => {
            let below = s("aboveBelowDir", "above") == "below";
            json!({"type": "aboveAverage", "below": below, "preset": preset})
        }
        "uniqueDuplicate" => {
            let ty = if s("uniqueDupKind", "duplicate") == "unique" { "unique" } else { "duplicate" };
            json!({"type": ty, "preset": preset})
        }
        _ => match s("style", "3color").as_str() {
            "dataBar" => {
                let color = s("barColor", "#5B9BD5");
                let gradient = d.values.get("barGradient").and_then(Json::as_bool).unwrap_or(true);
                json!({"type": "dataBar", "color": color, "gradient": gradient})
            }
            "iconSet" => {
                let set = s("iconSet", "3TrafficLights1");
                let reverse = d.values.get("iconReverse").and_then(Json::as_bool).unwrap_or(false);
                json!({"type": "iconSet", "set": set, "reverse": reverse})
            }
            _ => {
                let stops: Vec<Json> =
                    d.values.get("stops").and_then(Json::as_array).map(|a| a.iter().map(cf_stop_params).collect()).unwrap_or_default();
                json!({"type": "colorScale", "stops": stops})
            }
        },
    };
    let mut out = json!({"rule": rule});
    let sheet = d.values.get("sheet").and_then(Json::as_str).unwrap_or_default();
    let applies_to = d.values.get("applies_to").and_then(Json::as_str).unwrap_or_default();
    if !sheet.is_empty() && !applies_to.is_empty() {
        out["sheet"] = json!(sheet);
        out["range"] = json!(applies_to);
    }
    if let Some(edit) = d.values.get("edit").and_then(Json::as_u64) {
        out["edit"] = json!(edit);
    }
    out
}

/// Draws the rule-type list and the editor for the chosen type, then OK/Cancel. All 6 Excel rule
/// types are fully implemented and wired to `home.conditionalFormat` / `home.manageRules`.
pub(super) fn new_formatting_rule(ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let lang = crate::i18n::current(ui.ctx());
    ui.label(egui::RichText::new(lang.tr("Select a Rule Type")).strong());
    let mut rule_type = d.values.get("ruleType").and_then(Json::as_str).unwrap_or("allCells").to_string();
    for (v, label) in RULE_TYPES {
        ui.selectable_value(&mut rule_type, (*v).to_string(), lang.tr(label));
    }
    d.values.insert("ruleType".into(), json!(rule_type));
    sync_rule_pick(d);
    ui.separator();
    ui.label(egui::RichText::new(lang.tr("Edit the Rule Description")).strong());
    let valid = match rule_type.as_str() {
        "allCells" => all_cells_editor(ui, d, lang),
        "cellsThatContain" => cells_that_contain_editor(ui, d, lang),
        "topBottom" => top_bottom_editor(ui, d, lang),
        "aboveBelow" => above_below_editor(ui, d, lang),
        "uniqueDuplicate" => unique_duplicate_editor(ui, d, lang),
        "formula" => {
            let lbl = ui.label(lang.tr("Format values where this formula is true:"));
            let mut formula = d.values.get("formula").and_then(Json::as_str).unwrap_or("").to_string();
            let r = ui.add(egui::TextEdit::singleline(&mut formula).desired_width(360.0).hint_text("e.g. =$B2>100")).labelled_by(lbl.id);
            if r.changed() {
                d.values.insert("formula".into(), json!(formula.clone()));
            }
            if let Some(pick) = d.pick.as_mut().filter(|pick| pick.key == "formula") {
                track_pick(pick, &r, r.changed());
            }
            ui.horizontal(|ui| {
                ui.label(lang.tr("Format with:"));
                preset_combo(ui, d, lang);
            });
            !formula.trim().is_empty()
        }
        _ => false,
    };
    ok_cancel_enabled(ui, confirm, open, valid);
}

fn cells_that_contain_editor(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) -> bool {
    const KINDS: &[(&str, &str)] = &[
        ("cellValue", "Cell Value"),
        ("specificText", "Specific Text"),
        ("dates", "Dates Occurring"),
        ("blanks", "Blanks"),
        ("noBlanks", "No Blanks"),
        ("errors", "Errors"),
        ("noErrors", "No Errors"),
    ];
    let mut kind = d.values.get("containKind").and_then(Json::as_str).unwrap_or("cellValue").to_string();
    let shown = KINDS.iter().find(|(k, _)| *k == kind).map_or("Cell Value", |(_, l)| *l);
    ui.horizontal(|ui| {
        let lbl = ui.label(lang.tr("Format only cells with:"));
        egui::ComboBox::from_id_salt("cf.containKind")
            .selected_text(lang.tr(shown))
            .width(160.0)
            .show_ui(ui, |ui| {
                for (k, l) in KINDS {
                    if ui.selectable_label(kind == *k, lang.tr(l)).clicked() {
                        kind = (*k).to_string();
                    }
                }
            })
            .response
            .labelled_by(lbl.id);
    });
    d.values.insert("containKind".into(), json!(kind));

    let valid = match kind.as_str() {
        "cellValue" => {
            const OPS: &[(&str, &str)] = &[
                ("between", "between"),
                ("notBetween", "not between"),
                ("equal", "equal to"),
                ("notEqual", "not equal to"),
                ("greater", "greater than"),
                ("less", "less than"),
                ("greaterOrEqual", "greater than or equal to"),
                ("lessOrEqual", "less than or equal to"),
            ];
            let mut op = d.values.get("cellOp").and_then(Json::as_str).unwrap_or("between").to_string();
            let op_label = OPS.iter().find(|(k, _)| *k == op).map_or("between", |(_, l)| *l);
            let mut v1 = d.values.get("val1").and_then(Json::as_str).unwrap_or("0").to_string();
            let mut v2 = d.values.get("val2").and_then(Json::as_str).unwrap_or("100").to_string();
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("cf.cellOp")
                    .selected_text(lang.tr(op_label))
                    .width(165.0)
                    .show_ui(ui, |ui| {
                        for (k, l) in OPS {
                            if ui.selectable_label(op == *k, lang.tr(l)).clicked() {
                                op = (*k).to_string();
                            }
                        }
                    })
                    .response
                    .accessible_name(lang.tr("Comparison operator"));
                ui.add(egui::TextEdit::singleline(&mut v1).desired_width(90.0).hint_text("Value"))
                    .accessible_name(lang.tr("Value"));
                if matches!(op.as_str(), "between" | "notBetween") {
                    ui.label(lang.tr("and"));
                    ui.add(egui::TextEdit::singleline(&mut v2).desired_width(90.0).hint_text("Max"))
                        .accessible_name(lang.tr("Maximum value"));
                }
            });
            d.values.insert("cellOp".into(), json!(op));
            d.values.insert("val1".into(), json!(v1));
            d.values.insert("val2".into(), json!(v2));
            !v1.trim().is_empty() && (!matches!(op.as_str(), "between" | "notBetween") || !v2.trim().is_empty())
        }
        "specificText" => {
            const TEXT_OPS: &[(&str, &str)] = &[
                ("containsText", "containing"),
                ("notContainsText", "not containing"),
                ("beginsWith", "beginning with"),
                ("endsWith", "ending with"),
            ];
            let mut op = d.values.get("textOp").and_then(Json::as_str).unwrap_or("containsText").to_string();
            let op_label = TEXT_OPS.iter().find(|(k, _)| *k == op).map_or("containing", |(_, l)| *l);
            let mut text = d.values.get("textValue").and_then(Json::as_str).unwrap_or("").to_string();
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("cf.textOp")
                    .selected_text(lang.tr(op_label))
                    .width(140.0)
                    .show_ui(ui, |ui| {
                        for (k, l) in TEXT_OPS {
                            if ui.selectable_label(op == *k, lang.tr(l)).clicked() {
                                op = (*k).to_string();
                            }
                        }
                    })
                    .response
                    .accessible_name(lang.tr("Text match condition"));
                ui.add(egui::TextEdit::singleline(&mut text).desired_width(180.0).hint_text("Text to match"))
                    .accessible_name(lang.tr("Text to match"));
            });
            d.values.insert("textOp".into(), json!(op));
            d.values.insert("textValue".into(), json!(text));
            !text.is_empty()
        }
        "dates" => {
            const PERIODS: &[(&str, &str)] = &[
                ("yesterday", "Yesterday"),
                ("today", "Today"),
                ("tomorrow", "Tomorrow"),
                ("last7Days", "In the last 7 days"),
                ("lastWeek", "Last week"),
                ("thisWeek", "This week"),
                ("nextWeek", "Next week"),
                ("lastMonth", "Last month"),
                ("thisMonth", "This month"),
                ("nextMonth", "Next month"),
            ];
            let mut period = d.values.get("datePeriod").and_then(Json::as_str).unwrap_or("today").to_string();
            let label = PERIODS.iter().find(|(k, _)| *k == period).map_or("Today", |(_, l)| *l);
            egui::ComboBox::from_id_salt("cf.datePeriod")
                .selected_text(lang.tr(label))
                .width(180.0)
                .show_ui(ui, |ui| {
                    for (k, l) in PERIODS {
                        if ui.selectable_label(period == *k, lang.tr(l)).clicked() {
                            period = (*k).to_string();
                        }
                    }
                })
                .response
                .accessible_name(lang.tr("Date period"));
            d.values.insert("datePeriod".into(), json!(period));
            true
        }
        _ => true,
    };
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(lang.tr("Format with:"));
        preset_combo(ui, d, lang);
    });
    valid
}

fn top_bottom_editor(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) -> bool {
    let mut dir = d.values.get("topBottomDir").and_then(Json::as_str).unwrap_or("top").to_string();
    let mut rank = d.values.get("rank").and_then(Json::as_u64).unwrap_or(10).clamp(1, 1000) as u32;
    let mut pct = d.values.get("rankPercent").and_then(Json::as_bool).unwrap_or(false);
    ui.horizontal(|ui| {
        let lbl = ui.label(lang.tr("Format values that rank in the:"));
        egui::ComboBox::from_id_salt("cf.topBottomDir")
            .selected_text(lang.tr(if dir == "bottom" { "Bottom" } else { "Top" }))
            .width(90.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut dir, "top".into(), lang.tr("Top"));
                ui.selectable_value(&mut dir, "bottom".into(), lang.tr("Bottom"));
            })
            .response
            .labelled_by(lbl.id);
        ui.add(egui::DragValue::new(&mut rank).range(1..=1000)).accessible_name(lang.tr("Rank"));
    });
    ui.checkbox(&mut pct, lang.tr("% of the selected range"));
    d.values.insert("topBottomDir".into(), json!(dir));
    d.values.insert("rank".into(), json!(rank));
    d.values.insert("rankPercent".into(), json!(pct));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(lang.tr("Format with:"));
        preset_combo(ui, d, lang);
    });
    rank >= 1
}

fn above_below_editor(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) -> bool {
    let mut dir = d.values.get("aboveBelowDir").and_then(Json::as_str).unwrap_or("above").to_string();
    ui.horizontal(|ui| {
        let lbl = ui.label(lang.tr("Format values that are:"));
        egui::ComboBox::from_id_salt("cf.aboveBelowDir")
            .selected_text(lang.tr(if dir == "below" { "Below average" } else { "Above average" }))
            .width(160.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut dir, "above".into(), lang.tr("Above average"));
                ui.selectable_value(&mut dir, "below".into(), lang.tr("Below average"));
            })
            .response
            .labelled_by(lbl.id);
    });
    d.values.insert("aboveBelowDir".into(), json!(dir));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(lang.tr("Format with:"));
        preset_combo(ui, d, lang);
    });
    true
}

fn unique_duplicate_editor(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) -> bool {
    let mut kind = d.values.get("uniqueDupKind").and_then(Json::as_str).unwrap_or("duplicate").to_string();
    ui.horizontal(|ui| {
        let lbl = ui.label(lang.tr("Format all:"));
        egui::ComboBox::from_id_salt("cf.uniqueDupKind")
            .selected_text(lang.tr(if kind == "unique" { "Unique" } else { "Duplicate" }))
            .width(140.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut kind, "duplicate".into(), lang.tr("Duplicate"));
                ui.selectable_value(&mut kind, "unique".into(), lang.tr("Unique"));
            })
            .response
            .labelled_by(lbl.id);
        ui.label(lang.tr("values in the selected range"));
    });
    d.values.insert("uniqueDupKind".into(), json!(kind));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(lang.tr("Format with:"));
        preset_combo(ui, d, lang);
    });
    true
}

fn cf_stop_json(kind: CfValueKind, color: &CellColor, theme: &Theme) -> Json {
    let (ty, value) = match kind {
        CfValueKind::Min => ("min", Json::Null),
        CfValueKind::Max => ("max", Json::Null),
        CfValueKind::Number(n) => ("num", json!(n)),
        CfValueKind::Percent(n) => ("percent", json!(n)),
        CfValueKind::Percentile(n) => ("percentile", json!(n)),
        CfValueKind::Formula(f) => ("formula", json!(f)),
    };
    let hex = color.hex(theme).unwrap_or_else(|| "#000000".into());
    json!({"type": ty, "value": value, "color": hex.clone(), "source": color, "sourceHex": hex})
}

fn cf_stop_params(stop: &Json) -> Json {
    let mut obj = stop.as_object().cloned().unwrap_or_default();
    let source = obj.remove("source").and_then(|v| serde_json::from_value::<CellColor>(v).ok());
    let source_hex = obj.remove("sourceHex").and_then(|v| v.as_str().map(str::to_string));
    if let (Some(source), Some(source_hex)) = (source, source_hex)
        && obj.get("color").and_then(Json::as_str).is_some_and(|c| c.eq_ignore_ascii_case(&source_hex))
    {
        obj.insert(
            "color".into(),
            match source {
                CellColor::Auto => json!("auto"),
                CellColor::Rgb(v) => json!(format!("#{v:06X}")),
                CellColor::Theme(i, tint) => json!({"theme": i, "tint": tint as f64 / 1000.0}),
            },
        );
    }
    Json::Object(obj)
}

fn default_scale_stops(style: &str) -> Vec<Json> {
    if style == "2color" {
        vec![json!({"type": "min", "value": null, "color": "#F8696B"}), json!({"type": "max", "value": null, "color": "#63BE7B"})]
    } else {
        vec![
            json!({"type": "min", "value": null, "color": "#F8696B"}),
            json!({"type": "percentile", "value": 50, "color": "#FFEB84"}),
            json!({"type": "max", "value": null, "color": "#63BE7B"}),
        ]
    }
}

fn op_str(op: CfOperator) -> &'static str {
    match op {
        CfOperator::Between => "between",
        CfOperator::NotBetween => "notBetween",
        CfOperator::Equal => "equal",
        CfOperator::NotEqual => "notEqual",
        CfOperator::Greater => "greater",
        CfOperator::Less => "less",
        CfOperator::GreaterOrEqual => "greaterOrEqual",
        CfOperator::LessOrEqual => "lessOrEqual",
    }
}

fn new_rule_defaults(params: &Json, theme: &Theme) -> Json {
    let mut rule_type = params.get("ruleType").and_then(Json::as_str).unwrap_or("allCells").to_string();
    if !RULE_TYPES.iter().any(|(k, _)| *k == rule_type) {
        rule_type = "allCells".into();
    }
    let mut style = params.get("style").and_then(Json::as_str).unwrap_or("3color").to_string();
    if !matches!(style.as_str(), "2color" | "3color" | "dataBar" | "iconSet") {
        style = "3color".into();
    }
    let mut stops = default_scale_stops(&style);
    let mut bar_color = "#5B9BD5".to_string();
    let mut bar_gradient = true;
    let mut icon_set = "3TrafficLights1".to_string();
    let mut icon_reverse = false;
    let mut contain_kind = "cellValue".to_string();
    let mut cell_op = "between".to_string();
    let mut val1 = "0".to_string();
    let mut val2 = "100".to_string();
    let mut text_op = "containsText".to_string();
    let mut text_value = String::new();
    let mut date_period = "today".to_string();
    let mut top_bottom_dir = "top".to_string();
    let mut rank: u32 = 10;
    let mut rank_percent = false;
    let mut above_below_dir = "above".to_string();
    let mut unique_dup_kind = "duplicate".to_string();
    let mut formula = String::new();

    if let Some(existing) = params.get("rule").and_then(|r| serde_json::from_value::<CfRule>(r.clone()).ok()) {
        match existing {
            CfRule::ColorScale { stops: existing_stops } if (2..=3).contains(&existing_stops.len()) => {
                rule_type = "allCells".into();
                style = if existing_stops.len() == 2 { "2color".into() } else { "3color".into() };
                stops = existing_stops.into_iter().map(|(kind, color)| cf_stop_json(kind, &color, theme)).collect();
            }
            CfRule::DataBar { color, gradient, .. } => {
                rule_type = "allCells".into();
                style = "dataBar".into();
                bar_color = color.hex(theme).unwrap_or_else(|| "#5B9BD5".into());
                bar_gradient = gradient;
            }
            CfRule::IconSet { set, reverse, .. } => {
                rule_type = "allCells".into();
                style = "iconSet".into();
                icon_set = set;
                icon_reverse = reverse;
            }
            CfRule::CellIs { op, a, b, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "cellValue".into();
                cell_op = op_str(op).into();
                val1 = a.trim_matches('"').to_string();
                val2 = b.unwrap_or_default().trim_matches('"').to_string();
            }
            CfRule::ContainsText { text, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "specificText".into();
                text_op = "containsText".into();
                text_value = text;
            }
            CfRule::NotContainsText { text, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "specificText".into();
                text_op = "notContainsText".into();
                text_value = text;
            }
            CfRule::BeginsWith { text, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "specificText".into();
                text_op = "beginsWith".into();
                text_value = text;
            }
            CfRule::EndsWith { text, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "specificText".into();
                text_op = "endsWith".into();
                text_value = text;
            }
            CfRule::TimePeriod { period, .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "dates".into();
                date_period = period;
            }
            CfRule::Blanks { .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "blanks".into();
            }
            CfRule::NoBlanks { .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "noBlanks".into();
            }
            CfRule::Errors { .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "errors".into();
            }
            CfRule::NoErrors { .. } => {
                rule_type = "cellsThatContain".into();
                contain_kind = "noErrors".into();
            }
            CfRule::Top10 { bottom, percent, rank: r, .. } => {
                rule_type = "topBottom".into();
                top_bottom_dir = if bottom { "bottom".into() } else { "top".into() };
                rank = r.max(1);
                rank_percent = percent;
            }
            CfRule::AboveAverage { below, .. } => {
                rule_type = "aboveBelow".into();
                above_below_dir = if below { "below".into() } else { "above".into() };
            }
            CfRule::Duplicate { .. } => {
                rule_type = "uniqueDuplicate".into();
                unique_dup_kind = "duplicate".into();
            }
            CfRule::Unique { .. } => {
                rule_type = "uniqueDuplicate".into();
                unique_dup_kind = "unique".into();
            }
            CfRule::Expression { formula: f, .. } => {
                rule_type = "formula".into();
                formula = if f.starts_with('=') { f } else { format!("={f}") };
            }
            CfRule::ColorScale { .. } => {}
        }
    }
    json!({
        "ruleType": rule_type,
        "style": style,
        "stops": stops,
        "barColor": bar_color,
        "barGradient": bar_gradient,
        "iconSet": icon_set,
        "iconReverse": icon_reverse,
        "containKind": contain_kind,
        "cellOp": cell_op,
        "val1": val1,
        "val2": val2,
        "textOp": text_op,
        "textValue": text_value,
        "datePeriod": date_period,
        "topBottomDir": top_bottom_dir,
        "rank": rank,
        "rankPercent": rank_percent,
        "aboveBelowDir": above_below_dir,
        "uniqueDupKind": unique_dup_kind,
        "formula": formula,
        "preset": "lightRedFillDarkRedText",
        "edit": params.get("edit").cloned(),
    })
}

fn parse_hex_color(s: &str) -> Color32 {
    let h = s.trim_start_matches('#');
    u32::from_str_radix(h.get(..6).unwrap_or("000000"), 16)
        .map(|v| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
        .unwrap_or(Color32::WHITE)
}

fn hex_color(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

fn scale_preview(ui: &mut egui::Ui, stops: &[Json]) {
    let (rect, _) = ui.allocate_exact_size(vec2(280.0, 26.0), Sense::hover());
    let colors: Vec<Color32> = stops.iter().map(|s| parse_hex_color(s.get("color").and_then(Json::as_str).unwrap_or("#FFFFFF"))).collect();
    if colors.is_empty() {
        return;
    }
    let n = 64;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let pos = t * (colors.len() - 1) as f32;
        let lo = pos.floor() as usize;
        let hi = (lo + 1).min(colors.len() - 1);
        let f = pos - lo as f32;
        let a = colors[lo];
        let b = colors[hi];
        let c = Color32::from_rgb(
            (a.r() as f32 + (b.r() as f32 - a.r() as f32) * f) as u8,
            (a.g() as f32 + (b.g() as f32 - a.g() as f32) * f) as u8,
            (a.b() as f32 + (b.b() as f32 - a.b() as f32) * f) as u8,
        );
        let x = rect.left() + rect.width() * i as f32 / n as f32;
        ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(x, rect.top()), vec2(rect.width() / n as f32 + 0.5, rect.height())), 0.0, c);
    }
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Tokens::get(ui.ctx()).input_border), StrokeKind::Inside);
}

fn stop_combo(ui: &mut egui::Ui, id: (&'static str, usize), label_id: egui::Id, current: &mut String, options: &[(&str, &str)], lang: crate::i18n::Language) {
    let shown = options.iter().find(|(v, _)| *v == current).map(|(_, l)| lang.tr(l)).unwrap_or(current.as_str());
    egui::ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(120.0)
        .show_ui(ui, |ui| {
            for (v, l) in options {
                if ui.selectable_label(current == v, lang.tr(l)).clicked() {
                    *current = (*v).to_string();
                }
            }
        })
        .response
        .labelled_by(label_id);
}

fn all_cells_editor(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) -> bool {
    ui.label(lang.tr("Format all cells based on their values"));
    let mut style = d.values.get("style").and_then(Json::as_str).unwrap_or("3color").to_string();
    ui.horizontal(|ui| {
        ui.label(lang.tr("Format Style:"));
        let style_label = match style.as_str() {
            "2color" => "2-Color Scale",
            "dataBar" => "Data Bar",
            "iconSet" => "Icon Set",
            _ => "3-Color Scale",
        };
        egui::ComboBox::from_id_salt("newFormattingRule.style")
            .selected_text(lang.tr(style_label))
            .width(150.0)
            .show_ui(ui, |ui| {
                for (v, l) in [("2color", "2-Color Scale"), ("3color", "3-Color Scale"), ("dataBar", "Data Bar"), ("iconSet", "Icon Set")] {
                    if ui.selectable_label(style == v, lang.tr(l)).clicked() {
                        style = v.to_string();
                    }
                }
            })
            .response
            .accessible_name(lang.tr("Format style"));
        d.values.insert("style".into(), json!(style));
        let mut stops = d.values.get("stops").and_then(Json::as_array).cloned().unwrap_or_default();
        if style == "2color" && stops.len() == 3 {
            stops.remove(1);
        } else if style == "3color" && stops.len() == 2 {
            stops.insert(1, json!({"type": "percentile", "value": 50, "color": "#FFEB84"}));
        }
        d.values.insert("stops".into(), Json::Array(stops));
    });
    match style.as_str() {
        "dataBar" => {
            let mut gradient = d.values.get("barGradient").and_then(Json::as_bool).unwrap_or(true);
            let c = parse_hex_color(d.values.get("barColor").and_then(Json::as_str).unwrap_or("#5B9BD5"));
            let mut rgb = [c.r(), c.g(), c.b()];
            ui.horizontal(|ui| {
                ui.label(lang.tr("Bar color:"));
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    d.values.insert("barColor".into(), json!(hex_color(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))));
                }
                if ui.checkbox(&mut gradient, lang.tr("Gradient fill")).changed() {
                    d.values.insert("barGradient".into(), json!(gradient));
                }
            });
            true
        }
        "iconSet" => {
            const SETS: &[(&str, &str)] = &[
                ("3TrafficLights1", "3 Traffic Lights"),
                ("3Arrows", "3 Arrows (Colored)"),
                ("3Symbols", "3 Symbols (Circled)"),
                ("3Flags", "3 Flags"),
                ("4Arrows", "4 Arrows"),
                ("4Rating", "4 Ratings"),
                ("5Quarters", "5 Quarters"),
            ];
            let mut set = d.values.get("iconSet").and_then(Json::as_str).unwrap_or("3TrafficLights1").to_string();
            let shown = SETS.iter().find(|(k, _)| *k == set).map_or_else(|| set.clone(), |(_, l)| (*l).to_string());
            let mut reverse = d.values.get("iconReverse").and_then(Json::as_bool).unwrap_or(false);
            ui.horizontal(|ui| {
                let lbl = ui.label(lang.tr("Icon Style:"));
                egui::ComboBox::from_id_salt("cf.iconSet")
                    .selected_text(lang.tr(&shown))
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for (k, l) in SETS {
                            if ui.selectable_label(set == *k, lang.tr(l)).clicked() {
                                set = (*k).to_string();
                            }
                        }
                    })
                    .response
                    .labelled_by(lbl.id);
            });
            ui.checkbox(&mut reverse, lang.tr("Reverse icon order"));
            d.values.insert("iconSet".into(), json!(set));
            d.values.insert("iconReverse".into(), json!(reverse));
            true
        }
        _ => {
            let mut stops = d.values.get("stops").and_then(Json::as_array).cloned().unwrap_or_default();
            let count = stops.len();
            for i in 0..count {
                let mut obj = stops.get(i).and_then(Json::as_object).cloned().unwrap_or_default();
                let mut ty = obj.get("type").and_then(Json::as_str).unwrap_or("num").to_string();
                let options: &[(&str, &str)] = if i == 0 {
                    &[("min", "Lowest value"), ("num", "Number"), ("percent", "Percent"), ("percentile", "Percentile"), ("formula", "Formula")]
                } else if i + 1 == count {
                    &[("max", "Highest value"), ("num", "Number"), ("percent", "Percent"), ("percentile", "Percentile"), ("formula", "Formula")]
                } else {
                    &[("num", "Number"), ("percent", "Percent"), ("percentile", "Percentile"), ("formula", "Formula")]
                };
                ui.horizontal(|ui| {
                    let stop_name = lang.tr(if i == 0 {
                        "Minimum"
                    } else if i + 1 == count {
                        "Maximum"
                    } else {
                        "Midpoint"
                    });
                    let stop_lbl = ui.label(stop_name);
                    stop_combo(ui, ("newFormattingRule.stopType", i), stop_lbl.id, &mut ty, options, lang);
                    match ty.as_str() {
                        "min" | "max" => {
                            ui.label(lang.tr(if ty == "min" { "Lowest value" } else { "Highest value" }));
                        }
                        "formula" => {
                            let mut f = obj.get("value").and_then(Json::as_str).unwrap_or("").to_string();
                            ui.add(egui::TextEdit::singleline(&mut f).desired_width(120.0).hint_text(lang.tr("Formula")))
                                .accessible_name(format!("{stop_name} {}", lang.tr("Formula")));
                            obj.insert("value".into(), json!(f));
                        }
                        _ => {
                            let mut n = obj.get("value").and_then(Json::as_f64).unwrap_or(0.0);
                            let speed = if ty == "num" { 1.0 } else { 0.1 };
                            if ui
                                .add(egui::DragValue::new(&mut n).speed(speed).range(if ty == "num" { f64::MIN..=f64::MAX } else { 0.0..=100.0 }))
                                .accessible_name(format!("{stop_name} {}", lang.tr("Value")))
                                .changed()
                            {
                                obj.insert("value".into(), json!(n));
                            }
                            if obj.get("value").and_then(Json::as_f64).is_none() {
                                obj.insert("value".into(), json!(n));
                            }
                        }
                    }
                    let c = parse_hex_color(obj.get("color").and_then(Json::as_str).unwrap_or("#FFFFFF"));
                    let mut rgb = [c.r(), c.g(), c.b()];
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        obj.insert("color".into(), json!(hex_color(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))));
                    }
                });
                obj.insert("type".into(), json!(ty));
                stops[i] = Json::Object(obj);
            }
            d.values.insert("stops".into(), Json::Array(stops.clone()));
            scale_preview(ui, &stops);
            stops.iter().all(|s| {
                s.get("type").and_then(Json::as_str) != Some("formula")
                    || s.get("value").and_then(Json::as_str).is_some_and(|f| !f.trim().is_empty())
            })
        }
    }
}

fn preset_combo(ui: &mut egui::Ui, d: &mut Dialog, lang: crate::i18n::Language) {
    const PRESETS: &[(&str, &str)] = &[
        ("lightRedFillDarkRedText", "Light Red Fill with Dark Red Text"),
        ("yellowFillDarkYellowText", "Yellow Fill with Dark Yellow Text"),
        ("greenFillDarkGreenText", "Green Fill with Dark Green Text"),
        ("lightRedFill", "Light Red Fill"),
        ("redText", "Red Text"),
        ("redBorder", "Red Border"),
    ];
    let mut preset = d.values.get("preset").and_then(Json::as_str).unwrap_or("lightRedFillDarkRedText").to_string();
    let shown = PRESETS.iter().find(|(v, _)| *v == preset).map(|(_, l)| lang.tr(l)).unwrap_or(preset.as_str());
    egui::ComboBox::from_id_salt("newFormattingRule.preset")
        .selected_text(shown)
        .width(260.0)
        .show_ui(ui, |ui| {
            for (v, l) in PRESETS {
                if ui.selectable_label(preset == *v, lang.tr(l)).clicked() {
                    preset = (*v).to_string();
                }
            }
        })
        .response
        .accessible_name(lang.tr("Format with"));
    d.values.insert("preset".into(), json!(preset));
}

/// Excel's six rule types, in its order.
const RULE_TYPES: &[(&str, &str)] = &[
    ("allCells", "Format all cells based on their values"),
    ("cellsThatContain", "Format only cells that contain"),
    ("topBottom", "Format only top or bottom ranked values"),
    ("aboveBelow", "Format only values that are above or below average"),
    ("uniqueDuplicate", "Format only unique or duplicate values"),
    ("formula", "Use a formula to determine which cells to format"),
];

/// Gives a formula rule's box point mode, on the sheet and selection the dialog opened on;
/// other rule types take clicks on the grid as selection.
fn sync_rule_pick(d: &mut Dialog) {
    if d.values.get("ruleType").and_then(Json::as_str) != Some("formula") {
        d.pick = None;
        return;
    }
    if d.pick.is_some() {
        return;
    }
    let sheet = d.values.get("sheet").and_then(Json::as_str).unwrap_or_default().to_string();
    let applies_to = d.values.get("applies_to").and_then(Json::as_str).unwrap_or_default().to_string();
    d.pick = Some(RefPick { key: "formula", sheet, caret: 0, point: None, anchor: CellRef::new(0, 0), refocus: false, applies_to });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_rule_picks_references_and_keeps_the_opening_range() {
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        session.execute("selection.set", json!({"range": "B2:C5"})).unwrap();
        let mut app = SheetApp::new(session, Default::default());
        let sheet = app.session.active().unwrap().wb.active().unwrap().name.clone();
        let mut d = Dialog::open(&mut app, "newFormattingRule", json!({"ruleType": "formula"})).unwrap();
        assert!(d.picks_references());
        assert_eq!(d.pick.as_ref().unwrap().sheet, sheet);

        // A grid click writes the reference into the formula box.
        d.pick_reference(CellRef::new(0, 0), &sheet, false);
        assert_eq!(d.values["formula"], "=$A$1");

        // Moving the selection before OK must not move the rule.
        app.session.execute("selection.set", json!({"range": "D2:E6"})).unwrap();
        let params = super::super::build_params(&d);
        assert_eq!(params["sheet"], sheet.as_str());
        assert_eq!(params["range"], "B2:C5");
    }

    #[test]
    fn a_rule_switched_to_formula_picks_on_the_opening_scope() {
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        session.execute("selection.set", json!({"range": "B2:C5"})).unwrap();
        let mut app = SheetApp::new(session, Default::default());
        let sheet = app.session.active().unwrap().wb.active().unwrap().name.clone();
        let mut d = Dialog::open(&mut app, "newFormattingRule", json!({})).unwrap();
        assert!(!d.picks_references());
        d.values.insert("ruleType".into(), json!("formula"));
        sync_rule_pick(&mut d);
        assert!(d.picks_references());

        app.session.execute("selection.set", json!({"range": "D2:E6"})).unwrap();
        let params = super::super::build_params(&d);
        assert_eq!(params["sheet"], sheet.as_str());
        assert_eq!(params["range"], "B2:C5");
    }

    #[test]
    fn colour_scale_rule_keeps_the_opening_range_without_grid_references() {
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        session.execute("selection.set", json!({"range": "B2:C5"})).unwrap();
        let mut app = SheetApp::new(session, Default::default());
        let sheet = app.session.active().unwrap().wb.active().unwrap().name.clone();
        let d = Dialog::open(&mut app, "newFormattingRule", json!({})).unwrap();
        assert!(!d.picks_references());
        let params = super::super::build_params(&d);
        assert_eq!(params["sheet"], sheet.as_str());
        assert_eq!(params["range"], "B2:C5");
    }

    #[test]
    fn all_six_rule_types_produce_valid_engine_rules() {
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        session.execute("selection.set", json!({"range": "A1:A5"})).unwrap();
        let mut app = SheetApp::new(session, Default::default());
        for (rule_type, extra) in [
            ("allCells", json!({"style": "dataBar"})),
            ("cellsThatContain", json!({"containKind": "cellValue", "cellOp": "greater", "val1": "10"})),
            ("topBottom", json!({"topBottomDir": "top", "rank": 3})),
            ("aboveBelow", json!({"aboveBelowDir": "above"})),
            ("uniqueDuplicate", json!({"uniqueDupKind": "duplicate"})),
            ("formula", json!({"formula": "=A1>5"})),
        ] {
            let mut d = Dialog::open(&mut app, "newFormattingRule", json!({"ruleType": rule_type})).unwrap();
            if let Some(m) = extra.as_object() {
                for (k, v) in m {
                    d.values.insert(k.clone(), v.clone());
                }
            }
            let params = super::super::build_params(&d);
            app.run("home.conditionalFormat", params).unwrap_or_else(|e| panic!("rule {rule_type} failed: {e}"));
        }
        assert_eq!(app.session.active().unwrap().wb.active().unwrap().cond_formats.len(), 6);
    }
}
