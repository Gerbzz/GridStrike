//! Design tokens and fonts.
//!
//! Colours are our own, tuned to read like a modern desktop spreadsheet. Fonts come from egui's
//! bundled faces and the operating system at runtime: the UI uses the platform UI font, cells use
//! the best available match for the workbook font (Calibri/Carlito/Aptos/Arial…), and egui's
//! bundled Ubuntu/Hack/egui-icons and monochrome emoji faces are the last resort. A build with
//! `CRAFT_FONTS_DIR` also embeds the permitted OFL craft-fonts faces (barred Adobe/Source/Noto CJK
//! families never enter it, and a web build keeps only its explicit allowlist). Native builds opt
//! into craft-fonts' OFL LXGW Chinese face, so a host without a Han system face still draws Chinese
//! interface text; no font file is stored in this repo.
//!
//! Chrome colours belong in [`Tokens`], each with a light and a dark value; colours
//! drawn on the sheet keep their light value in both themes, because the sheet stays white. The
//! foreground/background pairs are listed in `contrast_tests`, which holds them to WCAG 2 (4.5:1
//! for text, 3:1 for glyphs) in both themes: a new token goes there too.

use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use egui::epaint::text::Blob;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};

mod font_fallback;
mod font_setup;

pub use font_fallback::symbol_face_installed;
#[cfg(test)]
use font_fallback::{
    Indic, PREFERRED_ARABIC, arabic, cjk_han_japanese, cjk_han_simplified, cjk_hangul, fallback_faces, hebrew, indic, lao, load_faces,
    preferred_file, symbols_more, thai,
};
#[cfg(all(test, unix, not(target_os = "macos")))]
use font_fallback::{covers_arabic, fontconfig_arabic, parse_fc_match};
use font_setup::pick;
pub use font_setup::{
    CELL, CELL_BOLD, CELL_BOLD_ITALIC, CELL_ITALIC, CraftFont, HanOrder, MATH, MATH_BOLD, MATH_ITALIC, MONO, SERIF, SERVED_FONTS, ServedFace, UI,
    UI_BOLD, available_text, cell_family, cell_text_width, chinese_font_loaded, craft_embedded_faces, craft_font_scripts, craft_fonts_cover,
    craft_fonts_loaded, craft_fonts_required, font_definitions, font_definitions_for_language, font_definitions_with, pinned_font_definitions,
    symbol_fallback, ui_bold, ui_font,
};
#[cfg(test)]
use font_setup::{candidates, craft_font_faces, font_definitions_impl, try_load};
#[cfg(test)]
pub(crate) use font_setup::{drop_unparseable_fonts, font_parses};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub dark_canvas: bool,
    /// Outer window title-bar frame (`#000000` in Spotify Dark, `#F3F3F3` in Light).
    pub title_bar: Color32,
    pub window: Color32,
    pub ribbon: Color32,
    pub ribbon_border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub accent_dark: Color32,
    pub accent_soft: Color32,
    /// Subtle GridStrike signature orange highlight (brand emblem & architectural hairline).
    pub strike_accent: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub separator: Color32,
    pub grid_bg: Color32,
    /// Behind the pages in Page Layout view.
    pub desk: Color32,
    pub gridline: Color32,
    /// Normal view's dashed page breaks. The grid is white in both themes, so this stays dark.
    pub page_break: Color32,
    pub header_bg: Color32,
    pub header_text: Color32,
    pub header_line: Color32,
    pub header_sel_bg: Color32,
    pub header_sel_text: Color32,
    pub header_all_bg: Color32,
    pub sel_fill: Color32,
    /// The tint over the active cell's row (File ▸ Options ▸ General).
    pub active_row: Color32,
    pub sel_border: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub tab_bar: Color32,
    pub tab_active: Color32,
    pub status_bar: Color32,
    pub cell_text: Color32,
    pub menu_bg: Color32,
    pub shadow: Color32,
    pub danger: Color32,
    /// Background error checking: the corner triangle, and the warning button's diamond and mark.
    pub error_check_green: Color32,
    pub warning_fill: Color32,
    pub warning_ink: Color32,
    /// Info-bar (notice strip) fills, by severity.
    pub notice_warn_bg: Color32,
    pub notice_warn_border: Color32,
    pub notice_info_bg: Color32,
    pub notice_info_border: Color32,
    /// Text and glyphs drawn on an `accent` fill (primary buttons, switched-on toggles).
    pub on_accent: Color32,
    /// The category palette, indexed by [`Cat`]: the coloured parts of icons, gallery highlights.
    pub cat: [Color32; 8],
    /// The page colour inside icons (documents, cells, clipboards).
    pub paper: Color32,
    /// Reference colours for formulas edited in the window-coloured formula bar.
    pub ref_colors: [Color32; 8],
    /// Reference colours on the sheet (outlines and the in-cell editor). The sheet stays white.
    pub sheet_ref_colors: [Color32; 8],
    /// Code colours in the code editor (and the window-coloured fields it sits in).
    pub syntax: Syntax,
    /// The message box warning disc and its glyph.
    pub warning: Color32,
    pub on_warning: Color32,
    /// Controls drawn on the sheet (filter and validation buttons, object handles). They follow
    /// the sheet, so they are light in both themes.
    pub sheet_control_bg: Color32,
    pub sheet_control_border: Color32,
    pub sheet_control_text: Color32,
    /// A placeholder fill on the sheet (a picture that has not loaded), and a form slider's track.
    pub sheet_track: Color32,
    /// A form slider's thumb.
    pub sheet_thumb: Color32,
    /// A form button or spin arrow under the pointer, and pressed.
    pub sheet_control_hover: Color32,
    pub sheet_control_pressed: Color32,
    /// The filled part of a form slider's track (from the minimum to the thumb).
    pub sheet_fill: Color32,
    /// The ring around the form control that takes the arrow keys.
    pub sheet_focus: Color32,
    /// The macro recording dot (Record Macro, the status bar).
    pub recording: Color32,
    /// A breakpoint dot in the macro step editor's gutter.
    pub breakpoint: Color32,
    /// Macro overlays on the sheet (Check and debugging): the inputs, the cells the macro writes,
    /// the cells it would write over, and the current step's target. Sheet colours.
    pub sheet_macro_input: Color32,
    pub sheet_macro_footprint: Color32,
    pub sheet_macro_conflict: Color32,
    pub sheet_macro_target: Color32,
    /// The PY badge in the formula bar (Python mode) and its text.
    pub badge_py: Color32,
    pub on_badge: Color32,
    /// The PY tag on a Python cell and its text. They follow the sheet, so they are the same in
    /// both themes.
    pub sheet_py_tag: Color32,
    pub on_sheet_py_tag: Color32,
    /// Trace arrows on the sheet: precedents and dependents, and the links Trace Error follows
    /// between cells showing an error. Sheet colours.
    pub sheet_trace_arrow: Color32,
    pub sheet_trace_error: Color32,
}

/// The eight category colours, in the order of [`Tokens::cat`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cat {
    Blue,
    Green,
    Orange,
    Red,
    Purple,
    Teal,
    Amber,
    Slate,
}

impl Cat {
    pub const ALL: [Cat; 8] = [Cat::Blue, Cat::Green, Cat::Orange, Cat::Red, Cat::Purple, Cat::Teal, Cat::Amber, Cat::Slate];
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Reference colours on a paper-white sheet. The light theme's formula bar is white too, so it uses them as well.
const SHEET_REF_COLORS: [Color32; 8] =
    [rgb(0x2E6FD8), rgb(0xD03C3C), rgb(0x7A4FC9), rgb(0x23803D), rgb(0xB5531A), rgb(0x16798A), rgb(0xB83B8E), rgb(0x77681A)];
/// Reference colours on the dark charcoal worksheet canvas.
const DARK_SHEET_REF_COLORS: [Color32; 8] =
    [rgb(0x74AAFF), rgb(0xFF8282), rgb(0xC4A2FF), rgb(0x5CE08B), rgb(0xFB923C), rgb(0x52D4E4), rgb(0xF084CC), rgb(0xDEC957)];
/// Macro overlays on a paper-white sheet.
const SHEET_MACRO_INPUT: Color32 = rgb(0x2E6FD8);
const SHEET_MACRO_FOOTPRINT: Color32 = rgb(0x23803D);
const SHEET_MACRO_CONFLICT: Color32 = rgb(0xC42B1C);
const SHEET_MACRO_TARGET: Color32 = rgb(0x6B3FC0);
/// Macro overlays on the dark charcoal worksheet canvas.
const DARK_SHEET_MACRO_INPUT: Color32 = rgb(0x74AAFF);
const DARK_SHEET_MACRO_FOOTPRINT: Color32 = rgb(0x4ADE80);
const DARK_SHEET_MACRO_CONFLICT: Color32 = rgb(0xFF7A70);
const DARK_SHEET_MACRO_TARGET: Color32 = rgb(0xC4A2FF);
/// Trace arrows on a paper-white sheet.
const SHEET_TRACE_ARROW: Color32 = rgb(0x1F5FC9);
const SHEET_TRACE_ERROR: Color32 = rgb(0xD13438);
/// Trace arrows on the dark charcoal worksheet canvas.
const DARK_SHEET_TRACE_ARROW: Color32 = rgb(0x6AA6FF);
const DARK_SHEET_TRACE_ERROR: Color32 = rgb(0xFF7A78);

/// Code colours for one background; plain text uses the surface's own text colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Syntax {
    pub keyword: Color32,
    pub string: Color32,
    pub number: Color32,
    pub comment: Color32,
    pub builtin: Color32,
}

const LIGHT_SYNTAX: Syntax =
    Syntax { keyword: rgb(0x0B57B3), string: rgb(0xA3361B), number: rgb(0x157A5A), comment: rgb(0x595959), builtin: rgb(0x7B3FB5) };
const DARK_SYNTAX: Syntax =
    Syntax { keyword: rgb(0x6FAEFF), string: rgb(0xFB923C), number: rgb(0x7FD1A8), comment: rgb(0xA3A3A3), builtin: rgb(0xC69BF2) };
const SHEET_CONTROL_BG: Color32 = rgb(0xF5F5F5);
const SHEET_CONTROL_BORDER: Color32 = rgb(0x767676);
const SHEET_CONTROL_TEXT: Color32 = rgb(0x1A1A1A);
const SHEET_TRACK: Color32 = rgb(0xD8D8D8);
const SHEET_THUMB: Color32 = rgb(0x595959);
const SHEET_CONTROL_HOVER: Color32 = rgb(0xE8E8E8);
const SHEET_CONTROL_PRESSED: Color32 = rgb(0xD6D6D6);
const SHEET_FILL: Color32 = rgb(0xC2410C);
const SHEET_FOCUS: Color32 = rgb(0xC2410C);
/// The PY tag on Python cells: high-contrast PWDS Strike Orange on light sheet, white text on it.
const SHEET_PY_TAG: Color32 = rgb(0xC2410C);

const DARK_SHEET_CONTROL_BG: Color32 = rgb(0x242424);
const DARK_SHEET_CONTROL_BORDER: Color32 = rgb(0x727272);
const DARK_SHEET_CONTROL_TEXT: Color32 = Color32::WHITE;
const DARK_SHEET_TRACK: Color32 = rgb(0x282828);
const DARK_SHEET_THUMB: Color32 = rgb(0xB3B3B3);
const DARK_SHEET_CONTROL_HOVER: Color32 = rgb(0x2A2A2A);
const DARK_SHEET_CONTROL_PRESSED: Color32 = rgb(0x333333);
const DARK_SHEET_FILL: Color32 = rgb(0xF97316);
const DARK_SHEET_FOCUS: Color32 = rgb(0xF97316);
const DARK_SHEET_PY_TAG: Color32 = rgb(0xF97316);

fn dark_canvas_id() -> egui::Id {
    egui::Id::unique("gridstrike.dark_canvas")
}

/// Records whether Dark Mode uses the obsidian dark worksheet canvas (`true`) or classic white paper (`false`).
pub fn set_dark_canvas(ctx: &egui::Context, dark_canvas: bool) {
    ctx.data_mut(|d| d.insert_temp(dark_canvas_id(), dark_canvas));
}

/// Whether Dark Mode currently uses the dark worksheet canvas (defaults to `true`).
pub fn dark_canvas_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(dark_canvas_id())).unwrap_or(true)
}

impl Tokens {
    pub fn light() -> Tokens {
        Tokens::palette(false, false)
    }

    pub fn dark() -> Tokens {
        Tokens::palette(true, true)
    }

    /// Dark Studio chrome paired with a classic paper-white worksheet surface.
    pub fn dark_paper() -> Tokens {
        Tokens::palette(true, false)
    }

    pub fn for_mode(dark: bool, dark_canvas: bool) -> Tokens {
        Tokens::palette(dark, dark && dark_canvas)
    }

    /// True when the worksheet grid itself uses the dark obsidian surface.
    pub fn dark_sheet(&self) -> bool {
        self.dark && self.dark_canvas
    }

    /// One palette for both modes: clean neutral Light theme and Spotify pure neutral matte
    /// charcoal Dark theme (`#000000`/`#121212`/`#181818`/`#242424`/`#282828`, zero blue tint),
    /// paired with PWDS Strike Orange (`#F97316` in Dark, `#C2410C` in Light) and optional
    /// Dark Worksheet Canvas (`dark_canvas`).
    fn palette(dark: bool, dark_canvas: bool) -> Tokens {
        let dark_sheet = dark && dark_canvas;
        Tokens {
            dark,
            dark_canvas: dark_sheet,
            title_bar: pick(dark, rgb(0xF3F3F3), Color32::BLACK),
            window: pick(dark, rgb(0xF3F3F3), rgb(0x121212)),
            ribbon: pick(dark, Color32::WHITE, rgb(0x181818)),
            ribbon_border: pick(dark, rgb(0xD9D9D9), rgb(0x2A2A2A)),
            text: pick(dark, rgb(0x1A1A1A), Color32::WHITE),
            text_dim: pick(dark, rgb(0x595959), rgb(0xB3B3B3)),
            text_disabled: pick(dark, rgb(0x8C8C8C), rgb(0x727272)),
            accent: pick(dark, rgb(0xC2410C), rgb(0xF97316)),
            accent_dark: pick(dark, rgb(0x9A3412), rgb(0xEA580C)),
            accent_soft: pick(dark, rgb(0xFDECE3), rgb(0x301E12)),
            strike_accent: pick(dark, rgb(0xEA580C), rgb(0xFB923C)),
            hover: pick(dark, rgb(0xE6E6E6), rgb(0x242424)),
            pressed: pick(dark, rgb(0xD9D9D9), rgb(0x282828)),
            separator: pick(dark, rgb(0xD4D4D4), rgb(0x333333)),
            grid_bg: pick(dark_sheet, Color32::WHITE, rgb(0x121212)),
            desk: pick(dark, rgb(0xE2E2E2), Color32::BLACK),
            gridline: pick(dark_sheet, rgb(0xE5E5E5), rgb(0x262626)),
            page_break: pick(dark_sheet, rgb(0x595959), rgb(0x8C8C8C)),
            header_bg: pick(dark, rgb(0xF7F7F7), rgb(0x181818)),
            header_text: pick(dark, rgb(0x4A4A4A), rgb(0xB3B3B3)),
            header_line: pick(dark, rgb(0xD4D4D4), rgb(0x2A2A2A)),
            header_sel_bg: pick(dark, rgb(0xFDE7DA), rgb(0x301E12)),
            header_sel_text: pick(dark, rgb(0x9A3412), rgb(0xFB923C)),
            header_all_bg: pick(dark, rgb(0xFAD9C6), rgb(0x3D2414)),
            sel_fill: pick(
                dark_sheet,
                Color32::from_rgba_unmultiplied(0xEA, 0x58, 0x0C, 0x1E),
                Color32::from_rgba_unmultiplied(0xF9, 0x73, 0x16, 0x29),
            ),
            active_row: pick(
                dark_sheet,
                Color32::from_rgba_unmultiplied(0xEA, 0x58, 0x0C, 0x1E),
                Color32::from_rgba_unmultiplied(0xF9, 0x73, 0x16, 0x1F),
            ),
            sel_border: pick(dark_sheet, rgb(0xC2410C), rgb(0xF97316)),
            input_bg: pick(dark, Color32::WHITE, rgb(0x242424)),
            input_border: pick(dark, rgb(0xCCCCCC), rgb(0x333333)),
            tab_bar: pick(dark, rgb(0xEDEDED), rgb(0x121212)),
            tab_active: pick(dark, Color32::WHITE, rgb(0x242424)),
            status_bar: pick(dark, rgb(0xEDEDED), Color32::BLACK),
            cell_text: pick(dark_sheet, rgb(0x141414), Color32::WHITE),
            menu_bg: pick(dark, Color32::WHITE, rgb(0x181818)),
            shadow: pick(dark, Color32::from_black_alpha(38), Color32::from_black_alpha(140)),
            danger: pick(dark, rgb(0xB91C1C), rgb(0xFF8A80)),
            error_check_green: pick(dark_sheet, rgb(0x15803D), rgb(0x4ADE80)),
            warning_fill: rgb(0xF2B705),
            warning_ink: Color32::BLACK,
            notice_warn_bg: pick(dark, rgb(0xFFF4CE), rgb(0x332810)),
            notice_warn_border: pick(dark, rgb(0xE0B454), rgb(0x8F6D22)),
            notice_info_bg: pick(dark, rgb(0xF4F4F4), rgb(0x242424)),
            notice_info_border: pick(dark, rgb(0xC4C4C4), rgb(0x525252)),
            on_accent: pick(dark, Color32::WHITE, Color32::BLACK),
            cat: pick(
                dark,
                [rgb(0x2563EB), rgb(0x15803D), rgb(0xC2410C), rgb(0xC42B23), rgb(0x7C3AED), rgb(0x0F766E), rgb(0x9A6300), rgb(0x525252)],
                [rgb(0x60A5FA), rgb(0x4ADE80), rgb(0xF97316), rgb(0xF87171), rgb(0xC084FC), rgb(0x2DD4BF), rgb(0xFBBF24), rgb(0xA3A3A3)],
            ),
            paper: pick(dark, Color32::WHITE, rgb(0x333333)),
            ref_colors: pick(dark, SHEET_REF_COLORS, DARK_SHEET_REF_COLORS),
            sheet_ref_colors: pick(dark_sheet, SHEET_REF_COLORS, DARK_SHEET_REF_COLORS),
            syntax: pick(dark, LIGHT_SYNTAX, DARK_SYNTAX),
            warning: rgb(0xF2C32E),
            on_warning: rgb(0x141414),
            sheet_control_bg: pick(dark_sheet, SHEET_CONTROL_BG, DARK_SHEET_CONTROL_BG),
            sheet_control_border: pick(dark_sheet, SHEET_CONTROL_BORDER, DARK_SHEET_CONTROL_BORDER),
            sheet_control_text: pick(dark_sheet, SHEET_CONTROL_TEXT, DARK_SHEET_CONTROL_TEXT),
            sheet_track: pick(dark_sheet, SHEET_TRACK, DARK_SHEET_TRACK),
            sheet_thumb: pick(dark_sheet, SHEET_THUMB, DARK_SHEET_THUMB),
            sheet_control_hover: pick(dark_sheet, SHEET_CONTROL_HOVER, DARK_SHEET_CONTROL_HOVER),
            sheet_control_pressed: pick(dark_sheet, SHEET_CONTROL_PRESSED, DARK_SHEET_CONTROL_PRESSED),
            sheet_fill: pick(dark_sheet, SHEET_FILL, DARK_SHEET_FILL),
            sheet_focus: pick(dark_sheet, SHEET_FOCUS, DARK_SHEET_FOCUS),
            recording: pick(dark, rgb(0xB91C1C), rgb(0xFF7466)),
            breakpoint: pick(dark, rgb(0xC62828), rgb(0xFF7882)),
            sheet_macro_input: pick(dark_sheet, SHEET_MACRO_INPUT, DARK_SHEET_MACRO_INPUT),
            sheet_macro_footprint: pick(dark_sheet, SHEET_MACRO_FOOTPRINT, DARK_SHEET_MACRO_FOOTPRINT),
            sheet_macro_conflict: pick(dark_sheet, SHEET_MACRO_CONFLICT, DARK_SHEET_MACRO_CONFLICT),
            sheet_macro_target: pick(dark_sheet, SHEET_MACRO_TARGET, DARK_SHEET_MACRO_TARGET),
            badge_py: pick(dark, SHEET_PY_TAG, rgb(0xF97316)),
            on_badge: pick(dark, Color32::WHITE, Color32::BLACK),
            sheet_py_tag: pick(dark_sheet, SHEET_PY_TAG, DARK_SHEET_PY_TAG),
            on_sheet_py_tag: pick(dark_sheet, Color32::WHITE, Color32::BLACK),
            sheet_trace_arrow: pick(dark_sheet, SHEET_TRACE_ARROW, DARK_SHEET_TRACE_ARROW),
            sheet_trace_error: pick(dark_sheet, SHEET_TRACE_ERROR, DARK_SHEET_TRACE_ERROR),
        }
    }

    pub fn get(ctx: &egui::Context) -> Tokens {
        Tokens::for_mode(ctx.global_style().visuals.dark_mode, dark_canvas_enabled(ctx))
    }

    /// The ring around a focused control on a popup or menu surface. The sheet's own focus colour
    /// is too dim on the dark popup (2.5:1), so this follows the theme's accent instead.
    pub fn popup_focus_ring(&self) -> Color32 {
        self.accent
    }

    /// One colour of the category palette.
    pub fn cat(&self, c: Cat) -> Color32 {
        self.cat.get(c as usize).copied().unwrap_or(self.text)
    }

    /// The reference colour for a formula's `index`-th reference, on the bar or on the sheet.
    pub fn ref_color(&self, index: usize, on_sheet: bool) -> Color32 {
        let set = if on_sheet { &self.sheet_ref_colors } else { &self.ref_colors };
        set.get(index % set.len()).copied().unwrap_or(self.text)
    }
}

/// WCAG 2 relative luminance of an opaque colour.
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG 2 contrast ratio between two opaque colours (1 to 21).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Installs light and dark token visuals in both theme slots, keeps the 2-3 px widget and 8-10 px window/menu corner radii from 0.36, and sets spacing, text styles and the active theme.
pub fn apply(ctx: &egui::Context, dark: bool) {
    // Install both palettes before System can switch between the style slots.
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let dark = theme == egui::Theme::Dark;
        let t = if dark { Tokens::dark() } else { Tokens::light() };
        let mut v = if dark { Visuals::dark() } else { Visuals::light() };
        v.panel_fill = t.window;
        v.window_fill = t.menu_bg;
        v.window_stroke = Stroke::new(1.0, t.ribbon_border);
        v.faint_bg_color = if dark { rgb(0x1E1E1E) } else { blend(t.menu_bg, t.window, 0.55) };
        v.extreme_bg_color = t.input_bg;
        v.selection.bg_fill = t.accent_soft;
        v.selection.stroke = Stroke::new(1.0, t.accent);
        v.hyperlink_color = t.accent;
        v.widgets.noninteractive.bg_fill = t.window;
        v.widgets.noninteractive.weak_bg_fill = t.window;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.ribbon_border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.inactive.bg_fill = if dark { rgb(0x242424) } else { blend(t.menu_bg, t.window, 0.65) };
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, t.input_border);
        v.widgets.hovered.bg_fill = if dark { rgb(0x282828) } else { t.hover };
        v.widgets.hovered.weak_bg_fill = t.hover;
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, t.strike_accent);
        v.widgets.active.bg_fill = if dark { rgb(0x333333) } else { t.pressed };
        v.widgets.active.weak_bg_fill = t.pressed;
        v.widgets.active.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.active.bg_stroke = Stroke::new(1.0, t.accent_dark);
        v.widgets.open.bg_fill = t.hover;
        v.widgets.open.weak_bg_fill = t.hover;
        v.widgets.open.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.open.bg_stroke = Stroke::new(1.0, t.accent);
        // 0.37 raises the default widget corner radii; GridCraft keeps its 0.36 shape (#8617).
        v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(2);
        v.widgets.inactive.corner_radius = egui::CornerRadius::same(2);
        v.widgets.hovered.corner_radius = egui::CornerRadius::same(3);
        v.widgets.active.corner_radius = egui::CornerRadius::same(2);
        v.widgets.open.corner_radius = egui::CornerRadius::same(2);
        v.window_corner_radius = egui::CornerRadius::same(10);
        v.menu_corner_radius = egui::CornerRadius::same(8);
        v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: t.shadow };
        ctx.set_visuals_of(theme, v);
    }
    ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        s.text_styles.insert(egui::TextStyle::Body, ui_font(13.0));
        s.text_styles.insert(egui::TextStyle::Button, ui_font(13.0));
        s.text_styles.insert(egui::TextStyle::Small, ui_font(11.0));
        s.text_styles.insert(egui::TextStyle::Heading, ui_bold(18.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::new(12.0, FontFamily::Name(MONO.into())));
    });
}

/// Linearly blends opaque colour `a` toward `b` by `t` (`0.0 = a`, `1.0 = b`).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// High-contrast automatic ink (`#141414` or `#FFFFFF`) for an opaque cell fill.
pub fn ink_on(bg: Color32) -> Color32 {
    if luminance(bg) > 0.28 { rgb(0x141414) } else { Color32::WHITE }
}

/// Adapts light-authored spreadsheet fills (white KPI cards, pastel table bands) onto a neutral
/// charcoal dark worksheet canvas while keeping saturated headers, status pills and heat-map colors intact.
pub fn adapt_fill_for_dark_canvas(fill: Color32, grid_bg: Color32) -> Color32 {
    let lum = luminance(fill);
    if lum < 0.62 {
        return fill;
    }
    let (r, g, b) = (fill.r(), fill.g(), fill.b());
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    let chroma = max_c - min_c;
    // Neutral white or light gray card fills become subtle elevated neutral charcoal surfaces.
    if chroma <= 18 {
        let lift = if lum > 0.92 { 0.05 } else { 0.09 };
        return blend(grid_bg, Color32::WHITE, lift);
    }
    // Pastel table bands keep their hue identity at low-glare charcoal luminance.
    let base = blend(grid_bg, Color32::WHITE, 0.06);
    let norm = |c: u8| ((f32::from(c - min_c) / f32::from(chroma)) * 185.0 + 45.0) as u8;
    let hue_tint = Color32::from_rgb(norm(r), norm(g), norm(b));
    let strength = (f32::from(chroma) / 140.0).clamp(0.14, 0.28);
    blend(base, hue_tint, strength)
}

/// Lifts a dark-authored cell ink colour onto a dark worksheet canvas so body text is crisp (>= 7:1)
/// and coloured inks always exceed WCAG AA while preserving their hue.
pub fn ensure_contrast_on_dark(fg: Color32, bg: Color32) -> Color32 {
    let (r, g, b) = (fg.r(), fg.g(), fg.b());
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    if chroma <= 24 && luminance(fg) < 0.25 {
        return Color32::WHITE;
    }
    let target_ratio = if chroma <= 32 { 8.0 } else { 6.5 };
    if contrast(fg, bg) >= target_ratio {
        return fg;
    }
    let target = Color32::WHITE;
    for step in 1..=20 {
        let candidate = blend(fg, target, step as f32 / 20.0);
        if contrast(candidate, bg) >= target_ratio {
            return candidate;
        }
    }
    target
}

/// Model colour → egui colour.
pub fn color32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    /// Body text needs 4.5:1 (WCAG AA); glyphs, icons and other graphics need 3:1.
    const TEXT: f32 = 4.5;
    const GLYPH: f32 = 3.0;

    /// Every foreground/background pair the chrome draws: ribbon, popups, dialogs, panes, formula
    /// bar, status bar, plus the colours that sit on the white sheet.
    fn pairs(t: &Tokens) -> Vec<(String, Color32, Color32, f32)> {
        let mut v: Vec<(String, Color32, Color32, f32)> = Vec::new();
        let mut add = |name: &str, fg: Color32, bg: Color32, min: f32| v.push((name.to_string(), fg, bg, min));
        let surfaces = [
            ("title bar", t.title_bar),
            ("window", t.window),
            ("ribbon", t.ribbon),
            ("menu", t.menu_bg),
            ("input", t.input_bg),
            ("status bar", t.status_bar),
            ("tab bar", t.tab_bar),
            ("active tab", t.tab_active),
            ("hover", t.hover),
        ];
        for (name, bg) in surfaces {
            add(&format!("text on {name}"), t.text, bg, TEXT);
            add(&format!("dim text on {name}"), t.text_dim, bg, TEXT);
            add(&format!("accent glyph on {name}"), t.accent, bg, GLYPH);
            add(&format!("danger on {name}"), t.danger, bg, TEXT);
        }
        add("text on pressed", t.text, t.pressed, TEXT);
        add("accent text (File, contextual tabs) on window", t.accent, t.window, TEXT);
        for (name, bg) in [("ribbon", t.ribbon), ("menu", t.menu_bg), ("hover", t.hover), ("pressed", t.pressed)] {
            for c in Cat::ALL {
                add(&format!("{c:?} icon colour on {name}"), t.cat(c), bg, GLYPH);
            }
        }
        add("icon stroke on paper", t.text, t.paper, GLYPH);
        add("on_accent on accent", t.on_accent, t.accent, TEXT);
        add("warning glyph", t.on_warning, t.warning, TEXT);
        add("notice text (warning)", t.text, t.notice_warn_bg, TEXT);
        add("notice text (info)", t.text, t.notice_info_bg, TEXT);
        add("header text", t.header_text, t.header_bg, TEXT);
        add("selected header text", t.header_sel_text, t.header_sel_bg, TEXT);
        for (i, c) in t.ref_colors.iter().enumerate() {
            add(&format!("formula bar reference {i}"), *c, t.input_bg, TEXT);
        }
        let s = t.syntax;
        for (name, c) in [("keyword", s.keyword), ("string", s.string), ("number", s.number), ("comment", s.comment), ("builtin", s.builtin)] {
            add(&format!("code {name} on input"), c, t.input_bg, TEXT);
        }
        // On the sheet.
        add("cell text", t.cell_text, t.grid_bg, TEXT);
        for (i, c) in t.sheet_ref_colors.iter().enumerate() {
            add(&format!("sheet reference {i}"), *c, t.grid_bg, TEXT);
        }
        add("selection border on sheet", t.sel_border, t.grid_bg, GLYPH);
        add("sheet control text", t.sheet_control_text, t.sheet_control_bg, TEXT);
        add("sheet control border on sheet", t.sheet_control_border, t.grid_bg, GLYPH);
        add("slider thumb on track", t.sheet_thumb, t.sheet_track, GLYPH);
        add("sheet control text on hover", t.sheet_control_text, t.sheet_control_hover, TEXT);
        add("sheet control text when pressed", t.sheet_control_text, t.sheet_control_pressed, TEXT);
        add("slider fill on sheet", t.sheet_fill, t.grid_bg, GLYPH);
        add("slider fill on track", t.sheet_fill, t.sheet_track, GLYPH);
        add("control focus ring on sheet", t.sheet_focus, t.grid_bg, GLYPH);
        for (name, bg) in [("menu", t.menu_bg), ("hover", t.hover), ("pressed", t.pressed)] {
            add(&format!("popup control focus ring on {name}"), t.popup_focus_ring(), bg, GLYPH);
        }
        add("recording dot on ribbon", t.recording, t.ribbon, GLYPH);
        add("recording dot on status bar", t.recording, t.status_bar, GLYPH);
        for (name, c) in [
            ("macro input", t.sheet_macro_input),
            ("macro footprint", t.sheet_macro_footprint),
            ("macro conflict", t.sheet_macro_conflict),
            ("macro target", t.sheet_macro_target),
        ] {
            add(&format!("{name} outline on sheet"), c, t.grid_bg, GLYPH);
        }
        add("trace arrow on sheet", t.sheet_trace_arrow, t.grid_bg, GLYPH);
        add("trace error arrow on sheet", t.sheet_trace_error, t.grid_bg, GLYPH);
        // The macro step editor: breakpoint dots in the gutter, error markers, the current step.
        add("breakpoint on window", t.breakpoint, t.window, GLYPH);
        add("breakpoint on current step", t.breakpoint, t.accent_soft, GLYPH);
        add("text on current step", t.text, t.accent_soft, TEXT);
        add("current step arrow", t.accent, t.accent_soft, GLYPH);
        add("error marker on window", t.danger, t.window, GLYPH);
        add("PY badge text", t.on_badge, t.badge_py, TEXT);
        add("PY badge on window", t.badge_py, t.window, GLYPH);
        add("PY badge on input", t.badge_py, t.input_bg, GLYPH);
        add("PY tag text", t.on_sheet_py_tag, t.sheet_py_tag, TEXT);
        add("PY tag on sheet", t.sheet_py_tag, t.grid_bg, GLYPH);
        v
    }

    #[test]
    fn token_pairs_meet_wcag_contrast_in_both_themes() {
        let mut failures = Vec::new();
        for (label, t) in [("light", Tokens::light()), ("dark (dark canvas)", Tokens::dark()), ("dark (paper canvas)", Tokens::dark_paper())] {
            for (name, fg, bg, min) in pairs(&t) {
                let ratio = contrast(fg, bg);
                if ratio < min {
                    failures.push(format!("{label} theme: {name} is {ratio:.2}:1, needs {min}:1"));
                }
            }
        }
        assert!(failures.is_empty(), "contrast failures:\n{}", failures.join("\n"));
    }

    #[test]
    fn contrast_matches_wcag_reference_values() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
        // #767676 on white is the classic 4.54:1 grey.
        assert!((contrast(rgb(0x767676), Color32::WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn sheet_tokens_follow_the_sheet_not_the_theme() {
        let (l, d_paper, d_canvas) = (Tokens::light(), Tokens::dark_paper(), Tokens::dark());
        assert_eq!(l.grid_bg, d_paper.grid_bg);
        assert_eq!(l.sheet_ref_colors, d_paper.sheet_ref_colors);
        assert_eq!(
            (l.sheet_control_bg, l.sheet_control_border, l.sheet_control_text, l.sheet_track),
            (d_paper.sheet_control_bg, d_paper.sheet_control_border, d_paper.sheet_control_text, d_paper.sheet_track)
        );
        assert_eq!(
            (l.sheet_thumb, l.sheet_control_hover, l.sheet_control_pressed, l.sheet_fill, l.sheet_focus),
            (d_paper.sheet_thumb, d_paper.sheet_control_hover, d_paper.sheet_control_pressed, d_paper.sheet_fill, d_paper.sheet_focus)
        );
        assert_eq!(
            (l.sheet_macro_input, l.sheet_macro_footprint, l.sheet_macro_conflict, l.sheet_macro_target),
            (d_paper.sheet_macro_input, d_paper.sheet_macro_footprint, d_paper.sheet_macro_conflict, d_paper.sheet_macro_target)
        );
        assert_eq!((l.sheet_trace_arrow, l.sheet_trace_error), (d_paper.sheet_trace_arrow, d_paper.sheet_trace_error));
        assert_ne!(l.grid_bg, d_canvas.grid_bg, "dark mode defaults to low-glare dark worksheet canvas");
        assert!(contrast(d_canvas.cell_text, d_canvas.grid_bg) >= 10.0);
        for c in Cat::ALL {
            assert_ne!(l.cat(c), d_canvas.cat(c), "{c:?} has a dark-mode value of its own");
        }
    }

    #[test]
    fn dark_theme_surfaces_are_pure_neutral_spotify_charcoal_with_strike_orange_accent() {
        let d = Tokens::dark();
        // Pure neutral grays (R == G == B): zero blue/navy/purple dark tint.
        for (name, c) in [
            ("title_bar", d.title_bar),
            ("desk", d.desk),
            ("status_bar", d.status_bar),
            ("window", d.window),
            ("grid_bg", d.grid_bg),
            ("tab_bar", d.tab_bar),
            ("ribbon", d.ribbon),
            ("menu_bg", d.menu_bg),
            ("header_bg", d.header_bg),
            ("input_bg", d.input_bg),
            ("hover", d.hover),
            ("tab_active", d.tab_active),
            ("pressed", d.pressed),
            ("ribbon_border", d.ribbon_border),
            ("separator", d.separator),
            ("input_border", d.input_border),
            ("text", d.text),
            ("text_dim", d.text_dim),
            ("text_disabled", d.text_disabled),
            ("paper", d.paper),
        ] {
            assert_eq!((c.r(), c.g()), (c.g(), c.b()), "dark surface {name} must be pure neutral charcoal (R==G==B), got {c:?}");
        }
        assert_eq!(d.title_bar, Color32::BLACK);
        assert_eq!(d.window, rgb(0x121212));
        assert_eq!(d.grid_bg, rgb(0x121212));
        assert_eq!(d.ribbon, rgb(0x181818));
        assert_eq!(d.hover, rgb(0x242424));
        assert_eq!(d.pressed, rgb(0x282828));
        assert_eq!(d.accent, rgb(0xF97316));
        assert_eq!(d.strike_accent, rgb(0xFB923C));
        assert_eq!(d.accent_dark, rgb(0xEA580C));
        assert_eq!(d.on_accent, Color32::BLACK);
        assert!(contrast(d.on_accent, d.accent) >= 7.0, "pure black on #F97316 must exceed WCAG AAA 7:1");
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
