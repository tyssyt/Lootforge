use crate::game::View;
use crate::{game::Model, prelude::*};

use super::common::*;
use super::{tutorial::Tutorial, visibility::Visibility};

#[derive(Debug, Default)]
pub struct Intro {
    pub step: Step,
}

impl Tutorial for Intro {
    fn show(&mut self, ctx: &Context, model: &Model, _view: &View) -> bool {
        match self.step {
            Step::EquipItems => {
                let skip = show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "Welcome to Lootforge.");
                    dialog_text(ui, "Let's get right into it. In the loot panel you can find all the items you have collected. To start you out, you have been giving a starter weapon and armor.");
                    dialog_action(ui, "To equip them, drag them into the respective slots in the wardrobe");
                    #[cfg(debug_assertions)]
                    if ui.button("Skip Intro").clicked() {
                        return true;
                    }
                    false
                }).inner;
                #[cfg(debug_assertions)]
                if skip.is_some_and(|s| s) {
                    return true;
                }
                let fighter_equip = &model.wardrobe.equipped().fighter_equip;
                if (fighter_equip.weapons[0].upgrade().is_some()
                    || fighter_equip.weapons[1].upgrade().is_some())
                    && fighter_equip.common.armor.upgrade().is_some()
                {
                    self.step = Step::StartFirstRun;
                }
            }
            Step::StartFirstRun => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(
                        ui,
                        "You can send your explorer into the dungeon to collect new loot for you.",
                    );
                    dialog_action(ui, "Click the start dungeon button");
                });
                if !model.dungeon.cur.finished {
                    self.step = Step::FirstRun;
                }
            }
            Step::FirstRun => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "Once they are in the dungeon, they will keep fighting until their HP runs out - the further they get into the dungeon, the better the reward.");
                    dialog_text(ui, "You can't help them once they are in the dungeon, you can only affect them by giving them stronger items.");
                    dialog_action(ui, "Wait until the run is finished");
                });
                if model.stats.runs_finished > 0 {
                    self.step = Step::OpenChest;
                }
            }
            Step::OpenChest => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(
                        ui,
                        "Your explorer returned with a loot chest. Let's find out what you got!",
                    );
                    dialog_action(ui, "Click on the chest icon in the Dungeon panel, and then on the chest to open it");
                });
                if model.stash.len() > 2 {
                    self.step = Step::StartSecondRun;
                }
            }
            Step::StartSecondRun => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "You got your first item. Take a look at it in the loot panel. You can see its stats when you hover over it.");
                    dialog_action(ui, "Equip it & start another run once you are ready");
                });
                if !model.dungeon.cur.finished {
                    self.step = Step::SecondRun;
                }
            }
            Step::SecondRun => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "While we wait for your explorer, lets explore the loot panel. You can change the sort order and filter which items you see.");
                    dialog_text(ui, "By right clicking an item, you can give it a rating, which will mark them with a symbol. Items marked as trash will be filtered out by default, but of course you can also adjust that filter in the loot panel header");
                });
                if model.stats.runs_finished > 1 {
                    self.step = Step::ReadDungeonButtons;
                }
            }
            Step::ReadDungeonButtons => {
                show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "Second run done. If you don't want to click start dungeon every time, you can also check the auto restart box in the dungeon panel.");
                    dialog_text(ui, "If that box is checked, you can close the game and come back later. The game will catch up on all the lost time (up to 7 days) once you open it back up.");
                    if dialog_button(ui, "Understood").clicked() {
                        self.step = Step::ReadHeader;
                    }
                });
            }
            Step::ReadHeader => {
                let inner_response = show_dialog(ctx, "Intro", |ui| {
                    dialog_text(ui, "The game regularly auto saves, but if you want to trigger a save manually, click the button in the top left.");
                    dialog_text(
                        ui,
                        "You can also find a settings menu, and a guide up there.",
                    );
                    dialog_text(ui, "You can replay any tutorial in this guide, and it will also contain useful information about the dungeon, combat, item modifiers and more.");
                    dialog_action(ui, "You might want to give it a read");
                    dialog_button(ui, "Finish Intro")
                });
                if inner_response.inner.is_some_and(|b| b.clicked()) {
                    return true;
                }
            }
        }
        false
    }
    fn visibility(&self, _base: Visibility) -> Visibility {
        Visibility {
            dungeon: self.step.is_after(Step::EquipItems),
            loot_filter: self.step.is_after(Step::StartSecondRun),
            dungeon_buttons: self.step.is_after(Step::SecondRun),
            header: self.step.is_after(Step::ReadDungeonButtons),
            wardrobes_selector: false,
            forge: false,
            forge_reroll_target: false,
            forge_reroll_random: false,
            attune: false,
            refine: false,
            forge_remove: false,
        }
    }
}

#[repr(u8)]
#[apply(UnitEnum)]
#[derive(Default)]
pub enum Step {
    #[default]
    EquipItems = 1,
    StartFirstRun = 2,
    FirstRun = 3,
    OpenChest = 4,
    StartSecondRun = 5,
    SecondRun = 6,
    ReadDungeonButtons = 7,
    ReadHeader = 8,
}
impl Step {
    fn is_after(self, other: Step) -> bool {
        (self as u8) > (other as u8)
    }
}
