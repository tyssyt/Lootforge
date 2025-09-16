use crate::prelude::*;
use crate::game::{Model, View};
use crate::stats::Stats;
use crate::tutorials::forge_intro::ForgeIntro;
use crate::tutorials::intro::Intro;
use crate::tutorials::visibility::Visibility;

use enum_dispatch::enum_dispatch;


#[derive(Debug, Default)]
pub struct TutorialPlayer {
    pub tutorial: Option<TutorialEnum>,

    pub forge_intro_watched: bool,
}

impl TutorialPlayer {
    pub fn show(&mut self, ctx: &Context, model: &Model, view: &View) {
        if let Some(tutorial) = &mut self.tutorial {
            if tutorial.show(ctx, model, view) {                
                match tutorial {
                    TutorialEnum::Intro(..) => {},
                    TutorialEnum::ForgeIntro(..) => self.forge_intro_watched = true,
                }
                self.tutorial = None;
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
            forge: true,
            forge_reroll_target: true,
            forge_reroll_random: true,
            forge_attune: false,
            forge_refine: false,
            forge_remove: false,
        };

        if let Some(tutorial) = &self.tutorial {
            tutorial.visibility(visibility)
        } else {
            visibility
        }
    }
}
impl TutorialPlayer {
    pub fn start_intro(&mut self) {
        if self.tutorial.is_some() {
            panic!()
        }
        self.tutorial = Some(Intro::default().into());
    }
    pub fn check(&mut self, stats: &Stats) {
        if self.tutorial.is_some() {
            return;
        }

        if !self.forge_intro_watched && stats.dungeon_deepest_cleared_floor >= 4 {
            self.tutorial = Some(ForgeIntro::default().into());
        }
    }
}

#[enum_dispatch]
pub trait Tutorial: std::fmt::Debug {
    fn show(&mut self, ctx: &Context, model: &Model, view: &View) -> bool;
    fn visibility(&self, base: Visibility) -> Visibility;
}

#[enum_dispatch(Tutorial)]
#[derive(Debug)]
pub enum TutorialEnum {
    Intro,
    ForgeIntro,
}