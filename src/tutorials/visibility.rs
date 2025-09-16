use crate::prelude::*;

#[derive(Debug, Default)]
pub struct Visibility {
    // intro
    pub dungeon: bool,
    pub loot_filter: bool,
    pub dungeon_buttons: bool,
    pub header: bool,
    
    // later
    pub wardrobes_selector: bool, // around 5, or maybe when all slots are filled?
    pub forge: bool, // as soon as we get 10 items of the same type and rank
    pub forge_reroll_target: bool, // as soon as we get 2 items of same type and rank (>= 2), with a shared mod
    pub forge_reroll_random: bool, // 15? defo after rank 3 items so > 10
    // TODO consider hiding the icon before unlock?
    pub forge_attune: bool, // at so with rank 2 there could be attune scenarios, but not really...
    pub forge_refine: bool,
    pub forge_remove: bool,
}
