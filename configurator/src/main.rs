//! Standalone, local OILE configuration window.
#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod storage;

use eframe::egui;
use open_in_local_editor_host::{config, paths, platform};
use std::path::{Path, PathBuf};

struct Configurator {
    path: Option<PathBuf>,
    snapshot: Option<storage::Snapshot>,
    editor: String,
    extensions: Vec<String>,
    selected: Option<usize>,
    new_extension: String,
    error: Option<String>,
}

impl Configurator {
    fn new() -> Self {
        // Opening the window is read-only, even for a first-time installation.
        let mut app = Self {
            path: None,
            snapshot: None,
            editor: String::new(),
            extensions: config::default_extensions(),
            selected: None,
            new_extension: String::new(),
            error: None,
        };
        match platform::config_path() {
            Ok(path) => {
                app.path = Some(path);
                app.reload();
            }
            Err(_) => {
                app.error = Some("Configuration is not available on this platform or the local configuration directory is missing.".into());
            }
        }
        app
    }

    fn reload(&mut self) {
        // An unreadable or malformed existing file is never treated as a fresh configuration.
        self.snapshot = None;
        self.error = None;
        let Some(path) = self.path.as_deref() else { return; };
        match storage::load(path) {
            Ok(snapshot) => {
                self.editor.clear();
                self.extensions = config::default_extensions();
                if let Some(saved) = &snapshot.config {
                    let Some(editor) = saved.editor.to_str() else {
                        self.error = Some("The existing editor path is not representable as Unicode.".into());
                        return;
                    };
                    self.editor = editor.to_owned();
                    self.extensions = saved.extensions().to_vec();
                }
                self.selected = None;
                self.new_extension.clear();
                self.snapshot = Some(snapshot);
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn browse(&mut self) {
        // Native file selection only; choosing an editor does not launch it.
        let dialog = rfd::FileDialog::new().set_title("Select your editor");
        #[cfg(windows)]
        let dialog = dialog.add_filter("Editor executables", &["exe"]);
        let dialog = if let Some(parent) = Path::new(&self.editor).parent().filter(|p| p.is_dir()) {
            dialog.set_directory(parent)
        } else {
            dialog
        };
        if let Some(path) = dialog.pick_file() {
            match path.to_str() {
                Some(path) => {
                    self.editor = path.to_owned();
                    self.error = None;
                }
                None => self.error = Some("The selected path is not representable as Unicode.".into()),
            }
        }
    }

    fn add_extension(&mut self) {
        // Accept a single suffix, optionally prefixed by a dot; reject wildcards and duplicates.
        let result = normalise_extension(&self.new_extension, &self.extensions);
        match result {
            Ok(extension) => {
                self.extensions.push(extension);
                self.selected = Some(self.extensions.len() - 1);
                self.new_extension.clear();
                self.error = None;
            }
            Err(error) => self.error = Some(error.into()),
        }
    }

    fn remove_extension(&mut self) {
        // Keep at least one permitted suffix and only remove the selected row.
        if self.extensions.len() > 1 {
            if let Some(index) = self.selected.filter(|i| *i < self.extensions.len()) {
                self.extensions.remove(index);
                self.selected = None;
                self.error = None;
            }
        }
    }

    fn save_settings(&self) -> Result<(), String> {
        // Reuse the native host's validation, including checks of the resolved editor target.
        let path = self.path.as_deref().ok_or("Configuration location is unavailable.")?;
        let snapshot = self.snapshot.as_ref().ok_or("The configuration has not been loaded.")?;
        let editor = PathBuf::from(&self.editor);
        config::validate_editor(&editor).map_err(|code| match code {
            "editor_unavailable" => "Select an existing editor executable using an absolute local path.",
            "editor_invalid" => "Select a trusted editor executable, not a command interpreter or launcher.",
            _ => "Editor selection is not supported on this platform.",
        })?;
        let draft = config::Config::new(editor, self.extensions.clone())
            .map_err(|_| "The extension list is invalid.")?;
        // No changes are written until the explicit Save action reaches this point.
        storage::save(path, snapshot, &draft)
    }
}

fn normalise_extension(input: &str, existing: &[String]) -> Result<String, &'static str> {
    // The host remains authoritative for permissible suffixes; do not broaden its policy.
    let input = input.trim();
    let extension = input.strip_prefix('.').unwrap_or(input).to_ascii_lowercase();
    if !paths::valid_extension(&extension) {
        return Err("Enter a permitted file extension, such as html or xml, without a wildcard.");
    }
    if existing.iter().any(|e| e.eq_ignore_ascii_case(&extension)) {
        return Err("That extension is already in the list.");
    }
    if existing.len() >= 128 {
        return Err("A maximum of 128 extensions is allowed.");
    }
    Ok(extension)
}

impl eframe::App for Configurator {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep actions visible independently of the scrollable extension list.
        egui::TopBottomPanel::bottom("actions").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.add_enabled(self.snapshot.is_some(), egui::Button::new("Save")).clicked() {
                    match self.save_settings() {
                        Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(error) => self.error = Some(error),
                    }
                }
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(6.0);
        });

        // All editable settings remain in memory until Save succeeds.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("OILE Configurator");
            ui.add_space(10.0);
            if let Some(path) = &self.path {
                ui.label(egui::RichText::new(path.display().to_string()).small());
            }
            if self.snapshot.is_none() && self.path.is_some() && ui.button("Reload").clicked() {
                self.reload();
            }
            ui.add_enabled_ui(self.snapshot.is_some(), |ui| {
                ui.label("Editor executable");
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 90.0).max(100.0);
                    ui.add(egui::TextEdit::singleline(&mut self.editor).desired_width(width));
                    if ui.button("Browse…").clicked() {
                        self.browse();
                    }
                });
                ui.small("Choose a trusted installed editor.");
                ui.add_space(16.0);
                ui.label("Allowed file extensions");
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for (index, extension) in self.extensions.iter().enumerate() {
                        if ui.selectable_label(self.selected == Some(index), format!(".{extension}")).clicked() {
                            self.selected = Some(index);
                        }
                    }
                });
                ui.horizontal(|ui| {
                    let input = ui.add(egui::TextEdit::singleline(&mut self.new_extension)
                        .desired_width(140.0).hint_text("e.g. html"));
                    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Add").clicked() || enter {
                        self.add_extension();
                    }
                    if ui.add_enabled(self.selected.is_some() && self.extensions.len() > 1,
                        egui::Button::new("Remove")).clicked() {
                        self.remove_extension();
                    }
                    if ui.button("Restore defaults").clicked() {
                        self.extensions = config::default_extensions();
                        self.selected = None;
                        self.error = None;
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result {
    // Start only this local window; no browser message handler or administrative action is exposed.
    // Embed the shared OILE artwork for the native window and taskbar.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!(
        "../../extensions/shared/icons/icon-128.png"
    )).expect("Invalid embedded OILE window icon");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([570.0, 490.0])
            .with_min_inner_size([520.0, 450.0]),
        ..Default::default()
    };
    eframe::run_native("OILE Configurator", options, Box::new(|_| Ok(Box::new(Configurator::new()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_and_validates_suffixes() {
        // User-friendly input must converge on the host's strict suffix policy.
        assert_eq!(normalise_extension(" .XML ", &[]).unwrap(), "xml");
        for invalid in ["*", "*.html", "", "a.b", "exe", ".CMD", "ps1", "../xml"] {
            assert!(normalise_extension(invalid, &[]).is_err(), "{invalid}");
        }
        assert!(normalise_extension("html", &["HTML".into()]).is_err());
        assert!(normalise_extension("xml", &vec!["html".into(); 128]).is_err());
    }
}
