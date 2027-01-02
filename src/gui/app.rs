use eframe::egui;

use super::config_page::ConfigPage;
use super::main_page::{MainPage, MainPageAction};
use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Config,
}

pub struct CheckdiskApp {
    page: Page,
    main_page: MainPage,
    config_page: ConfigPage,
    config: Config,
    config_dirty: bool,
    config_error: Option<String>,
}

impl CheckdiskApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        config_error: Option<String>,
    ) -> Self {
        cc.egui_ctx
            .set_theme(config.color_mode.to_theme_preference());

        Self {
            page: Page::Main,
            main_page: MainPage::new(),
            config_page: ConfigPage::new(),
            config,
            config_dirty: false,
            config_error,
        }
    }

    fn save_config(&mut self) {
        match self.config.save() {
            Ok(()) => {
                self.config_dirty = false;
                self.config_error = None;
            }
            Err(error) => {
                self.config_error = Some(error);
            }
        }
    }
}

impl eframe::App for CheckdiskApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        match self.page {
            Page::Main => {
                if self.main_page.show(ui) == Some(MainPageAction::OpenConfig) {
                    self.page = Page::Config;
                }
            }
            Page::Config => {
                let output =
                    self.config_page
                        .show(ui, &mut self.config, self.config_error.as_deref());
                if output.dirty {
                    self.config_dirty = true;
                }
                if (output.save || output.go_back) && self.config_dirty {
                    self.save_config();
                }
                if output.go_back {
                    self.page = Page::Main;
                }
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.config_dirty {
            self.save_config();
        }
    }
}
