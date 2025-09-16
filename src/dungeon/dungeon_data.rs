use std::collections::BTreeMap;

use crate::{prelude::*, stats::Stats};

use super::{dungeon::Dungeon, reward::RewardChest};
use crate::{combat::skill::skill::SkillStats, equipment::wardrobe::EquipmentSet};

#[derive(Debug, SmartDefault)]
pub struct DungeonData {
    #[default(Dungeon::dummy())]
    pub cur: Dungeon,
    pub rewards: BTreeMap<u16, Vec<RewardChest>>,
    pub auto_restart: bool,
}
impl DungeonData {
    pub fn restart(&mut self, equipment: &EquipmentSet) {
        self.cur = Dungeon::new(equipment, rand::rng().random());
    }

    pub fn tick(&mut self, equipment: &EquipmentSet, stats: &mut Stats) -> Option<DungeonTick> {
        let (tick, reward) = self.cur.tick();
        if let Some(reward) = reward {
            stats.runs_finished += 1;
            stats.dungeon_deepest_cleared_floor = reward.depth.at_least(stats.dungeon_deepest_cleared_floor);
            if reward.items.len() > 0 {
                self.rewards.entry(reward.depth).or_default().push(reward);
            }
            if self.auto_restart {
                self.restart(equipment);
            }
        }
        tick
    }
}

#[apply(Default)]
pub struct DungeonTick {
    pub new_battle: bool,
    pub skills: Vec<SkillStats>,
}
