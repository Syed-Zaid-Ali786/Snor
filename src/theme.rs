//! Blue hour: the editor and installer share every surface and interaction state.
use eframe::egui;

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(157, 202, 192);
pub const ON_ACCENT: egui::Color32 = egui::Color32::from_rgb(23, 40, 43);
pub fn accent() -> egui::Color32 {
    ACCENT
}
pub fn on_accent() -> egui::Color32 {
    ON_ACCENT
}
pub fn text() -> egui::Color32 {
    egui::Color32::from_rgb(205, 214, 218)
}
pub fn text_strong() -> egui::Color32 {
    egui::Color32::from_rgb(230, 235, 234)
}
pub fn text_bright() -> egui::Color32 {
    egui::Color32::from_rgb(241, 243, 238)
}
pub fn dim_text() -> egui::Color32 {
    egui::Color32::from_rgb(153, 171, 180)
}
pub fn faint() -> egui::Color32 {
    egui::Color32::from_rgb(113, 135, 147)
}
pub fn tagline() -> egui::Color32 {
    dim_text()
}
pub fn glyph() -> egui::Color32 {
    egui::Color32::from_rgb(166, 186, 194)
}
pub fn badge_fill() -> egui::Color32 {
    glyph()
}
pub fn tab_active() -> egui::Color32 {
    egui::Color32::from_rgb(39, 57, 68)
}
pub fn hairline() -> egui::Color32 {
    egui::Color32::from_rgb(43, 59, 71)
}
pub fn pane_edge() -> egui::Color32 {
    egui::Color32::from_rgb(61, 80, 92)
}
pub fn window_edge() -> egui::Color32 {
    egui::Color32::from_rgb(73, 94, 105)
}
pub fn surface_title() -> egui::Color32 {
    egui::Color32::from_rgb(29, 43, 54)
}
pub fn surface_body() -> egui::Color32 {
    egui::Color32::from_rgb(24, 36, 47)
}
pub fn surface_recessed() -> egui::Color32 {
    egui::Color32::from_rgb(20, 31, 41)
}
pub fn surface_popup() -> egui::Color32 {
    egui::Color32::from_rgb(31, 46, 58)
}
pub fn hover() -> egui::Color32 {
    egui::Color32::from_rgb(47, 67, 78)
}
pub fn selection() -> egui::Color32 {
    egui::Color32::from_rgb(48, 79, 86)
}
pub fn window_control() -> egui::Color32 {
    text()
}
pub fn danger() -> egui::Color32 {
    egui::Color32::from_rgb(229, 155, 154)
}
pub fn warning() -> egui::Color32 {
    egui::Color32::from_rgb(218, 190, 143)
}
pub fn lavender() -> egui::Color32 {
    egui::Color32::from_rgb(184, 174, 213)
}
pub fn blue() -> egui::Color32 {
    egui::Color32::from_rgb(148, 185, 217)
}
pub fn medium() -> egui::FontFamily {
    egui::FontFamily::Name(crate::fonts::MEDIUM.into())
}

pub fn apply_dark(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.override_text_color = None;
    v.weak_text_color = Some(dim_text());
    v.panel_fill = surface_body();
    v.window_fill = surface_popup();
    v.extreme_bg_color = surface_recessed();
    v.text_edit_bg_color = Some(surface_recessed());
    v.code_bg_color = surface_recessed();
    v.faint_bg_color = tab_active();
    v.hyperlink_color = accent();
    v.warn_fg_color = warning();
    v.error_fg_color = danger();
    v.selection.bg_fill = selection();
    v.selection.stroke = egui::Stroke::new(1.0, text_strong());
    v.text_cursor.stroke = egui::Stroke::new(1.5, accent());
    v.text_cursor.preview = false;
    v.text_cursor.on_duration = 0.65;
    v.text_cursor.off_duration = 0.45;
    v.window_stroke = egui::Stroke::new(1.0, pane_edge());
    v.window_corner_radius = egui::CornerRadius::same(16);
    v.menu_corner_radius = egui::CornerRadius::same(10);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 36,
        spread: 2,
        color: egui::Color32::from_black_alpha(85),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 1,
        color: egui::Color32::from_black_alpha(70),
    };
    v.window_highlight_topmost = false;
    v.slider_trailing_fill = true;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    v.disabled_alpha = 0.45;
    // Buttons read weak_bg_fill; sliders and checkboxes read bg_fill.
    for (w, fill, border, ink) in [
        (
            &mut v.widgets.noninteractive,
            surface_body(),
            hairline(),
            text(),
        ),
        (&mut v.widgets.inactive, tab_active(), pane_edge(), text()),
        (
            &mut v.widgets.hovered,
            hover(),
            accent().gamma_multiply(0.65),
            text_bright(),
        ),
        (&mut v.widgets.active, selection(), accent(), accent()),
        (&mut v.widgets.open, selection(), accent(), text_strong()),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = egui::Stroke::new(1.0, border);
        w.fg_stroke = egui::Stroke::new(1.2, ink);
        w.corner_radius = egui::CornerRadius::same(7);
        w.expansion = 0.0;
    }
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::new(23.0, medium()));
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::new(12.5, medium()));
        s.text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(11.5));
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.window_margin = egui::Margin::same(20);
        s.spacing.menu_margin = egui::Margin::same(8);
        s.spacing.interact_size = egui::vec2(28.0, 26.0);
        s.spacing.slider_width = 170.0;
        s.spacing.slider_rail_height = 5.0;
        s.spacing.combo_width = 190.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.icon_spacing = 8.0;
        s.spacing.tooltip_width = 340.0;
        s.spacing.menu_width = 180.0;
        s.spacing.scroll.bar_width = 7.0;
        s.spacing.scroll.floating_width = 3.0;
        s.spacing.scroll.handle_min_length = 28.0;
        s.spacing.scroll.bar_inner_margin = 4.0;
        s.interaction.resize_grab_radius_side = 6.0;
        s.interaction.tooltip_delay = 0.45;
        s.animation_time = 0.14;
    });
}

pub fn dialog_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(surface_popup())
        .stroke(egui::Stroke::new(1.0, pane_edge()))
        .corner_radius(16)
        .inner_margin(24)
        .shadow(egui::epaint::Shadow {
            offset: [0, 12],
            blur: 36,
            spread: 2,
            color: egui::Color32::from_black_alpha(85),
        })
}
pub fn section(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.label(
        egui::RichText::new(title)
            .family(medium())
            .size(14.0)
            .color(text_strong()),
    );
    if !description.is_empty() {
        ui.label(
            egui::RichText::new(description)
                .size(11.5)
                .color(dim_text()),
        );
    }
    ui.add_space(6.0);
}
pub fn settings_card(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    add: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::NONE
        .fill(surface_body())
        .corner_radius(11)
        .stroke(egui::Stroke::new(1.0, hairline()))
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(200.0));
            section(ui, title, description);
            add(ui);
        });
    ui.add_space(6.0);
}
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(on_accent()))
            .fill(accent())
            .stroke(egui::Stroke::NONE)
            .corner_radius(7),
    )
}
pub fn danger_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(danger()))
            .fill(danger().gamma_multiply(0.15))
            .stroke(egui::Stroke::new(1.0, danger().gamma_multiply(0.45)))
            .corner_radius(7),
    )
}
pub fn file_letter(filename: &str) -> Option<&'static str> {
    match filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "rs" => Some("R"),
        "js" | "mjs" | "cjs" => Some("J"),
        "ts" | "mts" | "tsx" => Some("T"),
        "py" | "ps1" => Some("P"),
        "go" => Some("G"),
        "c" | "h" | "cpp" | "hpp" => Some("C"),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lum(c: egui::Color32) -> f32 {
        0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
    }
    #[test]
    fn only_source_files_get_letter_badges() {
        assert_eq!(file_letter("main.rs"), Some("R"));
        assert_eq!(file_letter("app.py"), Some("P"));
        for file in ["Cargo.toml", "README.md", "Cargo.lock", ".gitignore"] {
            assert_eq!(file_letter(file), None);
        }
    }
    #[test]
    fn accent_is_readable_on_panel() {
        assert!(lum(accent()) > lum(on_accent()) + 80.0);
    }
    #[test]
    fn pane_edge_separates_panes_without_outshouting_the_window_frame() {
        assert!(lum(pane_edge()) > lum(hairline()) + 12.0);
        assert!(lum(pane_edge()) < lum(window_edge()));
        assert!(lum(pane_edge()) > lum(surface_recessed()) + 25.0);
        assert!(lum(pane_edge()) > lum(surface_body()) + 25.0);
    }
}
