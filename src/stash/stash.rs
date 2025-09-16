use crate::{mods::{RolledMod, atk_mod, char_mod}, prelude::*, stash::{filters::ItemFilter, order::{Order, PartialOrder}}};
use std::{collections::HashMap, mem, sync::LazyLock};

use crate::item::{item::Item, item_type::ItemType};

#[apply(UnitEnum)]
#[derive(Hash)]
pub enum FilterSource {
    AllById,
    Stash,
    Forge,
    TutorialCheckForgeIntro,
    TutorialCheckRerollRandom,
    TutorialCheckRerollTarget,
}

#[derive(PartialEq)]
struct FilterCacheKey(u64, Order);

struct CachedFilterResult {
    pub key: FilterCacheKey,
    // TODO maybe refcell so I don't need to pass mut stash for queries
    pub result: Rc<Vec<Rc<Item>>>,
}

#[derive(derive_more::Debug, SmartDefault)]
pub struct Stash {
    items: [ItemTypeStash; 15], // TODO ItemType::COUNT instead of hardcoded 15, but we need to get rid of the gaps first

    #[default(1)]
    next_id: usize,
    #[default(1)]
    max_rank: u8,
    #[debug(skip)]
    cached_filters: RefCell<HashMap<FilterSource, CachedFilterResult>>,
}

impl Stash {
    fn type_stash(&self, item_type: ItemType) -> &ItemTypeStash {
        &self.items[(item_type as usize) -1]
    }
    fn type_stash_mut(&mut self, item_type: ItemType) -> &mut ItemTypeStash {
        &mut self.items[(item_type as usize) -1]
    }

    pub fn invalidate_cache(&mut self) {
        if log_enabled!(log::Level::Debug) && !self.cached_filters.borrow().is_empty() {
            debug!("Invalidating Cache");
        }
        self.cached_filters.borrow_mut().clear();
    }

    pub fn get_cache_entry(&self, source: FilterSource) -> Option<Rc<Vec<Rc<Item>>>> {
        self.cached_filters.borrow().get(&source).map(|r| r.result.clone())
    }

    fn get_next_id(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn len(&self) -> usize {
        self.items.iter().map(|s| s.len()).sum()
    }

    pub fn max_rank(&self) -> u8 {
        self.max_rank
    }

    pub fn add(&mut self, mut item: Item) -> Rc<Item> {
        self.invalidate_cache();
        self.max_rank = item.rank().at_least(self.max_rank);

        item.id = self.get_next_id();
        self.type_stash_mut(item.item_type).add(item)
    }

    pub fn remove(&mut self, item: Rc<Item>) {
        self.invalidate_cache();
        self.type_stash_mut(item.item_type).remove(&item);
        let count = Rc::strong_count(&item);
        if count != 1 {
            panic!("Attempting to delete item {}, but ref count is {}", item.id, count);
        }
    }

    pub fn modify(&mut self, item: Rc<Item>, modify: impl FnOnce(&mut Item)) -> Rc<Item> {
        self.invalidate_cache();

        let (item_type, rank, id) = (item.item_type, item.rank(), item.id);
        mem::drop(item); // invalidate the rc, so that the only remaining one is the stashes

        let item = self.type_stash(item_type).find(rank, id).unwrap();
        let count = Rc::strong_count(&item);
        if count != 1 {
            panic!("Attempting to modify item {}, but count is {}", item.id, count)
        }

        unsafe {            
            // Rc::get_mut_unchecked
            let ptr = Rc::as_ptr(item) as *mut Item;
            let mut_item = &mut *ptr;
            modify(mut_item);
            mut_item.recompute_attunements();
        }
        item.clone()
    }

    pub fn all(&self) -> Rc<Vec<Rc<Item>>> {
        // TODO wish rust was better with static stuff, then we could make ItemFilter::all() static and discard this lock
        static FILTER: LazyLock<ItemFilter> = LazyLock::new(|| ItemFilter::all());
        let order = PartialOrder::Age.into();
        self.filtered_items_cached(FilterSource::AllById, &FILTER, &order)
    }

    pub fn find(&self, item_type: ItemType, rank: u8, item_id: usize) -> Option<Rc<Item>> {
        self.type_stash(item_type)
            .find(rank, item_id)
            .map(|item| item.clone())
    }

    pub fn find_by_id(&self, item_id: usize) -> Option<Rc<Item>> {
        self.items.iter().find_map(|i| i.find_by_id(item_id))
    }

    pub fn filtered_items_cached(&self, source: FilterSource, filter: &ItemFilter, order: &Order) -> Rc<Vec<Rc<Item>>> {

        if let Some(res) = self.cached_filters.borrow().get(&source).filter(|res| res.key.0 == filter.cache_key() && &res.key.1 == order) {
            return res.result.clone();
        }

        let items: Vec<_> = self.filtered_items_uncached(filter)
            .sorted_by(|a, b| order.cmp(a, b))
            .collect();

        let rc = Rc::new(items);
        
        let cache_key = FilterCacheKey(filter.cache_key(), order.clone());
        debug!("Caching {} items for Filter Query: {:?} | {} | {}", rc.len(), source, filter.cache_key(), order);
        self.cached_filters.borrow_mut().insert(source, CachedFilterResult { key: cache_key, result: rc.clone() });
        rc
    }

    pub fn filtered_items_uncached<'a, 'b>(&'a self, filter: &'b ItemFilter) -> impl Iterator<Item=Rc<Item>> + use<'a, 'b> {
        filter.types().iter()
            .map(|t| self.type_stash(t))
            .flat_map(|s| s.find_all_by_rank(filter.ranks().clone()))
            .filter(|item| filter.filter(item))
            .map(|item| item.clone())
    }

    pub fn give_starting_items(&mut self) {
        let start_weapon = Item::new(
            ItemType::Axe,
            vec![RolledMod { mod_id: atk_mod::ADDED_DMG.bleed.id, roll: *atk_mod::ADDED_DMG.bleed.roll_range.start() }],
            None
        );
        self.add(start_weapon);

        let start_armor = Item::new(
            ItemType::Armor,
            vec![RolledMod { mod_id: char_mod::HEALTH.id, roll: *char_mod::HEALTH.roll_range.start() }],
            None
        );
        self.add(start_armor);
        
        // let test = Item::new(
        //     ItemType::Axe,
        //     vec![
        //         RolledMod { mod_id: atk_mod::ADDED_DMG.bleed.id, roll: 10 },
        //         RolledMod { mod_id: atk_mod::DEBUFF_OFF_ST.id, roll: 0 },
        //     ],
        //     None
        // );
        // self.add(test);
    }
}

#[derive(derive_more::Debug, SmartDefault)]
struct ItemTypeStash {
    #[default(HashMap::with_capacity(16))]
    items: HashMap<u8, Vec<Rc<Item>>>,
}

impl ItemTypeStash {
    pub fn len(&self) -> usize {
        self.items.values().map(|i| i.len()).sum()
    }
    pub fn add(&mut self, item: Item) -> Rc<Item> {
        let res = Rc::new(item);
        self.items.entry(res.rank()).or_default().push(res.clone());
        res
    }
    pub fn remove(&mut self, item: &Rc<Item>) {
        self.items.entry(item.rank()).and_modify(|i| {
            i.remove(i.iter().position(|i| i == item).unwrap());
        });
    }
    pub fn find(&self, rank: u8, item_id: usize) -> Option<&Rc<Item>> {
        self.items.get(&rank)
            .and_then(|i| i.iter().find(|item| item.id == item_id))
    }
    pub fn find_by_id(&self, item_id: usize) -> Option<Rc<Item>> {
        self.items.values()
            .flat_map(|i| i.iter())
            .find(|item| item.id == item_id)
            .map(|item| item.clone())
    }
    pub fn find_all_by_rank(&self, ranks: RangeInclusive<u8>) -> impl Iterator<Item=&Rc<Item>> {
        self.items.iter()
            .filter(move |(rank, _)| ranks.contains(rank))
            .flat_map(|(_, i)| i.iter())
    }
}