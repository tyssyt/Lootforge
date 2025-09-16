use crate::panels::forge::attune::Attune;
use crate::panels::forge::reroll_random::RerollRandom;
use crate::panels::forge::reroll_target::RerollTarget;
use crate::panels::forge::upgrade::Upgrade;
use crate::prelude::*;

use crate::stash::filters::ItemFilter;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use crate::widgets::selectable_image::SelectableImage;
use crate::{
    item::item::ItemRef, stash::stash::Stash, widgets::{
        selectable_image::UiSelectableImage,
    }
};

#[apply(Default)]
pub struct ForgePanel {
    tab: Tab,
    pub base: ItemRef,
    cached_filter: Option<Option<ItemFilter>>,

    pub upgrade: Upgrade,
    reroll_target: RerollTarget,
    reroll_random: RerollRandom,
    attune: Attune,
}

impl ForgePanel {
    pub fn show(&mut self, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility, stats: &mut Stats) {
        let mut changed = false;
        ui.horizontal(|ui| {
            changed |= ui.selectable_image(&mut self.tab, Tab::Upgrade, Tab::Upgrade.image()).changed();
            changed |= self.selection_button(ui, Tab::RerollTarget, visibility.forge_reroll_target);
            changed |= self.selection_button(ui, Tab::RerollRandom, visibility.forge_reroll_random);
            changed |= self.selection_button(ui, Tab::Attune, visibility.forge_attune);
            changed |= self.selection_button(ui, Tab::Refine, visibility.forge_refine);
            changed |= self.selection_button(ui, Tab::Remove, visibility.forge_remove);
        });

        ui.separator();

        let old_item_id = self.base.upgrade().map_or(0, |i| i.id);
        changed |= match self.tab {
            Tab::Upgrade      => self.upgrade.show(&mut self.base, ui, stash, stats),
            Tab::RerollTarget => self.reroll_target.show(&mut self.base, ui, stash, stats),
            Tab::RerollRandom => self.reroll_random.show(&mut self.base, ui, stash, stats),
            Tab::Attune       => self.attune.show(&mut self.base, ui, stash, stats),
            Tab::Refine => false,       // TODO
            Tab::Remove => false,       // TODO
        };

        if changed {
            self.cached_filter = None;
        }

        let new_item = self.base.upgrade();
        if new_item.as_ref().map_or(0, |i| i.id) != old_item_id {
            self.upgrade = Upgrade::default();
            self.reroll_target = RerollTarget::default();
            self.reroll_random = RerollRandom::default();
            self.attune = Attune::default();
        }
    }

    fn selection_button(&mut self, ui: &mut Ui, tab: Tab, enabled: bool) -> bool {
        if enabled {
            ui.selectable_image(&mut self.tab, tab, tab.image()).changed()
        } else {
            ui.add_enabled(false, SelectableImage::new(false, tab.image())).changed()
        }
    }

    pub fn filter(&mut self) -> Option<&ItemFilter> {
        if self.cached_filter.is_none() {
            self.cached_filter = Some(self.create_filter());
        }
        self.cached_filter.as_ref().unwrap().as_ref()
    }

    fn create_filter(&self) -> Option<ItemFilter> {
        if let Some(base) = self.base.upgrade() {
            match self.tab {
                Tab::Upgrade => Some(self.upgrade.filter(&base)),
                Tab::RerollTarget => Some(self.reroll_target.filter(&base)),
                Tab::RerollRandom => Some(self.reroll_random.filter(&base)),
                Tab::Attune => self.attune.filter(&base),
                Tab::Refine => None, // TODO
                Tab::Remove => None, // TODO
            }
        } else {
            None
        }
    }
}

#[apply(UnitEnum)]
#[derive(Default)]
pub enum Tab {
    #[default]
    Upgrade,
    RerollTarget,
    RerollRandom,
    Attune,
    Refine, // or enhance, temper, anneal
    Remove,
}
impl Tab {
    pub fn image(&self) -> Image<'_> {
        use Tab::*;
        let source = match *self {
            Upgrade => include_image!("../../../assets/icons/upgrade.png"),
            RerollTarget => include_image!("../../../assets/icons/card-exchange.png"),
            RerollRandom => include_image!("../../../assets/icons/cycle.png"),
            Attune => include_image!("../../../assets/icons/recycle.png"),
            Refine => include_image!("../../../assets/icons/up-card.png"),
            Remove => include_image!("../../../assets/icons/card-burn.png"),
        };
        Image::new(source).fit_to_exact_size(vec2(32., 32.))
    }
}
