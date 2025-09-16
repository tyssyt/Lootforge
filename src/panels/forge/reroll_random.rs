use std::iter;

use enumset::EnumSet;

use crate::item::tags::Rating;
use crate::panels::forge::animation::ForgeAnimation;
use crate::panels::forge::tabs::{ForgeTabTrait, Tab};
use crate::prelude::*;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use super::common::{self, *};

use crate::item::{item::Item, item::ItemRef};
use crate::stash::filters::ItemFilter;
use crate::stash::stash::Stash;


#[apply(Default)]
pub struct RerollRandom {
    selected_mods: Vec<u8>,
    pub material: ItemRef,
}

impl ForgeTabTrait for RerollRandom {
    fn materials(&self) -> Vec<Rc<Item>> {
        self.material.upgrade().into_iter().collect()
    }

    fn create_filter(&self, base: &Item) -> Option<ItemFilter> {
        let excluded = iter::once(base.id).chain(
            self.material.upgrade().map(|item| item.id)
        );

        Some(ItemFilter::new(
            base.item_type,
            EnumSet::all() - Rating::Favorite,
            base.rank(),
            self.selected_mod_counts(base),
            excluded
        ))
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
                Some(ForgeAnimation::new(Tab::RerollRandom, changed_and_rects.rects, forge_rect))
            } else {
                None
            };
            (changed_and_rects.changed, animation)
        } else {
            (self.show_empty_base(base_ref, ui, stash, visibility), None)
        }
    }
    
    fn forge(&mut self, base: Rc<Item>, stash: &mut Stash, stats: &mut Stats) -> ItemRef {
        if !self.can_forge(&base) {
            warn!("Called forge, but can't!");
            return ItemRef::new();
        }

        let mut rng = rand::rng();
        let unprotected_mods = self.unprotected_mods(&base);
        let old_mod_id = unprotected_mods.pick_weighted(&mut rng, |(_,c)| *c).0;
        let idx = base.mods.iter().enumerate().filter(|(_, m)| m.mod_id == old_mod_id).pick(&mut rng).0;

        let reset_rerolled_mod_idx = base.rerolled_mod_idx().is_some_and(|i| i as usize == idx);

        let new_mod = loop {
            let new_mod = base.item_type.roll_mod(&mut rng, &base.mods);
            if new_mod.mod_id != old_mod_id {
                break new_mod;
            }
        };

        stash.remove(self.material.upgrade().unwrap());
        stats.forged_reroll_random += 1;

        let item = stash.modify(base, |base| {
            base.mods[idx] = new_mod;
            if reset_rerolled_mod_idx {
                base.rerolled_mod_idx = u8::MAX;
            }
        });
        Rc::downgrade(&item)
    }
}

impl RerollRandom {
    fn show_description(&self, ui: &mut Ui) {
        ui.label("Reroll a random modifier. This requires an item of the same rank as material");
        ui.label("If a modifier is shared between the items, it is protected from rerolling");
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
            let changed = ui.vertical(|ui| show_mod_table_multi(ui, &base, &mut self.selected_mods, (0..base.rank()).collect())).inner;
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

    fn show_forge_button(&self, base: &Item, ui: &mut Ui) -> (bool, Rect) {
        let response = common::show_forge_button(self.can_forge(base), ui);
        (response.clicked(), response.rect)
    }
}

impl RerollRandom {
    fn selected_mod_counts(&self, base: &Item) -> impl Iterator<Item = (u16, u8)> {
        self.selected_mods.iter()
            .map(|i| base[*i].mod_id)
            .counts().into_iter()
            .map(|(m, c)| (m, c as u8))
    }
    fn valid_mat(&self, mat: &Item, base: &Item) -> bool {
        mat != base && mat.item_type == base.item_type && mat.rank() == base.rank()
            && mat.has_all_mods(self.selected_mod_counts(&base))
    }
    fn unprotected_mods(&self, base: &Item) -> Vec<(u16, u8)> {  
        let material = self.material.upgrade().unwrap();
        base.mods.iter()
            .map(|m| m.mod_id)
            .counts().into_iter()
            .map(|(m, c)| (m, c as u8))
            .map(|(m, c)| (m, c - material.mod_count(m).at_most(c)))
            .filter(|(_, c)| *c > 0)
            .collect()
    }
    fn can_forge(&self, base: &Item) -> bool {
        self.material.upgrade().is_some() && self.unprotected_mods(&base).len() > 0
    }
}

fn accepts_base(_item: &Item) -> bool {
    true
}