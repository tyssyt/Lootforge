use crate::game::View;
use crate::{game::Model, prelude::*};

use super::{visibility::Visibility, tutorial::Tutorial};
use super::common::*;

#[derive(Debug, Default)]
pub struct ForgeIntro {
    pub step: Step,
}

impl Tutorial for ForgeIntro {
    fn show(&mut self, ctx: &Context, _model: &Model, view: &View) -> bool {
        match self.step {
            Step::OpenForge => {
                show_dialog(ctx, "Forge Intro", |ui|{
                    dialog_text(ui, "You unlocked the forge");
                    dialog_action(ui, "Open the forge panel with the button on the top left");
                });
                if view.left_panel.is_forge() {
                    self.step = Step::InsertItem;
                }
            },
            Step::InsertItem => {
                show_dialog(ctx, "Forge Intro", |ui|{       
                    dialog_text(ui, "In this panel you can upgrade your items with different forgings.");
                    dialog_text(ui, "For now, you can only use the forge to craft new items, later you will unlock ways to upgrade your existing items.");
                    dialog_action(ui, "Drag an item into the forge");
                });
                if view.forge.base.upgrade().is_some() {
                    self.step = Step::InsertMaterial;
                }
            },
            Step::InsertMaterial => {
                show_dialog(ctx, "Forge Intro", |ui|{     
                    dialog_text(ui, "Crafting takes 10 items of the same type and rank, and creates a new item of one rank higher.");
                    dialog_text(ui, "As you can see, 9 material slots appeared, and your stash got auto filtered to show only valid items.");
                    dialog_text(ui, "The forge auto filter will overwrite your current filter settings and never show items marked as favorite.");
                    dialog_text(ui, "You can right click the item to remove it from the forge and return to your normal stash filter.");
                    dialog_action(ui, "Drop an item into any material slot");
                });
                if view.forge.tabs.upgrade.materials.iter().any(|m| m.upgrade().is_some()) {
                    self.step = Step::ReadUpgrade;
                }
            },
            Step::ReadUpgrade => {
                let inner_response = show_dialog(ctx, "Forge Intro", |ui|{
                    dialog_text(ui, "Once you fill all the material slots, the button at the bottom will be enabled. Clicking it will create a new item with random modifiers.");
                    ui.add_space(10.);
                    dialog_text(ui, "Additionally, if all the 10 items share a common modifier, this modifier is guaranteed to roll on the new item.");
                    dialog_text(ui, "This might not be very useful at the moment, but can be used to create powerful items later on.");
                    dialog_text(ui, "You can select the checkboxes beside the shown modifiers. This will change the stash filter to only show items that have all selected modifiers");
                    ui.add_space(10.);
                    dialog_text(ui, "All 10 items used will be deleted, be sure to not use anything important!");
                    dialog_button(ui, "Finish Forge Intro")
                });
                if inner_response.inner.is_some_and(|b| b.clicked()) {
                    return true;
                }
            },
        }
        false
    }
    fn visibility(&self, base: Visibility) -> Visibility {
        Visibility { forge: true, ..base }
    }
}

#[repr(u8)]
#[apply(UnitEnum)]
#[derive(Default)]
pub enum Step {
    #[default]
    OpenForge = 1,
    InsertItem = 2,
    InsertMaterial = 3,
    ReadUpgrade = 4,
}