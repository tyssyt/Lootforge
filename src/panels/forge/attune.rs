use std::iter;

use enumset::EnumSet;

use crate::item::tags::Rating;
use crate::mods::attune::AttuneGroup;
use crate::mods::RolledMod;
use crate::panels::forge::animation::ForgeAnimation;
use crate::panels::forge::tabs::{ForgeTabTrait, Tab};
use crate::prelude::*;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use super::common::*;

use crate::item::{item::Item, item::ItemRef};
use crate::stash::filters::ItemFilter;
use crate::stash::stash::Stash;


#[apply(Default)]
pub struct Attune {
    selected_mod: Option<u8>,
    material: ItemRef,
}

impl ForgeTabTrait for Attune {
    fn materials(&self) -> Vec<Rc<Item>> {
        self.material.upgrade().into_iter().collect()
    }

    fn create_filter(&self, base: &Item) -> Option<ItemFilter> {
        self.selected_attunement(base).map(|(group, idx)| {
            let attunement = (0..group.kind.len())
                .filter(|i| *i != idx)
                .map(|i| (group.kind, i))
                .collect();

            let excluded = iter::once(base.id).chain(
                self.material.upgrade().map(|item| item.id)
            );

            ItemFilter::of_attunement(attunement, EnumSet::all() - Rating::Favorite, excluded)
        })
    }

    fn show(&mut self, base_ref: &mut ItemRef, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> (bool, Option<ForgeAnimation>) {
        self.show_description(ui);
        ui.add_space(8.);

        if let Some(base) = base_ref.upgrade() {
            let mut changed_and_rects = ChangedAndRects::default();

            changed_and_rects.add(self.show_base(base_ref, ui, stash, visibility));
            ui.add_space(8.);
            changed_and_rects.add(self.show_material(&base, ui, stash, visibility));
            ui.add_space(8.);
            let (clicked, forge_rect) = self.show_forge_button(&base, ui);

            let animation = if clicked {
                Some(ForgeAnimation::new(Tab::Attune, changed_and_rects.rects, forge_rect))
            } else {
                None
            };
            (changed_and_rects.changed, animation)
        } else {
            (self.show_empty_base(base_ref, ui, stash, visibility), None)
        }
    }

    fn forge(&mut self, base: Rc<Item>, stash: &mut Stash, stats: &mut Stats) -> ItemRef {
        if !self.can_forge() {
            warn!("Called forge, but can't!");
            return ItemRef::new();
        }

        let idx = self.selected_mod.unwrap() as usize;
        let old_mod = self.selected_mod(&base).unwrap();
        let old_attunement_group = old_mod.mod_type().attunement().unwrap().0;
        let new_attunement_idx = self.material.upgrade().unwrap().attunements.iter().find(|(k, _)| old_attunement_group.kind == *k ).unwrap().1;

        let new_mod = RolledMod {
            mod_id: old_attunement_group[new_attunement_idx].id,
            roll: old_mod.roll,
        };

        stash.remove(self.material.upgrade().unwrap());
        stats.forged_attune += 1;

        let item = stash.modify(base, |base| base.mods[idx] = new_mod);
        Rc::downgrade(&item)
    }
}

impl Attune {
    fn show_description(&self, ui: &mut Ui) {
        ui.label("Change the attunement of a modifier. It will gain the attunement of the material");
        ui.label("The material may not have conflicting attunements");
    }

    fn show_empty_base(&mut self, base_ref: &mut ItemRef, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> bool {
        ui.vertical_centered(|ui| {
            show_item_slot(base_ref, vec2(64., 64.), None, ui, stash, visibility, accepts_base)
        }).inner.inner
    }

    fn show_base(&mut self, base_ref: &mut ItemRef, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> (bool, Rect) {
        ui.horizontal_top(|ui| {
            let base = base_ref.upgrade().unwrap();
            let response = show_item_slot(base_ref, vec2(64., 64.), None, ui, stash, visibility, accepts_base);
            let changed = ui.vertical(|ui| {
                let enabled: Vec<_> = base.mods.iter().enumerate()
                    .filter(|(_, m)| m.mod_type().attunement().is_some())
                    .map(|(i,_)| i as u8)
                    .collect();
                let changed = if enabled.len() == 1 && self.selected_mod.is_none() {
                    self.selected_mod = Some(enabled[0]);
                    true
                } else { false };
                show_mod_table_single(ui, &base, &mut self.selected_mod, enabled) || changed
            }).inner;
            (changed || response.inner, response.response.rect)
        }).inner
    }

    fn show_material(&mut self, base: &Item, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> (bool, Rect) {
        if self.material.upgrade().is_some_and(|mat| !self.valid_mat(&mat, &base)) {
            self.material = ItemRef::new();
        }
        
        let mut mat = self.material.clone();
        let response = show_item_slot(&mut mat, vec2(32., 32.), Some(base.item_type), ui, stash, visibility, |mat| self.valid_mat(mat, &base));
        self.material = mat;
        (response.inner, response.response.rect)
    }

    fn show_forge_button(&self, _: &Item, ui: &mut Ui) -> (bool, Rect) {
        let response = show_forge_button(self.can_forge(), ui);
        (response.clicked(), response.rect)
    }
}

impl Attune {
    fn selected_mod<'a>(&'a self, base: &'a Item) -> Option<&'a RolledMod> {
        self.selected_mod.map(|i| &base[i])
    }
    fn selected_attunement(&self, base: &Item) -> Option<(&'static AttuneGroup, usize)> {
        self.selected_mod(base).and_then(|m| m.mod_type().attunement())
    }
    fn valid_mat(&self, mat: &Item, base: &Item) -> bool {
        mat != base && self.selected_attunement(base).is_some_and(|(group, idx)| mat.attunements.iter().any(|(k, i)| group.kind == *k && idx != *i))
    }
    fn can_forge(&self) -> bool {
        self.material.upgrade().is_some()
    }
}

fn accepts_base(item: &Item) -> bool {
    item.mods.iter().any(|m| m.mod_type().attunement().is_some())
}