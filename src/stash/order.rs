use std::cmp::Ordering;
use std::fmt::Display;

use crate::item::item::Item;
use crate::mods::ModType;
use crate::prelude::*;

#[apply(Default)]
#[derive(PartialEq)]
pub struct Order {
    #[default(vec![PartialOrder::Type, PartialOrder::Rank, PartialOrder::Rating, PartialOrder::Age])]
    partials: Vec<PartialOrder>,
}
impl Order {
    pub fn get(&self, i: usize) -> &PartialOrder {
        &self.partials[i]
    }
    pub fn set(&mut self, i: usize, partial: PartialOrder) {
        if partial.is_age() {
            self.partials.truncate(i+1);
        } else if i == self.partials.len()-1 {
            self.partials.push(PartialOrder::Age);
        }

        self.partials[i] = partial;
    }

    pub fn cmp(&self, a: &Item, b: &Item) -> Ordering {
        for ord in self.partials.iter() {
            let r = ord.cmp(a, b);
            if r != Ordering::Equal {
                return r;
            }
        }
        Ordering::Equal
    }
}

#[apply(Enum)]
#[derive(Default, PartialEq)]
pub enum PartialOrder {
    #[default]
    Age,
    Type,
    Rating,
    Rank,
    ModRoll(&'static ModType),
}
impl PartialOrder {
    pub fn cmp(&self, a: &Item, b: &Item) -> Ordering {
        match self {
            PartialOrder::Age => b.id.cmp(&a.id),
            PartialOrder::Type => a.item_type.cmp(&b.item_type),
            PartialOrder::Rating => a.tags.rating().cmp(&b.tags.rating()),
            PartialOrder::Rank => b.rank().cmp(&a.rank()),
            PartialOrder::ModRoll(t) => b
                .find_mod(t.id)
                .map(|m| m.roll)
                .sum::<u16>()
                .cmp(&a.find_mod(t.id).map(|m| m.roll).sum::<u16>()),
        }
    }
}

impl Display for Order {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Order [{}]", self.partials.iter().format(", "))
    }
}

impl Display for PartialOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PartialOrder::Age => write!(f, "Age"),
            PartialOrder::Type => write!(f, "Type"),
            PartialOrder::Rating => write!(f, "Rating"),
            PartialOrder::Rank => write!(f, "Rank"),
            PartialOrder::ModRoll(m) => write!(f, "{} roll", m.prefix_name),
        }
    }
}

impl From<PartialOrder> for Order {
    fn from(value: PartialOrder) -> Self {
        if value.is_age() {
            Self { partials: vec![value] }
        } else {
            Self { partials: vec![value, PartialOrder::Age] }
        }
    }
}
