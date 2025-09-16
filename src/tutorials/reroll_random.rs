use crate::game::View;
use crate::{game::Model, prelude::*};

use super::{visibility::Visibility, tutorial::Tutorial};
use super::common::*;

#[derive(Debug, Default)]
pub struct RerollRandomTutorial {
    pub step: Step,
}

impl Tutorial for RerollRandomTutorial {
    fn show(&mut self, ctx: &Context, _model: &Model, view: &View) -> bool {
        match self.step {
            Step::OpenForge => {
                show_dialog(ctx, "Forging unlocked - Reroll", |ui|{
                    dialog_text(ui, "You unlocked a new forging.");
                    dialog_action(ui, "Open the forge panel and select the new icon to view it");
                });
                if view.left_panel.is_forge() && view.forge.tabs.active.is_reroll_random() {
                    self.step = Step::InsertItem;
                }
            },
            Step::InsertItem => {
                show_dialog(ctx, "Forging unlocked - Reroll", |ui|{       
                    dialog_text(ui, "You can now reforge the modifier of an item.");
                    dialog_action(ui, "Drag an item into the forge to see more");
                });
                if view.forge.base.upgrade().is_some() {
                    self.step = Step::ReadUpgrade;
                }
            },
            Step::ReadUpgrade => {
                let inner_response = show_dialog(ctx, "Forging unlocked - Reroll", |ui|{
                    dialog_text(ui, "Rerolling a modifier requires only 1 item of the same type and rank as material. As usual, your stash gets filtered accordingly.");
                    ui.add_space(10.);
                    dialog_text(ui, "This will pick a random modifier on the item, and replacing with a new, randomly rolled modifier.");
                    ui.add_space(10.);
                    dialog_text(ui, "If the item used as material and the base item share a common modifier, this modifier is protected and cannot be rerolled.");
                    dialog_text(ui, "You can use the checkboxes besides the modifiers to filter your stash to only show items that will protect these modifiers from being rerolled.");
                    ui.add_space(10.);
                    dialog_button(ui, "Finish Tutorial")
                });
                if inner_response.inner.is_some_and(|b| b.clicked()) {
                    return true;
                }
            },
        }
        false
    }
    fn visibility(&self, base: Visibility) -> Visibility {
        Visibility { forge: true, forge_reroll_random: true, ..base }
    }
}

#[repr(u8)]
#[apply(UnitEnum)]
#[derive(Default)]
pub enum Step {
    #[default]
    OpenForge = 1,
    InsertItem = 2,
    ReadUpgrade = 3,
}