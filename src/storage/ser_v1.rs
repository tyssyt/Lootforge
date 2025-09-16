use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
    u8,
};

use enumset::EnumSet;
use web_time::SystemTime;

use crate::{game::Model, prelude::*, stats::Stats, storage::ser::MAGIC, tutorials::{self, attunement::AttunementTutorial, forge_intro::{self, ForgeIntro}, intro::{self, Intro}, reroll_random::{self, RerollRandomTutorial}, reroll_target::{self, RerollTargetTutorial}, tutorial::{TutorialEnum, TutorialPlayer}}};
use crate::combat::skill::targeting::Targeting;
use crate::dungeon::{dungeon::Dungeon, dungeon_data::DungeonData, floor::Floor, reward::RewardChest};
use crate::elemental::Element;
use crate::equipment::{equipment::{CommonEquip, FighterEquip}, wardrobe::{EquipmentSet, Wardrobe}};
use crate::item::{item::{Item, ItemRef}, item_type::ItemType, tags::{ItemTags, Rating}};
use crate::mods::RolledMod;
use crate::stash::stash::Stash;
use crate::timekeeper::Timekeeper;


const CRC: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);

// trait SerV1: Sized {
//     fn ser(&self, bytes: &mut Vec<u8>);
//     fn deser(bytes: &mut &[u8]) -> Option<Self>;
// }

// impl SerV1 for Timekeeper {

//     fn ser(&self, bytes: &mut Vec<u8>) {
//         ser_u64(bytes, self.last_save_wall.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
//         ser_u64(bytes, self.last_save_sim.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
//         ser_u64(bytes, self.game_start.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
//     }
//     fn deser(bytes: &mut &[u8]) -> Option<Timekeeper> {
//         Some(Timekeeper::new (
//             SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
//             SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
//             SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
//         ))
//     }

// }

pub fn validate(bytes: &[u8]) -> Option<u64> {
    if bytes.len() < 1000 {
        return None;
    }
    let check_sum = CRC.checksum(&bytes[..bytes.len() - 4]).to_le_bytes();
    if &bytes[bytes.len() - 4..] != check_sum {
        return None;
    }

    Some(u64::from_le_bytes(bytes[9..17].try_into().ok()?))
}

// TODO if I use a trait, I don't have to make everything pub :)

pub fn ser(model: &Model) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(1000);

    bytes.extend_from_slice(&MAGIC);
    ser_u8(&mut bytes, 1);
    ser_timekeeper(&mut bytes, &model.timekeeper);
    let items = ser_stash(&mut bytes, &model.stash);
    ser_wardrobe(&mut bytes, &model.wardrobe, &items);
    ser_dungeon_data(&mut bytes, &model.dungeon);
    ser_stats(&mut bytes, &model.stats);
    ser_tutorial(&mut bytes, &model.tutorial);

    let check_sum = CRC.checksum(&bytes).to_le_bytes();
    bytes.extend_from_slice(&check_sum);
    bytes
}

pub fn deser(mut bytes: &[u8]) -> Option<Model> {
    validate(bytes);
    bytes = &bytes[9..bytes.len() - 4];
    
    let timekeeper = deser_timekeeper(&mut bytes)?;
    let stash = deser_stash(&mut bytes)?;
    let wardrobe = deser_wardrobe(&mut bytes, &stash)?;
    let dungeon_data = deser_dungeon_data(&mut bytes)?;
    let stats = deser_stats(&mut bytes)?;
    let tutorial = deser_tutorial(&mut bytes)?;

    Some(Model {
        timekeeper,
        stash,
        wardrobe,
        dungeon: dungeon_data,
        stats,
        tutorial,
    })
}

fn ser_timekeeper(bytes: &mut Vec<u8>, timekeeper: &Timekeeper) {
    ser_u64(bytes, timekeeper.last_save_wall.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
    ser_u64(bytes, timekeeper.last_save_sim.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
    ser_u64(bytes, timekeeper.game_start.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64);
}
fn deser_timekeeper(bytes: &mut &[u8]) -> Option<Timekeeper> {
    Some(Timekeeper::new (
        SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
        SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
        SystemTime::UNIX_EPOCH + Duration::from_millis(deser_u64(bytes)?),
    ))
}

fn ser_stash(bytes: &mut Vec<u8>, stash: &Stash) -> BTreeMap<usize, u32> {
    let mut items = BTreeMap::new();

    ser_u32(bytes, stash.len() as u32);
    for (i, item) in stash.all().iter().rev().enumerate() {
        ser_item(bytes, item.as_ref(), true);
        if item.tags.any_wardrobe() {
            items.insert(item.id, (i + 1) as u32);
        }
    }
    items
}
fn deser_stash(bytes: &mut &[u8]) -> Option<Stash> {
    let mut stash = Stash::default();
    let len = deser_u32(bytes)?;
    for _ in 0..len {
        stash.add(deser_item(bytes, true)?);
    }
    Some(stash)
}

fn ser_wardrobe(bytes: &mut Vec<u8>, wardrobe: &Wardrobe, items: &BTreeMap<usize, u32>) {
    let ser_slot = |bytes: &mut Vec<u8>, slot: &Weak<Item>| {
        if let Some(item) = slot.upgrade() {
            ser_u32(bytes, items[&item.id]);
        } else {
            ser_u32(bytes, 0);
        }
    };

    ser_u8(bytes, wardrobe.equipped as u8);
    for set in &wardrobe.sets {
        ser_equipment_set(bytes, set, ser_slot);
    }
}
fn deser_wardrobe(bytes: &mut &[u8], stash: &Stash) -> Option<Wardrobe> {
    let deser_slot = |bytes: &mut &[u8]| {
        let id = deser_u32(bytes)? as usize;
        if id == 0 {
            Some(Weak::new())
        } else {
            Some(Rc::downgrade(&stash.find_by_id(id)?))
        }
    };

    let equipped = deser_u8(bytes)? as usize;
    // TODO maybe use https://doc.rust-lang.org/stable/std/array/fn.try_from_fn.html if it becomes stable
    let sets = [
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
        deser_equipment_set(bytes, deser_slot)?,
    ];

    sets.iter().enumerate().for_each(|(i, set)| {
        set.iter().for_each(|item| {
            item.upgrade().map(|item| item.tags.add_wardrobe(i));
        });
    });

    let mut wardrobe = Wardrobe { sets, equipped: (equipped + 1) % 9 };
    wardrobe.set_equipped(equipped); // TODO this sets the equipped flag, prolly can do that a bit nicer
    Some(wardrobe)
}

fn ser_equipment_set(bytes: &mut Vec<u8>, set: &EquipmentSet, ser_slot: impl Fn(&mut Vec<u8>, &ItemRef)) {
    ser_slot(bytes, &set.fighter_equip.weapons[0]);
    ser_slot(bytes, &set.fighter_equip.weapons[1]);
    ser_slot(bytes, &set.fighter_equip.shield);
    ser_slot(bytes, &set.fighter_equip.common.helmet);
    ser_slot(bytes, &set.fighter_equip.common.armor);
    ser_slot(bytes, &set.fighter_equip.common.gloves);
    ser_slot(bytes, &set.fighter_equip.common.rings[0]);
    ser_slot(bytes, &set.fighter_equip.common.rings[1]);
    ser_slot(bytes, &set.fighter_equip.common.rings[2]);

    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);

    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
    ser_u32(bytes, 0);
}
fn deser_equipment_set(bytes: &mut &[u8], mut deser_slot: impl FnMut(&mut &[u8]) -> Option<ItemRef>) -> Option<EquipmentSet> {
    let set = EquipmentSet {
        fighter_equip: FighterEquip {
            weapons: [deser_slot(bytes)?, deser_slot(bytes)?],
            shield: deser_slot(bytes)?,
            common: CommonEquip {
                helmet: deser_slot(bytes)?,
                armor: deser_slot(bytes)?,
                gloves: deser_slot(bytes)?,
                rings: [deser_slot(bytes)?, deser_slot(bytes)?, deser_slot(bytes)?],
            },
        },
    };
    for _ in 0..18 {
        deser_u32(bytes)?;
    }
    Some(set)
}

fn ser_dungeon_data(bytes: &mut Vec<u8>, dungeon_data: &DungeonData) {
    ser_dungeon(bytes, &dungeon_data.cur);
    ser_rewards(bytes, &dungeon_data.rewards);
    ser_u8(bytes, dungeon_data.auto_restart as u8);
}
fn deser_dungeon_data(bytes: &mut &[u8]) -> Option<DungeonData> {
    Some(DungeonData {
        cur: deser_dungeon(bytes)?,
        rewards: deser_rewards(bytes)?,
        auto_restart: deser_u8(bytes)? != 0,
    })
}

fn ser_dungeon(bytes: &mut Vec<u8>, dungeon: &Dungeon) {
    ser_u8(bytes, dungeon.finished as u8);
    if dungeon.finished {
        return;
    }

    fn ser_dungeon_item(bytes: &mut Vec<u8>, item: &Weak<Item>) {
        if let Some(item) = item.upgrade() {
            ser_item(bytes, &item, false);
        } else {
            ser_u8(bytes, 0);
        }
    }

    ser_equipment_set(bytes, &dungeon.starting_equip.equipment_set, ser_dungeon_item);
    ser_u64(bytes, dungeon.tick);
    bytes.extend_from_slice(&dungeon.rng.get_seed());
    ser_u32(bytes, dungeon_checksum(&dungeon.floor))
}
fn deser_dungeon(bytes: &mut &[u8]) -> Option<Dungeon> {
    let finished = deser_u8(bytes)? != 0;
    if finished {
        return Some(Dungeon::dummy());
    }

    let mut items: Vec<Rc<Item>> = Vec::new();
    let deser_dungeon_item = |bytes: &mut &[u8]| {
        if *bytes.first()? == 0 {
            deser_u8(bytes)?;
            return Some(Weak::new());
        }

        static ID_COUNTER: AtomicUsize = AtomicUsize::new(1);

        let mut item = deser_item(bytes, false)?;
        item.id = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        let item = Rc::new(item);
        let weak = Rc::downgrade(&item);
        items.push(item);
        Some(weak)
    };

    let starting_equip = deser_equipment_set(bytes, deser_dungeon_item)?;
    let tick = deser_u64(bytes)?;
    let seed = deser_bytes(bytes)?;

    let mut dungeon = Dungeon::new(&starting_equip, seed);

    for _ in 0..tick {
        dungeon.tick();
    }

    let checksum = deser_u32(bytes)?;
    if checksum != dungeon_checksum(&dungeon.floor) {
        error!("Deserialized Dungeon has diverging checksum after simulating {} ticks", tick);
        return None;
    }

    Some(dungeon)
}

fn dungeon_checksum(level: &Floor) -> u32 {
    let mut checksum = Vec::new();

    ser_u16(&mut checksum, level.depth);
    ser_u32(&mut checksum, level.transition.unwrap_or(0));
    ser_u64(&mut checksum, level.battle.tick);

    for combatant in [&level.battle.fighter, &level.battle.fighter, &level.battle.fighter].into_iter().chain(level.battle.enemies.iter()) {
        ser_f32(&mut checksum, combatant.health);
        ser_f32(&mut checksum, combatant.shield);
        for skill in &combatant.skills {
            ser_u16(&mut checksum, skill.cd);
        }
    }

    CRC.checksum(&checksum)
}

fn ser_rewards(bytes: &mut Vec<u8>, rewards: &BTreeMap<u16, Vec<RewardChest>>) {
    let rewards_len: usize = rewards.values().map(|r| r.len()).sum();
    ser_u32(bytes, rewards_len as u32);
    for chest in rewards.values().flatten() {
        ser_u16(bytes, chest.depth);
        ser_u16(bytes, chest.items.len() as u16);
        for item in &chest.items {
            ser_item(bytes, item, false);
        }
    }
}
fn deser_rewards(bytes: &mut &[u8]) -> Option<BTreeMap<u16, Vec<RewardChest>>> {    
    let mut rewards: BTreeMap<u16, Vec<RewardChest>> = BTreeMap::new();
    let len = deser_u32(bytes)?;
    for _ in 0..len {
        let depth = deser_u16(bytes)?;
        let len = deser_u16(bytes)?;
        let items = (0..len).map(|_| deser_item(bytes, false)).collect::<Option<_>>()?;
        rewards.entry(depth).or_default().push(RewardChest { depth, items });
    }
    Some(rewards)
}

fn ser_stats(bytes: &mut Vec<u8>, stats: &Stats) {
    ser_u32(bytes, stats.runs_finished);
    ser_u32(bytes, stats.items_found);
    
    ser_u32(bytes, stats.forged_upgrade);
    ser_u32(bytes, stats.forged_reroll_target);
    ser_u32(bytes, stats.forged_reroll_random);
    ser_u32(bytes, stats.forged_attune);
    ser_u32(bytes, stats.forged_refine);
    ser_u32(bytes, stats.forged_remove);
    
    ser_u16(bytes, stats.dungeon_deepest_cleared_floor);
}
fn deser_stats(bytes: &mut &[u8]) -> Option<Stats> {
    Some(Stats {
        runs_finished: deser_u32(bytes)?,
        items_found: deser_u32(bytes)?,
        forged_upgrade: deser_u32(bytes)?,
        forged_reroll_target: deser_u32(bytes)?,
        forged_reroll_random: deser_u32(bytes)?,
        forged_attune: deser_u32(bytes)?,
        forged_refine: deser_u32(bytes)?,
        forged_remove: deser_u32(bytes)?,
        dungeon_deepest_cleared_floor: deser_u16(bytes)?,
    })
}

fn ser_tutorial(bytes: &mut Vec<u8>, tutorial: &TutorialPlayer) {
    ser_u32(bytes, tutorial.watched.as_u32());
    match &tutorial.active {
        None => ser_u8(bytes, 0),
        Some(TutorialEnum::Intro(t)) => { ser_u8(bytes, 1); ser_u8(bytes, t.step as u8); },
        Some(TutorialEnum::ForgeIntro(t)) => { ser_u8(bytes, 2); ser_u8(bytes, t.step as u8); },
        Some(TutorialEnum::RerollRandomTutorial(t)) => { ser_u8(bytes, 3); ser_u8(bytes, t.step as u8); },
        Some(TutorialEnum::AttunementTutorial(t)) => { ser_u8(bytes, 4); ser_u8(bytes, t.step as u8); },
        Some(TutorialEnum::RerollTargetTutorial(t)) => { ser_u8(bytes, 5); ser_u8(bytes, t.step as u8); },
    }
}
fn deser_tutorial(bytes: &mut &[u8]) -> Option<TutorialPlayer> {
    let watched = EnumSet::from_u32(deser_u32(bytes)?);
    let tutorial = match deser_u8(bytes)? {
        0 => None,
        1 => Some(TutorialEnum::Intro(Intro{ step: intro::Step::from_repr(deser_u8(bytes)?)? })),
        2 => Some(TutorialEnum::ForgeIntro(ForgeIntro{ step: forge_intro::Step::from_repr(deser_u8(bytes)?)? })),
        3 => Some(TutorialEnum::RerollRandomTutorial(RerollRandomTutorial{ step: reroll_random::Step::from_repr(deser_u8(bytes)?)? })),
        4 => Some(TutorialEnum::AttunementTutorial(AttunementTutorial{ step: tutorials::attunement::Step::from_repr(deser_u8(bytes)?)? })),
        5 => Some(TutorialEnum::RerollTargetTutorial(RerollTargetTutorial{ step: reroll_target::Step::from_repr(deser_u8(bytes)?)? })),
        _ => panic!(),
    };

    Some( TutorialPlayer::new(tutorial, watched) )
}

// --

fn ser_item(bytes: &mut Vec<u8>, item: &Item, with_tags: bool) {
    ser_u8(bytes, item.item_type as u8);
    ser_targeting(bytes, &item.targeting);
    ser_mods(bytes, &item.mods);
    ser_u8(bytes, item.rerolled_mod_idx);
    if with_tags {
        ser_u8(bytes, item.tags.rating() as u8);
    }
}
fn deser_item(bytes: &mut &[u8], with_tags: bool) -> Option<Item> {
    let mut item = Item {
        id: 0,
        item_type: ItemType::from_repr(deser_u8(bytes)?)?,
        targeting: deser_targeting(bytes)?,
        mods: deser_mods(bytes)?,
        rerolled_mod_idx: deser_u8(bytes)?,
        tags: if with_tags {
            ItemTags::from_rating(Rating::from_repr(deser_u8(bytes)?)?)
        } else {
            Default::default()
        },
        attunements: Vec::new(),
    };
    item.recompute_attunements();
    Some(item)
}

fn ser_targeting(bytes: &mut Vec<u8>, targeting: &Option<Targeting>) {
    use Targeting::*;
    match targeting {
        None                                      => ser_u8(bytes, 0),
        Some(First)                               => ser_u8(bytes, 1),
        Some(LowestHealth)                        => ser_u8(bytes, 2),
        Some(LowestResistance(Element::Bleed))    => ser_u8(bytes, 3),
        Some(LowestResistance(Element::Fracture)) => ser_u8(bytes, 4),
        Some(LowestResistance(Element::Madness))  => ser_u8(bytes, 5),
        Some(LowestResistance(Element::Void))     => ser_u8(bytes, 6),
        Some(HighestMaxHealth)                    => ser_u8(bytes, 7),
        Some(HighestDamage)                       => ser_u8(bytes, 8),
        Some(RoundRobin(_))                       => ser_u8(bytes, 9),

        Some(Instant)                             => ser_u8(bytes, 100),
        Some(OnAttack)                            => ser_u8(bytes, 101),
    };
}
fn deser_targeting(bytes: &mut &[u8]) -> Option<Option<Targeting>> {
    use Targeting::*;
    match deser_u8(bytes)? {
        0 => Some(None),
        1 => Some(Some(First)),
        2 => Some(Some(LowestHealth)),
        3 => Some(Some(LowestResistance(Element::Bleed))),
        4 => Some(Some(LowestResistance(Element::Fracture))),
        5 => Some(Some(LowestResistance(Element::Madness))),
        6 => Some(Some(LowestResistance(Element::Void))),
        7 => Some(Some(HighestMaxHealth)),
        8 => Some(Some(HighestDamage)),
        9 => Some(Some(RoundRobin(0))),

        100   => Some(Some(Instant)),
        101   => Some(Some(OnAttack)),
        _ => None
    }
}

fn ser_mods(bytes: &mut Vec<u8>, mods: &Vec<RolledMod>) {
    ser_u8(bytes, mods.len() as u8);
    for item_mod in mods {
        ser_u16(bytes, item_mod.mod_id);
        ser_u16(bytes, item_mod.roll);
    }
}
fn deser_mods(bytes: &mut &[u8]) -> Option<Vec<RolledMod>> {
    let len = deser_u8(bytes)?;
    (0..len).map(|_| 
        Some(RolledMod {
            mod_id: deser_u16(bytes)?,
            roll: deser_u16(bytes)?,
        })
    ).collect()
}

// numbers

fn ser_u8(bytes: &mut Vec<u8>, u: u8) {
    bytes.push(u);
}
fn ser_u16(bytes: &mut Vec<u8>, u: u16) {
    bytes.extend_from_slice(&u.to_le_bytes());
}
fn ser_u32(bytes: &mut Vec<u8>, u: u32) {
    bytes.extend_from_slice(&u.to_le_bytes());
}
fn ser_u64(bytes: &mut Vec<u8>, u: u64) {
    bytes.extend_from_slice(&u.to_le_bytes());
}
fn ser_f32(bytes: &mut Vec<u8>, f: f32) {
    bytes.extend_from_slice(&f.to_le_bytes());
}

fn deser_u8(bytes: &mut &[u8]) -> Option<u8> {
    let (first, rest) = bytes.split_first()?;
    *bytes = rest;
    Some(*first)
}
fn deser_bytes<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (first, rest) = bytes.split_first_chunk::<N>()?;
    *bytes = rest;
    Some(*first)
}
fn deser_u16(bytes: &mut &[u8]) -> Option<u16> {
    Some(u16::from_le_bytes(deser_bytes(bytes)?))
}
fn deser_u32(bytes: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(deser_bytes(bytes)?))
}
fn deser_u64(bytes: &mut &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(deser_bytes(bytes)?))
}
fn _deser_f32(bytes: &mut &[u8]) -> Option<f32> {
    Some(f32::from_le_bytes(deser_bytes(bytes)?))
}
