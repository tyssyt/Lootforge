#[derive(Debug)]
pub struct Visibility {
    // intro
    pub dungeon: bool,
    pub loot_filter: bool,
    pub dungeon_buttons: bool,
    pub header: bool,
    
    pub wardrobes_selector: bool, // lets leave it out for now
    pub forge: bool,
    pub forge_reroll_target: bool, // 15? defo after rank 3 items so > 10
    pub forge_reroll_random: bool, // as soon as we get 2 items of same type and rank (>= 2), with a shared mod
    
    pub attune: bool, // at so with rank 2 there could be attune scenarios, but not really...
    pub refine: bool,
    pub forge_remove: bool,
}
