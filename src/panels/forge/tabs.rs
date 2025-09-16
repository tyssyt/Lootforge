use crate::prelude::*;

use crate::item::item::{Item, ItemRef};
use crate::stash::filters::ItemFilter;
use crate::stash::stash::Stash;
use crate::stats::Stats;
use crate::tutorials::visibility::Visibility;

use super::attune::Attune;
use super::reroll_random::RerollRandom;
use super::reroll_target::RerollTarget;
use super::upgrade::Upgrade;

use super::animation::ForgeAnimation;

#[derive(Default, Debug)]
pub struct Tabs {
    pub active: Tab,

    pub upgrade: Upgrade,
    pub reroll_target: RerollTarget,
    pub reroll_random: RerollRandom,
    pub attune: Attune,
}
impl Tabs {
    pub fn active(&self) -> &dyn ForgeTabTrait {
        match self.active {
            Tab::Upgrade =>      &self.upgrade,
            Tab::RerollTarget => &self.reroll_target,
            Tab::RerollRandom => &self.reroll_random,
            Tab::Attune =>       &self.attune,
            Tab::Refine => todo!(),
            Tab::Remove => todo!(),
        }
    }

    pub fn active_mut(&mut self) -> &mut dyn ForgeTabTrait {
        match self.active {
            Tab::Upgrade =>      &mut self.upgrade,
            Tab::RerollTarget => &mut self.reroll_target,
            Tab::RerollRandom => &mut self.reroll_random,
            Tab::Attune =>       &mut self.attune,
            Tab::Refine => todo!(),
            Tab::Remove => todo!(),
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

pub trait ForgeTabTrait {
    fn materials(&self) -> Vec<Rc<Item>>;
    fn create_filter(&self, base: &Item) -> Option<ItemFilter>;
    
    fn show(&mut self, base_ref: &mut ItemRef, ui: &mut Ui, stash: &mut Stash, visibility: &Visibility) -> (bool, Option<ForgeAnimation>);   
    fn forge(&mut self, base: Rc<Item>, stash: &mut Stash, stats: &mut Stats) -> ItemRef;
}