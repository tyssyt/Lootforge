use std::iter;

use enumset::EnumSet;

use crate::item::tags::Rating;
use crate::panels::forge::animation::ForgeAnimation;
use crate::panels::forge::common;
use crate::panels::forge::tabs::{ForgeTabTrait, Tab};
use crate::prelude::*;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use super::common::*;

use crate::item::{item::Item, item::ItemRef};
use crate::stash::filters::ItemFilter;
use crate::stash::stash::Stash;


#[apply(Default)]
pub struct RerollTarget {
    selected_mod: Option<u8>,
    pub material: ItemRef,
}

impl ForgeTabTrait for RerollTarget {
    fn materials(&self) -> Vec<Rc<Item>> {
        self.material.upgrade().into_iter().collect()
    }

    fn create_filter(&self, base: &Item) -> Option<ItemFilter> {
        let mods = self.selected_mod(base).into_iter().map(|m| (m,1));
        let excluded = iter::once(base.id).chain(
            self.material.upgrade().map(|item| item.id)
        );

        Some(ItemFilter::new(
            base.item_type,
            EnumSet::all() - Rating::Favorite,
            base.rank(),
            mods,
            excluded
        ))
    }

    fn show(&mut self, base_ref: &mut ItemRef, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> (bool, Option<ForgeAnimation>) {
        self.show_description(ui);
        ui.add_space(8.);

        if let Some(base) = base_ref.upgrade() {
            if let Some(i) = base.rerolled_mod_idx() {
                self.selected_mod = Some(i)
            }

            let mut changed_and_rects = ChangedAndRects::default();

            changed_and_rects.add(self.show_base(base_ref, ui, stash, visibility));
            ui.add_space(8.);
            changed_and_rects.add(self.show_material(&base, ui, stash, visibility));
            ui.add_space(8.);
            let (clicked, forge_rect) = self.show_forge_button(&base, ui);

            let animation = if clicked {
                Some(ForgeAnimation::new(Tab::RerollTarget, changed_and_rects.rects, forge_rect))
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

        let mut rng = rand::rng();
        let idx = self.selected_mod.unwrap();
        let old_mod_id = base[idx].mod_id;

        let new_mod = loop {
            let new_mod = base.item_type.roll_mod(&mut rng, &base.mods);
            if new_mod.mod_id != old_mod_id {
                break new_mod;
            }
        };

        stash.remove(self.material.upgrade().unwrap());
        stats.forged_reroll_target += 1;

        let item = stash.modify(base, |base| {
            base.mods[idx as usize] = new_mod;
            base.rerolled_mod_idx = idx;
        });
        Rc::downgrade(&item)
    }
}

impl RerollTarget {
    fn show_description(&self, ui: &mut Ui) {
        ui.label("Reroll a targeted modifier. This requires an item of the same rank with the targeted mod as material");
        ui.label("Once you target reroll a modifier, it is marked as rerolled, and no other mods can be targeted for this forge");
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
                let enabled = base
                    .rerolled_mod_idx()
                    .map(|i| vec![i])
                    .unwrap_or_else(|| (0..base.rank()).collect());
                show_mod_table_single(ui, &base, &mut self.selected_mod, enabled)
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
        let response = common::show_forge_button(self.can_forge(), ui);
        (response.clicked(), response.rect)
    }
}

impl RerollTarget {
    fn selected_mod(&self, base: &Item) -> Option<u16> {
        self.selected_mod.map(|i| base[i].mod_id)
    }
    fn valid_mat(&self, mat: &Item, base: &Item) -> bool {
        mat != base && mat.item_type == base.item_type && mat.rank() == base.rank()
            && self.selected_mod(base).is_some_and(|m| mat.has_mod(m))
    }
    fn can_forge(&self) -> bool {
        self.material.upgrade().is_some()
    }
}

fn accepts_base(_item: &Item) -> bool {
    true
}