use std::time::Duration;

use strum::IntoDiscriminant;

use crate::game::Model;
use crate::item::{item::Item, item_type::ItemType};
use crate::tutorials::tutorial::{TutorialEnum, TutorialEnumDiscriminants, TutorialPlayer};
use crate::{dungeon::{dungeon_data::DungeonData, reward::RewardChest}, prelude::*, stash::stash::Stash, timekeeper::Timekeeper};

#[apply(Default)]
pub struct CheatsWindow {
    pub open: bool,
    item_adder: ItemAdder,
    chest_adder: ChestAdder,
    time_skipper: TimeSkipper,
    tutorial_changer: TutorialChanger,
}
impl CheatsWindow {
    pub fn show(&mut self, ctx: &Context, model: &mut Model) {     
        Window::new("Cheats")
            .open(&mut self.open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                self.item_adder.show(&mut model.stash, ui);
                ui.separator();
                self.chest_adder.show(&mut model.dungeon, ui);
                ui.separator();
                self.time_skipper.show(&mut model.timekeeper, ui);
                ui.separator();
                self.tutorial_changer.show(&mut model.tutorial, ui);
        });
    }
}

#[apply(Default)]
struct ItemAdder {
    #[default(ItemType::Axe)]
    item_type: ItemType,
    #[default(1)]
    rank: u8,
}
impl ItemAdder {
    fn show(&mut self, stash: &mut Stash, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ComboBox::from_id_salt("Item Type Selector")
                .selected_text(format!("{:?}", self.item_type))
                .show_ui(ui, |ui| {
                    for i in ItemType::iter() {
                        ui.selectable_value(&mut self.item_type, i, format!("{:?}", i));
                    }
                });

            ui.add(DragValue::new(&mut self.rank).range(1..=10));

            if ui.button("Add Item").clicked() {
                stash.add(Item::random(&mut rand::rng(), self.item_type, self.rank));
            }
        });
    }
}

#[apply(Default)]
struct ChestAdder {
    depth: u16,
}
impl ChestAdder {
    fn show(&mut self, dungeon: &mut DungeonData, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.add(DragValue::new(&mut self.depth).range(1..=100));
            if ui.button("Add Chest").clicked() {
                dungeon.rewards.entry(self.depth).or_default().push(RewardChest::from(&mut rand::rng(), self.depth));
            }
        });
    }
}

#[apply(Default)]
struct TimeSkipper {}
impl TimeSkipper {
    fn show(&mut self, timekeeper: &mut Timekeeper,  ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Skip 10m").clicked() {
                timekeeper.last_save_sim -= Duration::from_secs(10*60);
            }
            if ui.button("Skip 1h").clicked() {
                timekeeper.last_save_sim -= Duration::from_secs(60*60);
            }
            if ui.button("Skip 24h").clicked() {
                timekeeper.last_save_sim -= Duration::from_secs(24*60*60);
            }
        });
    }
}

#[apply(Default)]
struct TutorialChanger {
    tutorial: Option<TutorialEnumDiscriminants>,
}
impl TutorialChanger {
    fn show(&mut self, tutorial: &mut TutorialPlayer,  ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.label(format!("Active tutorial: {}", tutorial.active.as_ref().map(|t| t.discriminant().to_string()).unwrap_or("None".to_string())));        
            
            ui.horizontal_wrapped(|ui| {
                ComboBox::from_id_salt("Tutorial Changer Selector")
                    .selected_text(self.tutorial.as_ref().map(|t| t.to_string()).unwrap_or("None".to_string()))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.tutorial, None, "None");
                        for t in TutorialEnumDiscriminants::iter() {
                            ui.selectable_value(&mut self.tutorial, Some(t), t.to_string());
                        }
                    });

                    if ui.button("Set Tutorial").clicked() {
                        tutorial.active = match self.tutorial {
                            Some(TutorialEnumDiscriminants::Intro) => Some(TutorialEnum::Intro(Default::default())),
                            Some(TutorialEnumDiscriminants::ForgeIntro) => Some(TutorialEnum::ForgeIntro(Default::default())),
                            Some(TutorialEnumDiscriminants::RerollRandomTutorial) => Some(TutorialEnum::RerollRandomTutorial(Default::default())),
                            Some(TutorialEnumDiscriminants::AttunementTutorial) => Some(TutorialEnum::AttunementTutorial(Default::default())),
                            Some(TutorialEnumDiscriminants::RerollTargetTutorial) => Some(TutorialEnum::RerollTargetTutorial(Default::default())),
                            None => None,
                        }
                    }
            });

            ui.label("Finished Tutorials");
            ui.horizontal_wrapped(|ui| {
                for t in TutorialEnumDiscriminants::iter() {
                    let mut b = tutorial.watched.contains(t);
                    if ui.checkbox(&mut b, t.to_string()).clicked() {
                        tutorial.watched ^= t;
                    }
                }
            });
        });
    }
}