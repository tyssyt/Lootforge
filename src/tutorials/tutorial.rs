use std::sync::LazyLock;

use crate::game::{Model, View};
use crate::prelude::*;
use crate::stash::filters::ItemFilter;
use crate::stash::order::PartialOrder;
use crate::stash::stash::{FilterSource, Stash};
use crate::stats::Stats;
use crate::tutorials::forge_intro::ForgeIntro;
use crate::tutorials::attunement::AttunementTutorial;
use crate::tutorials::reroll_random::RerollRandomTutorial;
use crate::tutorials::intro::Intro;
use crate::tutorials::reroll_target::RerollTargetTutorial;
use crate::tutorials::visibility::Visibility;

use enum_dispatch::enum_dispatch;
use enumset::EnumSet;
use strum::IntoDiscriminant;

#[derive(Debug, Default)]
pub struct TutorialPlayer {
    pub active: Option<TutorialEnum>,
    pub watched: EnumSet<TutorialEnumDiscriminants>,
}

impl TutorialPlayer {
    pub fn new(
        active: Option<TutorialEnum>,
        watched: EnumSet<TutorialEnumDiscriminants>,
    ) -> Self {
        Self { active, watched }
    }

    pub fn show(&mut self, ctx: &Context, model: &Model, view: &View) {
        if let Some(tutorial) = &mut self.active {
            if tutorial.show(ctx, model, view) {
                self.watched.insert(tutorial.discriminant());
                self.active = None;
            }
        }
    }
    pub fn visibility(&self) -> Visibility {
        let visibility = Visibility {
            dungeon: true,
            loot_filter: true,
            dungeon_buttons: true,
            header: true,
            wardrobes_selector: false,
            forge: self.watched.contains(TutorialEnumDiscriminants::ForgeIntro),
            forge_reroll_target: self.watched.contains(TutorialEnumDiscriminants::RerollTargetTutorial),
            forge_reroll_random: self.watched.contains(TutorialEnumDiscriminants::RerollRandomTutorial),
            attune: self.watched.contains(TutorialEnumDiscriminants::AttunementTutorial),
            refine: false,
            forge_remove: false,
        };

        if let Some(tutorial) = &self.active {
            tutorial.visibility(visibility)
        } else {
            visibility
        }
    }
}
impl TutorialPlayer {
    pub fn start_intro(&mut self) {
        if self.active.is_some() {
            panic!()
        }
        self.active = Some(Intro::default().into());
    }
    pub fn check(&mut self, stash: &Stash, stats: &Stats) {
        if self.active.is_some() {
            return;
        }

        static FILTER_FORGE_INTRO: LazyLock<ItemFilter>   = LazyLock::new(|| ItemFilter::of_rank(1));
        static FILTER_REROLL_RANDOM: LazyLock<ItemFilter> = LazyLock::new(|| ItemFilter::of_rank(2));
        static FILTER_REROLL_TARGET: LazyLock<ItemFilter> = LazyLock::new(|| ItemFilter::of_rank(3));

        if !self.watched.contains(TutorialEnumDiscriminants::ForgeIntro)
            && (stats.dungeon_deepest_cleared_floor >= 4 || Self::check_stash_n_items_rank_m(FilterSource::TutorialCheckForgeIntro, &FILTER_FORGE_INTRO, 10, stash))
        {
            self.active = Some(ForgeIntro::default().into());
        } else if !self.watched.contains(TutorialEnumDiscriminants::RerollRandomTutorial) && self.watched.contains(TutorialEnumDiscriminants::ForgeIntro) 
            && (stats.dungeon_deepest_cleared_floor >= 6 || Self::check_stash_n_items_rank_m(FilterSource::TutorialCheckRerollRandom, &FILTER_REROLL_RANDOM, 5, stash))
        {
            self.active = Some(RerollRandomTutorial::default().into());
        } else if !self.watched.contains(TutorialEnumDiscriminants::AttunementTutorial) && self.watched.contains(TutorialEnumDiscriminants::ForgeIntro)
            && stats.dungeon_deepest_cleared_floor >= 10
        {
            self.active = Some(AttunementTutorial::default().into());
        } else if !self.watched.contains(TutorialEnumDiscriminants::RerollTargetTutorial) && self.watched.contains(TutorialEnumDiscriminants::RerollRandomTutorial)
            && (stats.dungeon_deepest_cleared_floor >= 15 || Self::check_stash_n_items_rank_m(FilterSource::TutorialCheckRerollTarget, &FILTER_REROLL_TARGET, 6, stash))
        {
            self.active = Some(RerollTargetTutorial::default().into());
        }
    }

    fn check_stash_n_items_rank_m(source: FilterSource, filter: &ItemFilter, items: usize, stash: &Stash) -> bool {
        // TODO would be lovely to have a more advanced filter language that can query per item type and store len
        // TODO or, alternatively, abandon the filter concept here and just recheck every time the stash changes, and cache yes/no
        let order = PartialOrder::Type.into();
        stash.filtered_items_cached(source, filter, &order)
            .iter()
            .chunk_by(|i| i.item_type)
            .into_iter()
            .any(|(_, group)| group.count() >= items)
    }
}

#[enum_dispatch]
pub trait Tutorial: std::fmt::Debug {
    fn show(&mut self, ctx: &Context, model: &Model, view: &View) -> bool;
    fn visibility(&self, base: Visibility) -> Visibility;
}

#[enum_dispatch(Tutorial)]
#[derive(Debug, strum::EnumDiscriminants)]
#[strum_discriminants(derive(strum::Display, strum::EnumIter, enumset::EnumSetType))]
#[strum_discriminants(enumset(no_super_impls, repr = "u32"))]
pub enum TutorialEnum {
    Intro,
    ForgeIntro,
    RerollRandomTutorial,
    AttunementTutorial,
    RerollTargetTutorial,
}
