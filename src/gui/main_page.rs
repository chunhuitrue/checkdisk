use eframe::egui;

use super::mock_data::{DEMO_PATH, DemoEntry, format_size, sorted_demo_entries};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainPageAction {
    OpenConfig,
}

pub struct MainPage {
    entries: Vec<DemoEntry>,
    current_path: String,
}

impl MainPage {
    pub fn new() -> Self {
        Self {
            entries: sorted_demo_entries(),
            current_path: DEMO_PATH.to_owned(),
        }
    }

    pub fn show(&mut self, parent_ui: &mut egui::Ui) -> Option<MainPageAction> {
        let mut action = None;

        egui::Panel::left("main_left_panel")
            .resizable(false)
            .default_size(720.0)
            .show(parent_ui, |ui| {
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button("Config").clicked() {
                        action = Some(MainPageAction::OpenConfig);
                    }
                    if ui.button("Ask").clicked() {
                        self.handle_ask_placeholder();
                    }
                    if ui.button("Auto").clicked() {
                        self.handle_auto_placeholder();
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.current_path)
                        .desired_width(ui.available_width()),
                );
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                let max_size = self
                    .entries
                    .iter()
                    .map(|entry| entry.size_bytes)
                    .max()
                    .unwrap_or(1)
                    .max(1);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for entry in &self.entries {
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [190.0, 20.0],
                                    egui::Label::new(entry.name).truncate(),
                                );

                                let ratio = entry.size_bytes as f32 / max_size as f32;
                                ui.add(egui::ProgressBar::new(ratio).desired_width(220.0));

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(format_size(entry.size_bytes));
                                    },
                                );
                            });
                            ui.add_space(2.0);
                        }
                    });
            });

        egui::CentralPanel::default().show(parent_ui, |_ui| {});

        action
    }

    fn handle_ask_placeholder(&self) {
        // TODO: Send the selected path to the AI agent and display its explanation.
    }

    fn handle_auto_placeholder(&self) {
        // TODO: Trigger the automatic AI analysis and display the returned entries.
    }
}
