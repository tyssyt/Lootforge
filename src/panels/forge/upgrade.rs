use std::iter;

use enumset::EnumSet;

use crate::item::tags::Rating;
use crate::mods::roll_tables::ALL_MODS;
use crate::panels::forge::animation::ForgeAnimation;
use crate::panels::forge::tabs::{ForgeTabTrait, Tab};
use crate::prelude::*;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use super::common::*;

use crate::item::{item::Item, item::ItemRef};
use crate::stash::filters::ItemFilter;
use crate::stash::stash::{FilterSource, Stash};

#[apply(Default)]
pub struct Upgrade {
    selected_mods: Vec<u8>,
    pub materials: [ItemRef; 9],
}

impl ForgeTabTrait for Upgrade {
    fn materials(&self) -> Vec<Rc<Item>> {
        self.materials.iter().filter_map(|m| m.upgrade()).collect()
    }

    fn create_filter(&self, base: &Item) -> Option<ItemFilter> {
        let excluded = self.materials.iter()
            .filter_map(|m| m.upgrade())
            .map(|m| m.id)
            .chain(iter::once(base.id));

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
            changed_and_rects.add_all(self.show_material(&base, ui, stash, visibility));
            ui.add_space(4.);
            changed_and_rects.changed |= self.show_fill_button(ui, stash);
            let (clicked, forge_rect) = self.show_forge_button(&base, ui);

            let animation = if clicked {
                Some(ForgeAnimation::new(Tab::Upgrade, changed_and_rects.rects, forge_rect))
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
        let protected_mods = self.protected_mods(&base).into_iter()
            .flat_map(|(m, c)| iter::repeat_n(m, c as usize))
            .map(|m| ALL_MODS[&m].roll(&mut rng))
            .collect();
        let new_item = Item::random_with_mods(&mut rng, base.item_type, base.rank() + 1, protected_mods);

        self.materials.iter().for_each(|mat| stash.remove(mat.upgrade().unwrap()));
        stash.remove(base);
        stats.forged_upgrade += 1;

        Rc::downgrade(&stash.add(new_item))
    }
}

impl Upgrade {
    fn show_description(&self, ui: &mut Ui) {
        ui.label("Upgrade 10 Items of the same rank to an item a rank higher");
        ui.label("If a modifier is present on all 10 items, it will be transferred to the upgraded item");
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

    fn show_material(&mut self, base: &Item, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> ChangedAndRects {
        self.remove_invalid_materials(&base);
        
        let mut changed_and_rects = ChangedAndRects::default();
        ui.horizontal_wrapped(|ui| {
            let clone = self.clone(); // TODO find a way to do this witout clone
            for material in &mut self.materials {
                let response= show_item_slot(material, vec2(32., 32.), Some(base.item_type), ui, stash, visibility, |mat| clone.valid_new_mat(mat, &base));
                changed_and_rects.add((response.inner, response.response.rect));
            }
        });
        changed_and_rects
    }

    fn show_fill_button(&mut self, ui: &mut Ui, stash: &Stash) -> bool {
        // this is a bit hacky to get to the items without needing a reference to the loot panel, but it works
        if ui.button("Fill Materials").clicked() {
            if let Some(stash_items) = stash.get_cache_entry(FilterSource::Forge) {
                let stash_iter = stash_items.iter().rev();
                let mat_iter = self.materials.iter_mut().filter(|m| m.upgrade().is_none());

                for (item, mat) in stash_iter.zip(mat_iter) {
                    if mat.upgrade().is_none() {
                        *mat = Rc::downgrade(item);
                    }
                }
            }
            true
        } else {
            false
        }
    }

    fn show_forge_button(&self, _: &Item, ui: &mut Ui) -> (bool, Rect) {
        let response = show_forge_button(self.can_forge(), ui);
        (response.clicked(), response.rect)
    }
}

impl Upgrade {    
    fn selected_mod_counts(&self, base: &Item) -> impl Iterator<Item = (u16, u8)> {
        self.selected_mods.iter()
            .map(|i| base[*i].mod_id)
            .counts().into_iter()
            .map(|(m, c)| (m, c as u8))
    }
    fn valid_mat(&self, mat: &Item, base: &Item) -> bool {
        mat != base && mat.item_type == base.item_type && mat.rank() == base.rank() && mat.has_all_mods(self.selected_mod_counts(&base))
    }
    fn valid_new_mat(&self, mat: &Item, base: &Item) -> bool {
        self.valid_mat(mat, base) && self.is_unique_mat(mat)
    }
    fn is_unique_mat(&self, mat: &Item) -> bool {
        self.materials.iter()
            .filter_map(|mat| mat.upgrade())
            .all(|m| m.as_ref() != mat)
    }
    fn can_forge(&self) -> bool {
        self.materials.iter().all(|mat| mat.upgrade().is_some())
    }

    fn remove_invalid_materials(&mut self, base: &Item) {
        // TODO it's inefficient to run selected_mod_counts for every material
        for i in 0..self.materials.len() {
            if self.materials[i].upgrade().is_some_and(|mat| !self.valid_mat(&mat, &base)) {
                self.materials[i] = ItemRef::new();
            }
        }
    }

    fn protected_mods(&self, base: &Item) -> Vec<(u16, u8)>  {
        let materials: Vec<_> = self.materials.iter()
            .map(|mat| mat.upgrade().unwrap())
            .collect();
        base.mods.iter()
            .map(|m| m.mod_id)
            .counts().into_iter()
            .map(|(m, c)| (m, c as u8))
            .map(|(m, c)| (m, c.at_most(material_mod_count(m, &materials))))
            .filter(|(_, c)| *c > 0)
            .collect()
    }
}

fn accepts_base(_item: &Item) -> bool {
    true
}

fn material_mod_count(mod_id: u16, materials: &Vec<Rc<Item>>) -> u8 {
    materials.iter()
        .map(|mat| mat.mod_count(mod_id))
        .min().unwrap()
}