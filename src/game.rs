use std::mem;

use crate::panels::encyclopedia::EncyclopediaWindow;
use crate::prelude::*;
use crate::equipment::wardrobe::Wardrobe;
use crate::panels::forge::forge::ForgePanel;
use crate::panels::header;
use crate::panels::settings::SettingsWindow;
use crate::stats::Stats;
use crate::timekeeper::FrameInfo;
use crate::tutorials::tutorial::TutorialPlayer;
use crate::{
    dungeon::dungeon_data::DungeonData,
    panels::{
        dungeon::dungeon::DungeonPanel, gear::GearPanel, loot::LootPanel,
        rewards::RewardsWindow,
    },
    stash::stash::Stash,
    timekeeper::Timekeeper,
};


#[cfg(debug_assertions)]
use crate::panels::cheats::CheatsWindow;

#[derive(Debug, SmartDefault)]
pub struct Game {
    pub model: Model,
    pub view: View,
}
#[derive(Debug, SmartDefault)]
pub struct Model {
    pub timekeeper: Timekeeper,
    pub stats: Stats,
    pub stash: Stash,
    pub dungeon: DungeonData,
    pub wardrobe: Wardrobe,
    pub tutorial: TutorialPlayer,
}
#[derive(Debug, SmartDefault)]
pub struct View {
    pub left_panel: LeftPanel,
    pub forge: ForgePanel,
    pub dungeon_panel: DungeonPanel,
    pub gear_panel: GearPanel,
    pub loot_panel: LootPanel,
    pub rewards: RewardsWindow,
    pub settings: SettingsWindow,
    pub encyclopedia: EncyclopediaWindow,
    #[cfg(debug_assertions)]
    pub cheats: CheatsWindow,
}

impl Game {
    pub fn start_fresh(&mut self) {
        self.model.stash.give_starting_items();
        self.model.tutorial.start_intro();
    }

    pub fn update(&mut self, ctx: &Context, just_finished_loading: bool) -> (bool, bool) {
        let frame_info = self.model.tick(ctx);
        self.view.dungeon_panel.tick(&self.model.dungeon, &frame_info, just_finished_loading);

        {
            let mut tutorial = mem::take(&mut self.model.tutorial);
            tutorial.show(ctx, &self.model, &self.view);
            self.model.tutorial = tutorial;
        }

        self.view.show(&mut self.model, ctx, frame_info)
    }
}

impl Model {
    fn tick(&mut self, ctx: &Context) -> FrameInfo {
        let mut frame_info = self.timekeeper.update(ctx);
        if let Some(target_frames) = frame_info.catch_up {
            // TODO visualize catch up
            let start = web_time::Instant::now();
            let mut frames = 0;
            let mut dungeon_tick = None;
            while start.elapsed().as_millis() < 100 && target_frames - frames > 100 {
                for _ in 0..100 {
                    dungeon_tick = self.dungeon.tick(self.wardrobe.equipped(), &mut self.stats)
                }
                frames += 100;
            }
            if target_frames - frames < 100 {
                for _ in 0..target_frames - frames {
                    dungeon_tick = self.dungeon.tick(self.wardrobe.equipped(), &mut self.stats)
                }
                frames = target_frames;
            }
            frame_info.dungeon_tick = dungeon_tick;
            self.timekeeper.report_frames(frames);
        } else if frame_info.tick {
            let dungeon_tick = self.dungeon.tick(self.wardrobe.equipped(), &mut self.stats);
            frame_info.dungeon_tick = dungeon_tick;
            self.timekeeper.report_frames(1);
        }
        self.tutorial.check(&self.stash, &self.stats);

        frame_info
    }
}

impl View {
    fn show(&mut self, model: &mut Model, ctx: &Context, frame_info: FrameInfo) -> (bool, bool) {
        let visibility = model.tutorial.visibility();

        let save = if visibility.header {
            TopBottomPanel::top("Header Bar")
                .min_height(32.)
                .resizable(false)
                .show(ctx, |ui| {
                    header::show(ui, &mut self.settings, &mut self.encyclopedia)
                }).inner
        } else {
            false
        };

        if !self.settings.compact_mode && self.left_panel == LeftPanel::Dungeon {
            self.left_panel = Default::default();
        }

        let mut left_panel = SidePanel::left("forge & gear").resizable(false);
        if self.left_panel != LeftPanel::Dungeon {
            left_panel = left_panel.exact_width(458.);
        }
        left_panel.show(ctx, |ui| {
            ui.horizontal(|ui| {
                if visibility.forge {
                    ui.selectable_value(&mut self.left_panel, LeftPanel::Forge, RichText::new("Forge").heading());
                }
                ui.selectable_value(&mut self.left_panel, LeftPanel::Wardrobe, RichText::new("Wardrobe").heading());
                if self.settings.compact_mode && visibility.dungeon {
                    ui.selectable_value(&mut self.left_panel, LeftPanel::Dungeon, RichText::new("Dungeon").heading());
                }
            });
            ui.separator();
            match self.left_panel {
                LeftPanel::Forge    => self.forge.show(ctx, ui, &mut model.stash, &visibility, &mut model.stats),
                LeftPanel::Wardrobe => self.gear_panel.show(ui, &mut model.wardrobe, &model.stash, &visibility),
                LeftPanel::Dungeon  => self.dungeon_panel.show(ui, &mut model.dungeon, &visibility, &model.wardrobe, &mut self.rewards, &frame_info),
            }
        });

        if !self.settings.compact_mode && visibility.dungeon {
            SidePanel::right("dungeon")
                .resizable(false)
                .show(ctx, |ui| {
                    self.dungeon_panel.show(ui, &mut model.dungeon, &visibility, &model.wardrobe, &mut self.rewards, &frame_info);
            });
        }

        CentralPanel::default().show(ctx, |ui| {
            let filter_override = if self.left_panel == LeftPanel::Forge { self.forge.filter() } else { None };
            self.loot_panel.show(ui, &mut model.stash, filter_override, &visibility);
        });

        self.rewards.show(ctx, &mut model.dungeon, &mut model.stash, &mut model.stats, &visibility);
        let (delete_save, cheats_opened) = self.settings.show(ctx);
        self.encyclopedia.show(ctx);

        #[cfg(debug_assertions)]
        if cheats_opened {
            self.cheats.open = true;
        }
        
        #[cfg(debug_assertions)]
        self.cheats.show(ctx, model);

        (save, delete_save)
    }
}

#[apply(UnitEnum)]
#[derive(Default)]
pub enum LeftPanel {
    Forge,
    #[default]
    Wardrobe,
    Dungeon,
}