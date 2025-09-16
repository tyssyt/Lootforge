use crate::prelude::*;

#[derive(Default, Debug)]
pub struct Stats {
    pub runs_finished: u32,
    pub items_found: u32,

    pub forged_upgrade: u32,
    pub forged_reroll_target: u32,
    pub forged_reroll_random: u32,
    pub forged_attune: u32,
    pub forged_refine: u32, // TODO
    pub forged_remove: u32, // TODO

    pub dungeon_deepest_cleared_floor: u16,

    // TODO combat stats, damage dealt, damage taken, damage healed, damage shielded
    // TODO actual runs, store like the last 100 or so
}