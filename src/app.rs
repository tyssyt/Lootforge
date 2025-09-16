use crate::prelude::*;
use crate::game::Game;
use crate::storage::storage_manager::{LoadingState, StorageManager};

#[derive(Debug, SmartDefault)]
pub struct LootforgeApp {
    storage_manager: StorageManager,
    game: Game,
}

impl LootforgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        use FontFamily::Proportional;
        use TextStyle::*;

        egui_extras::install_image_loaders(&cc.egui_ctx);
        cc.egui_ctx.set_theme(ThemePreference::Dark);
        cc.egui_ctx.options_mut(|options| {
            options.reduce_texture_memory = true;
        });
        cc.egui_ctx.style_mut(|style| {
            style.visuals = Visuals::dark();
            style.spacing.scroll.floating = false;
            style.text_styles = [
                (Heading, FontId::new(30.0, Proportional)),
                //(heading2(), FontId::new(25.0, Proportional)),
                //(heading3(), FontId::new(23.0, Proportional)),
                (Body, FontId::new(14.0, Proportional)),
                (Monospace, FontId::new(14.0, Proportional)),
                (Button, FontId::new(16.0, Proportional)),
                (Small, FontId::new(10.0, Proportional)),
            ]
            .into()
        });

        let mut app = LootforgeApp::default();
        app.storage_manager.load_quicksaves_after_init = true;
        app
    }
}

impl eframe::App for LootforgeApp {
    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let just_finished_loading = match self.storage_manager.loading(&mut self.game) {
            LoadingState::None => false,
            LoadingState::Done(_) => true,
            LoadingState::Loading(_) => {
                ctx.request_repaint();
                // TODO drawn loading symbol
                return;
            },
        };

        let (save, delete_save) = self.game.update(ctx, just_finished_loading);

        if delete_save {
            self.game = Default::default();
            self.game.start_fresh();
        } else if save {
            self.storage_manager.def_save(&mut self.game.model);
        } else {
            self.storage_manager.maybe_save(&mut self.game.model);
        }
    }
    
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        info!("exiting - saving now");
        self.storage_manager.def_save(&mut self.game.model);
    }
}