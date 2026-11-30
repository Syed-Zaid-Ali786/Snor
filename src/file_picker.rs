//! A small, cached file browser that stays inside Snor's visual language.
//! Directory reads happen only on navigation/refresh, never every frame.
use crate::{icons, theme};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickerKind {
    File,
    Folder,
}

pub enum PickerResult {
    Pending,
    Cancelled,
    Picked(PathBuf),
}

struct Entry {
    path: PathBuf,
    name: String,
    dir: bool,
}

pub struct FilePicker {
    pub kind: PickerKind,
    dir: PathBuf,
    location: String,
    filter: String,
    entries: Vec<Entry>,
    selected: Option<PathBuf>,
    error: Option<String>,
    limited: bool,
}

impl FilePicker {
    pub fn new(start: PathBuf, kind: PickerKind) -> Self {
        let mut this = Self {
            kind,
            dir: start,
            location: String::new(),
            filter: String::new(),
            entries: Vec::new(),
            selected: None,
            error: None,
            limited: false,
        };
        if !this.dir.is_dir() {
            this.dir = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("C:\\"));
        }
        this.refresh();
        this
    }

    fn refresh(&mut self) {
        self.entries.clear();
        self.selected = None;
        self.error = None;
        self.limited = false;
        self.location = self.dir.display().to_string();
        match std::fs::read_dir(&self.dir) {
            Ok(items) => {
                for item in items.take(2001) {
                    if self.entries.len() == 2000 {
                        self.limited = true;
                        break;
                    }
                    match item {
                        Ok(item) => {
                            let path = item.path();
                            let dir = path.is_dir();
                            self.entries.push(Entry {
                                path,
                                dir,
                                name: item.file_name().to_string_lossy().into_owned(),
                            });
                        }
                        Err(err) => {
                            self.error = Some(format!("Some items could not be read: {err}"))
                        }
                    }
                }
                self.entries.sort_by(|a, b| {
                    b.dir
                        .cmp(&a.dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
            }
            Err(err) => self.error = Some(format!("Could not open this folder: {err}")),
        }
    }

    fn navigate(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.dir = path;
            self.filter.clear();
            self.refresh();
        } else {
            self.error = Some("That folder is unavailable. Check the path and try again.".into());
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> PickerResult {
        let mut result = PickerResult::Pending;
        let mut navigate = None;
        let folder = self.kind == PickerKind::Folder;
        let modal = egui::Modal::new(egui::Id::new("snor_file_browser"))
            .frame(theme::dialog_frame())
            .backdrop_color(egui::Color32::from_black_alpha(155))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 96.0).clamp(280.0, 640.0));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section(
                            ui,
                            if folder {
                                "Open a folder"
                            } else {
                                "Open a file"
                            },
                            if folder {
                                "Choose a home for your next session."
                            } else {
                                "Find the file you want to work on."
                            },
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::icon_button(ui, 26.0, "Close browser", icons::close_x).clicked() {
                            result = PickerResult::Cancelled;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(self.dir.parent().is_some(), egui::Button::new("Up"))
                        .on_hover_text("Go to the parent folder")
                        .clicked()
                    {
                        navigate = self.dir.parent().map(PathBuf::from);
                    }
                    let path = ui.add(
                        egui::TextEdit::singleline(&mut self.location)
                            .desired_width((ui.available_width() - 48.0).max(100.0))
                            .hint_text("Folder path")
                            .margin(egui::vec2(10.0, 7.0)),
                    );
                    if (path.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        || ui.button("Go").clicked()
                    {
                        let typed = PathBuf::from(self.location.trim().trim_matches('"'));
                        if typed.is_file() && !folder {
                            result = PickerResult::Picked(typed);
                        } else {
                            navigate = Some(typed);
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if let Some(home) = std::env::var_os("USERPROFILE") {
                        let home = PathBuf::from(home);
                        if ui.small_button("Home").clicked() {
                            navigate = Some(home.clone());
                        }
                        if home.join("Desktop").is_dir() && ui.small_button("Desktop").clicked() {
                            navigate = Some(home.join("Desktop"));
                        }
                    }
                    for drive in b'A'..=b'Z' {
                        let path = PathBuf::from(format!("{}:\\", drive as char));
                        if path.is_dir() && ui.small_button(format!("{}:", drive as char)).clicked()
                        {
                            navigate = Some(path);
                        }
                    }
                    if ui.small_button("Refresh").clicked() {
                        navigate = Some(self.dir.clone());
                    }
                });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Filter this folder…")
                        .desired_width(f32::INFINITY)
                        .margin(egui::vec2(10.0, 7.0)),
                );
                ui.add_space(4.0);
                egui::Frame::NONE
                    .fill(theme::surface_recessed())
                    .corner_radius(10)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("snor_picker_entries")
                            .max_height((ctx.content_rect().height() * 0.36).clamp(100.0, 320.0))
                            .min_scrolled_height(100.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let query = self.filter.to_lowercase();
                                let mut count = 0;
                                for entry in &self.entries {
                                    if (folder && !entry.dir)
                                        || !entry.name.to_lowercase().contains(&query)
                                    {
                                        continue;
                                    }
                                    count += 1;
                                    let selected = self.selected.as_ref() == Some(&entry.path);
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 30.0),
                                        egui::Sense::click(),
                                    );
                                    if ui.is_rect_visible(rect) {
                                        if selected || resp.contains_pointer() || resp.has_focus() {
                                            ui.painter().rect_filled(
                                                rect,
                                                6.0,
                                                if selected {
                                                    theme::selection()
                                                } else {
                                                    theme::tab_active()
                                                },
                                            );
                                        }
                                        let icon = egui::Rect::from_center_size(
                                            egui::pos2(rect.left() + 15.0, rect.center().y),
                                            egui::vec2(14.0, 15.0),
                                        );
                                        if entry.dir {
                                            icons::folder(ui.painter(), icon, theme::accent());
                                        } else {
                                            icons::doc(ui.painter(), icon, theme::glyph());
                                        }
                                        let name = icons::truncate(
                                            ui.painter(),
                                            &entry.name,
                                            egui::FontId::proportional(13.0),
                                            rect.width() - 48.0,
                                        );
                                        ui.painter().text(
                                            egui::pos2(rect.left() + 33.0, rect.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            name,
                                            egui::FontId::proportional(13.0),
                                            theme::text(),
                                        );
                                    }
                                    if resp.contains_pointer() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if resp.clicked() {
                                        self.selected = Some(entry.path.clone());
                                    }
                                    if resp.double_clicked()
                                        || (resp.has_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                    {
                                        if entry.dir {
                                            navigate = Some(entry.path.clone());
                                        } else {
                                            result = PickerResult::Picked(entry.path.clone());
                                        }
                                    }
                                }
                                if count == 0 {
                                    ui.add_space(24.0);
                                    ui.label(
                                        egui::RichText::new(if query.is_empty() {
                                            "No items here. Try another folder."
                                        } else {
                                            "No matches. Try a different filter."
                                        })
                                        .color(theme::dim_text()),
                                    );
                                }
                            });
                    });
                if let Some(error) = &self.error {
                    ui.colored_label(theme::danger(), error);
                }
                if self.limited {
                    ui.colored_label(
                        theme::warning(),
                        "Showing the first 2,000 items. Enter a path to open another item.",
                    );
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if folder {
                            "Select a folder, or open the current one."
                        } else {
                            "Double-click a folder to look inside."
                        })
                        .small()
                        .color(theme::dim_text()),
                    );
                });
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        result = PickerResult::Cancelled;
                    }
                    let candidate = self
                        .selected
                        .clone()
                        .or_else(|| folder.then(|| self.dir.clone()));
                    let valid = candidate
                        .as_ref()
                        .is_some_and(|p| if folder { p.is_dir() } else { p.is_file() });
                    ui.add_enabled_ui(valid, |ui| {
                        if theme::primary_button(
                            ui,
                            if folder { "Open folder" } else { "Open file" },
                        )
                        .clicked()
                            && let Some(path) = candidate
                        {
                            result = PickerResult::Picked(path);
                        }
                    });
                });
            });
        if matches!(result, PickerResult::Pending) && modal.should_close() {
            return PickerResult::Cancelled;
        }
        if let Some(path) = navigate {
            self.navigate(path);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_clears_selection_and_preserves_unreadable_path_error() {
        let root = std::env::temp_dir().join(format!("snor-picker-{}", std::process::id()));
        std::fs::create_dir_all(root.join("child")).unwrap();
        std::fs::write(root.join("a.rs"), "fn main() {}").unwrap();
        let mut picker = FilePicker::new(root.clone(), PickerKind::File);
        assert!(picker.entries[0].dir);
        assert!(picker.entries.iter().any(|e| e.name == "a.rs"));
        picker.selected = Some(root.join("a.rs"));
        picker.navigate(root.join("child"));
        assert!(picker.selected.is_none());
        picker.navigate(root.join("missing"));
        assert!(picker.error.is_some());
        assert_eq!(picker.dir, root.join("child"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
