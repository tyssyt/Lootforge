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
                    // TODO more
                    dialog_text(ui, "You unlocked your first forging");
                    dialog_action(ui, "Open the forge panel");
                });
                if view.left_panel.is_forge() {
                    self.step = Step::InsertItem;
                }
            },
            Step::InsertItem => {
                show_dialog(ctx, "Forge Intro", |ui|{                    
                    // TODO more
                    dialog_text(ui, "Look, locked buttons. You can only upgrade and will get those later");
                    dialog_text(ui, "Lets start by putting in an item");
                    dialog_action(ui, "Item PLX");
                });
                if view.forge.base.upgrade().is_some() {
                    self.step = Step::InsertMaterial;
                }
            },
            Step::InsertMaterial => {
                show_dialog(ctx, "Forge Intro", |ui|{
                    // TODO material slots appeared
                    // TODO forging always means combining a base item with other items as material
                    // TODO depending on the forge, materials need to satisfy different condition
                    // TODO you unlocked upgrade, which needs 10 items of the same rank (base + 9 materials) to higher rank
                    // TODO for now, drag any item into a material slot
                    dialog_text(ui, "Look, filter auto adjusted to only show items that are valid materials");
                    dialog_text(ui, "Favoured Items will never be shown");
                    dialog_action(ui, "Drop an item into the material slot");
                });
                if view.forge.upgrade.materials.iter().any(|m| m.upgrade().is_some()) {
                    self.step = Step::ReadUpgrade;
                }
            },
            Step::ReadUpgrade => {
                let inner_response = show_dialog(ctx, "Forge Intro", |ui|{
                    // the new item will have random mods
                    // not important right now, but you can preserve one if all same (or even multiple mods)
                    // you can click the checkbox next to the mod to adjust the loot filter to show only items with that mod
                    dialog_text(ui, "the new item will have random mod");
                    dialog_text(ui, "The items will be removed, be sure to not use anything important");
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