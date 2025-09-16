use crate::panels::forge::animation::ForgeAnimation;
use crate::panels::forge::attune::Attune;
use crate::panels::forge::reroll_random::RerollRandom;
use crate::panels::forge::reroll_target::RerollTarget;
use crate::panels::forge::tabs::{Tab, Tabs};
use crate::panels::forge::upgrade::Upgrade;
use crate::prelude::*;

use crate::stash::filters::ItemFilter;
use crate::stash::stash::FilterSource;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;
use crate::widgets::selectable_image::SelectableImage;
use crate::{
    item::item::ItemRef, stash::stash::Stash, widgets::{
        selectable_image::UiSelectableImage,
    }
};

#[derive(Default, Debug)]
pub struct ForgePanel {
    pub tabs: Tabs,
    pub base: ItemRef,
    cached_filter: Option<Option<ItemFilter>>,
    animation: Option<(ForgeAnimation, ItemRef)>,
}

impl ForgePanel {
    pub fn show(&mut self, ctx: &Context, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility, stats: &mut Stats) {
        if self.animation.is_some() {
            ui.disable();
        }

        let mut changed = false;
        ui.horizontal(|ui| {
            changed |= ui.selectable_image(&mut self.tabs.active, Tab::Upgrade, Tab::Upgrade.image()).changed();
            changed |= self.selection_button(ui, Tab::RerollTarget, visibility.forge_reroll_target);
            changed |= self.selection_button(ui, Tab::RerollRandom, visibility.forge_reroll_random);
            changed |= self.selection_button(ui, Tab::Attune, visibility.attune);
            changed |= self.selection_button(ui, Tab::Refine, visibility.refine);
            changed |= self.selection_button(ui, Tab::Remove, visibility.forge_remove);
        });

        ui.separator();

        let old_item_id = self.base.upgrade().map_or(0, |i| i.id);
        let(tab_changed, animation) = self.tabs.active_mut().show(&mut self.base, ui, stash, visibility);
        changed |= tab_changed;
        if let Some(animation) = animation {
            self.animation = Some((animation, Weak::new()));
        }

        if let Some((animation, result)) = &mut self.animation {
            if let Some(item) = result.upgrade().or(self.base.upgrade()) {
                let mut items: Vec<_> = self.tabs.active().materials();
                items.insert(0, item);
                let (finished, forge) = animation.show(ctx, items, visibility);                
                
                if forge && result.upgrade().is_none() {
                    if let Some(base) = self.base.upgrade() {
                        let new_item = self.tabs.active_mut().forge(base, stash, stats);
                        *result = new_item;
                        changed = true;
                    }
                }
                if finished {
                    self.animation = None;
                }
            } else {
                self.animation = None;
            }
        }

        if changed {
            self.cached_filter = None;
        }

        let new_item = self.base.upgrade();
        if new_item.as_ref().map_or(0, |i| i.id) != old_item_id {
            self.tabs.upgrade = Upgrade::default();
            self.tabs.reroll_target = RerollTarget::default();
            self.tabs.reroll_random = RerollRandom::default();
            self.tabs.attune = Attune::default();
        }
    }

    fn selection_button(&mut self, ui: &mut Ui, tab: Tab, enabled: bool) -> bool {
        if enabled {
            ui.selectable_image(&mut self.tabs.active, tab, tab.image()).changed()
        } else {
            ui.add_enabled(false, SelectableImage::new(false, tab.image())).changed()
        }
    }

    pub fn filter(&mut self) -> Option<(FilterSource, &ItemFilter)> {
        // TODO there must be a way to use these bayillion methods on Option to one-liner this somehow
        if self.cached_filter.is_none() {
            self.cached_filter = Some(self.create_filter());
        }
        self.cached_filter.as_ref().unwrap().as_ref().map(|f| (FilterSource::Forge, f))
    }

    fn create_filter(&self) -> Option<ItemFilter> {
        if let Some(base) = self.base.upgrade() {
            self.tabs.active().create_filter(&base)
        } else {
            None
        }
    }
}