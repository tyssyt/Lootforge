use crate::game::View;
use crate::{game::Model, prelude::*};

use super::{visibility::Visibility, tutorial::Tutorial};
use super::common::*;

#[derive(Debug, Default)]
pub struct RerollTargetTutorial {
    pub step: Step,
}

impl Tutorial for RerollTargetTutorial {
    fn show(&mut self, ctx: &Context, _model: &Model, view: &View) -> bool {
        match self.step {
            Step::OpenForge => {
                show_dialog(ctx, "Forging unlocked - Targeted Reroll", |ui|{
                    dialog_text(ui, "You unlocked a new forging.");
                    dialog_action(ui, "Open the forge panel and select the new icon to view it");
                });
                if view.left_panel.is_forge() && view.forge.tabs.active.is_reroll_target() {
                    self.step = Step::InsertItem;
                }
            },
            Step::InsertItem => {
                show_dialog(ctx, "Forging unlocked - Targeted Reroll", |ui|{       
                    dialog_text(ui, "You unlocked a new way to reroll a modifier on an item.");
                    dialog_action(ui, "Drag an item into the forge to see more");
                });
                if view.forge.base.upgrade().is_some() {
                    self.step = Step::ReadUpgrade;
                }
            },
            Step::ReadUpgrade => {
                let inner_response = show_dialog(ctx, "Forging unlocked - Targeted Reroll", |ui|{
                    dialog_text(ui, "Targeted reroll allows you to pick a modifier that should be rerolled. The new modifier is still chosen at random. The item used as material must have that modifier.");
                    ui.add_space(10.);
                    dialog_text(ui, "Once a target reroll was made, the new modifier gets marked as rerolled. Afterwards, only this modifier can be selected for target reroll. Effectively that means you can only target reroll one modifier of an item, but that modifier can be rerolled as often as you want.");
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
        Visibility { forge: true, forge_reroll_target: true, ..base }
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