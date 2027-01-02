use eframe::egui;

use crate::config::Config;

pub struct ConfigPage {
    path_input: String,
    path_error: Option<String>,
}

pub struct ConfigPageOutput {
    pub go_back: bool,
    pub dirty: bool,
    pub save: bool,
}

impl ConfigPage {
    pub fn new() -> Self {
        Self {
            path_input: String::new(),
            path_error: None,
        }
    }

    /// Shows the configuration page.
    pub fn show(
        &mut self,
        parent_ui: &mut egui::Ui,
        config: &mut Config,
        error: Option<&str>,
    ) -> ConfigPageOutput {
        let mut output = ConfigPageOutput {
            go_back: false,
            dirty: false,
            save: false,
        };

        egui::CentralPanel::default().show(parent_ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Back").clicked() {
                    output.go_back = true;
                }
            });
            if let Some(error) = error {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, error);
            }

            ui.add_space(12.0);
            ui.heading("Paths to Check");
            ui.horizontal(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.path_input)
                        .hint_text("Enter a path")
                        .desired_width(360.0),
                );
                let enter_pressed =
                    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                let add_clicked = ui.button("Add").clicked();
                if add_clicked || enter_pressed {
                    if self.try_add_path(config) {
                        output.dirty = true;
                        output.save = true;
                    }
                }
            });
            if let Some(error) = &self.path_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(6.0);
            ui.group(|ui| {
                ui.set_min_width(420.0);
                ui.set_min_height(100.0);
                egui::ScrollArea::vertical()
                    .max_height(120.0)
                    .show(ui, |ui| {
                        for path in &config.paths {
                            ui.label(path);
                        }
                    });
            });

            ui.add_space(12.0);
            ui.heading("API Endpoint");
            let endpoint_response =
                ui.add(egui::TextEdit::singleline(&mut config.api_endpoint).desired_width(420.0));
            if endpoint_response.changed() {
                output.dirty = true;
            }
            if endpoint_response.lost_focus() {
                output.save = true;
            }

            ui.add_space(12.0);
            ui.heading("API Key");
            let key_response = ui.add(
                egui::TextEdit::singleline(&mut config.api_key)
                    .password(true)
                    .hint_text("Enter API key")
                    .desired_width(420.0),
            );
            if key_response.changed() {
                output.dirty = true;
            }
            if key_response.lost_focus() {
                output.save = true;
            }

            ui.add_space(12.0);
            ui.heading("Color Mode");
            let previous_color_mode = config.color_mode;
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut config.color_mode,
                    crate::config::ColorMode::Dark,
                    "Dark",
                );
                ui.radio_value(
                    &mut config.color_mode,
                    crate::config::ColorMode::Light,
                    "Light",
                );
                ui.radio_value(
                    &mut config.color_mode,
                    crate::config::ColorMode::System,
                    "Follow System",
                );
            });
            if config.color_mode != previous_color_mode {
                ui.ctx().set_theme(config.color_mode.to_theme_preference());
                output.dirty = true;
                output.save = true;
            }
        });

        output
    }

    /// Returns `true` when the paths list changed.
    fn try_add_path(&mut self, config: &mut Config) -> bool {
        let candidate = match parse_path_input(&self.path_input) {
            Ok(Some(path)) => path,
            Ok(None) => {
                self.path_error = None;
                return false;
            }
            Err(message) => {
                self.path_error = Some(message.to_owned());
                return false;
            }
        };

        if config.paths.iter().any(|path| path == &candidate) {
            self.path_error = Some("Path has already been added".to_owned());
            return false;
        }

        config.paths.push(candidate);
        self.path_input.clear();
        self.path_error = None;
        true
    }
}

fn parse_path_input(input: &str) -> Result<Option<String>, &'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.starts_with('/') {
        return Err("Path must be an absolute path starting with /");
    }

    let normalized = if trimmed == "/" {
        "/".to_owned()
    } else {
        trimmed.trim_end_matches('/').to_owned()
    };

    Ok(Some(normalized))
}

#[cfg(test)]
mod tests {
    use super::parse_path_input;

    #[test]
    fn parse_path_input_validates_and_normalizes() {
        assert_eq!(parse_path_input(""), Ok(None));
        assert_eq!(parse_path_input("   "), Ok(None));
        assert!(parse_path_input("relative/path").is_err());
        assert_eq!(
            parse_path_input("  /Users/ "),
            Ok(Some("/Users".to_owned()))
        );
        assert_eq!(parse_path_input("/"), Ok(Some("/".to_owned())));
    }
}
