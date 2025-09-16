use crate::game::View;
use crate::{game::Model, prelude::*};

use super::{visibility::Visibility, tutorial::Tutorial};
use super::common::*;

#[derive(Debug, Default)]
pub struct AttunementTutorial {
    pub step: Step,
}

impl Tutorial for AttunementTutorial {
    fn show(&mut self, ctx: &Context, _model: &Model, view: &View) -> bool {
        match self.step {
            Step::OpenForge => {
                show_dialog(ctx, "Attunement unlocked", |ui|{
                    dialog_text(ui, "You unlocked a new forging.");
                    dialog_action(ui, "Open the forge panel and select the new icon to view it");
                });
                if view.left_panel.is_forge() && view.forge.tabs.active.is_attune() {
                    self.step = Step::InsertItem;
                }
            },
            Step::InsertItem => {
                show_dialog(ctx, "Attunement unlocked", |ui|{       
                    dialog_text(ui, "Some modifiers, like damage penetration, are attunable, and can be attuned to a different damage type.");
                    dialog_text(ui, "Attunable modifier have the attune symbol besides them.");
                    dialog_action(ui, "Drag an item with an attuneable modifier into the forge to see more");
                });
                if view.forge.base.upgrade().is_some() {
                    self.step = Step::ReadUpgrade;
                }
            },
            Step::ReadUpgrade => {
                let inner_response = show_dialog(ctx, "Attunement unlocked", |ui|{
                    dialog_text(ui, "You can use the checkbox to choose the modifier you want to attune.");
                    ui.add_space(10.);
                    dialog_text(ui, "For the material, you need an item that has an attunable modifier. Your base will be attuned to that. So if the material is attuned to void, and you are attuning a penetration modifier on the base, the new modifier will be void penetration.");
                    dialog_text(ui, "Attunement will not change the numeric value of a modifier.");
                    ui.add_space(10.);
                    dialog_text(ui, "If an item has mods with different attunemnt, i.e. void & fracture penetration, it cannot be used as material.");
                    dialog_text(ui, "Items that can be used as attunement material are marked with the attune symbol, and the discription will show what it will attune to.");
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
        Visibility { forge: true, attune: true, ..base }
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