use crate::{item::item_type::ItemType, prelude::*, widgets::selectable_image::SelectableImage};

#[apply(Default)]
pub struct EncyclopediaWindow {
    open: bool,
    page: Page,
}
impl EncyclopediaWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn show(&mut self, ctx: &Context) {
        let frame = Frame::window(&ctx.style())
            .fill(Color32::from_rgb(4, 4, 14))
            .stroke(Stroke::new(2., Color32::from_gray(240)));
        Window::new("Encyclopedia")
            .frame(frame)
            .open(&mut self.open)
            .collapsible(false)
            .resizable(true)
            .min_size(vec2(555., 400.))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.vertical(|ui| {
                        let mut category = Category::Dungeon;
                        for page in Page::iter() {
                            if page.category() != category {
                                category = page.category();
                                ui.heading(category.title());
                            }

                            if ui.link(page.title()).clicked() {
                                self.page = page;
                            }
                        }
                    });
                    ui.separator(); // TODO change bg stroke color to that of the frame defined above
                    ui.vertical(|ui| {
                        ui.heading(self.page.title());
                        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                            self.page.show(ui);
                        });
                    });
                });
        });
    }
}

#[apply(UnitEnum)]
enum Category {
    Guides,
    Items,
    Stats,
    Dungeon,
}
use Category::*;

impl Category {    
    fn title(&self) -> &'static str {
        match self {
            Guides => "Guides",
            Items => "Items",
            Stats => "Stats",
            Dungeon => "Dungeon",
            // TODO maybe a forge section?
        }
    }
}

#[apply(UnitEnum)]
#[derive(Default)]
enum Page {
    // Guides
    #[default]
    GettingStarted,
    DefensiveLayers,

    // Items
    ItemTypes,
    Skills,
    ModList,

    // Stats
    Health,
    Shield,
    Resistances,
    Buffs,

    // Dungeon
    Enemies,
    Progression, // floors?
    Rewards
}
use Page::*;

impl Page {
    fn category(&self) -> Category {
        match self {
            GettingStarted => Guides,
            DefensiveLayers => Guides,
            ItemTypes => Items,
            Skills => Items,
            ModList => Items,
            Health => Stats,
            Shield => Stats,
            Resistances => Stats,
            Buffs => Stats,
            Enemies => Dungeon,
            Progression => Dungeon,
            Rewards => Dungeon,
        }
    }

    fn title(&self) -> &'static str {
        match self {
            GettingStarted => "Getting Started",
            DefensiveLayers => "Defensive Layers",
            ItemTypes => "Item Types",
            Skills => "Skills",
            ModList => "Mods",
            Health => "Health",
            Shield => "Shield",
            Resistances => "Resistances",
            Buffs => "Buffs",
            Enemies => "Enemies",
            Progression => "Progression",
            Rewards => "Rewards",
        }
    }

    fn show(&self, ui: &mut Ui) {
        match self {
            GettingStarted => getting_started(ui),
            DefensiveLayers => todo(ui),
            ItemTypes => todo(ui),
            Skills => todo(ui),
            ModList => mod_list(ui),
            Health => todo(ui),
            Shield => todo(ui),
            Resistances => todo(ui),
            Buffs => todo(ui),
            Enemies => todo(ui),
            Progression => todo(ui),
            Rewards => todo(ui),
        }
    }
}

fn getting_started(ui: &mut Ui) {
    ui.label("This page will give you an overview of how items work, what stats are useful in the early game and other basics of the game");

    ui.add_space(10.);

    // TODO find a h2 style I like, and do it in a way I can use it everywhere
    ui.heading(RichText::new("Attacks & offensive modifiers").size(20.));
    section(ui, |ui| {
        ui.horizontal(|ui| {
            ItemType::Sword.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Every weapon gives the explorer an attack skill. Modifiers on weapons only apply to that weapons attacks. Other items grant their stats to all attacks.");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Axe.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("The Axe is a one handed weapon that attacks an enemy every 2s. The sword is a two handed weapon that does aoe damage (hits every enemy) every 3 seconds.");
                ui.label("In the early game, 2 axes usually outperform a sword");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Gloves.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Weapons & gloves will be the main slots that give offensive stats");
                ui.label("In the early game, damage vastly outperforms resistance penetration. Enemies get more resistance per dungeon level, so penetration gets more important the further you get. Later on, you will get the ability to match the penetration to the damage type of your attacks.");
            });
        });
    });

    

    // TODO find a h2 style I like, and do it in a way I can use it everywhere
    ui.heading(RichText::new("Attacks & offensive modifiers").size(20.));
    section(ui, |ui| {
        ui.horizontal(|ui| {
            ItemType::Sword.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Every weapon gives the explorer an attack skill. Modifiers on weapons only apply to that weapons attacks. Other items grant their stats to all attacks.");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Axe.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("The Axe is a one handed weapon that attacks an enemy every 2s. The sword is a two handed weapon that does aoe damage (hits every enemy) every 3 seconds.");
                ui.label("In the early game, 2 axes usually outperform a sword");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Gloves.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Weapons & gloves will be the main slots that give offensive stats");
                ui.label("In the early game, damage vastly outperforms resistance penetration. Enemies get more resistance per dungeon level, so penetration gets more important the further you get. Later on, you will get the ability to match the penetration to the damage type of your attacks.");
            });
        });
    });

    // TODO find a h2 style I like, and do it in a way I can use it everywhere
    ui.heading(RichText::new("Attacks & offensive modifiers").size(20.));
    section(ui, |ui| {
        ui.horizontal(|ui| {
            ItemType::Sword.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Every weapon gives the explorer an attack skill. Modifiers on weapons only apply to that weapons attacks. Other items grant their stats to all attacks.");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Axe.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("The Axe is a one handed weapon that attacks an enemy every 2s. The sword is a two handed weapon that does aoe damage (hits every enemy) every 3 seconds.");
                ui.label("In the early game, 2 axes usually outperform a sword");
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ItemType::Gloves.image().fit_to_exact_size(Vec2::splat(32.)).ui(ui);
            ui.vertical(|ui| {
                ui.label("Weapons & gloves will be the main slots that give offensive stats");
                ui.label("In the early game, damage vastly outperforms resistance penetration. Enemies get more resistance per dungeon level, so penetration gets more important the further you get. Later on, you will get the ability to match the penetration to the damage type of your attacks.");
            });
        });
    });

    // a rough overview, which stats are nice
    // also for rings and targeting


    // each weapon (and the shield) slot is connected to the ring slot underneeath. Rings change the targeting. You usually want to try to have similar targeting for your weapons. 2 handed weapons are aoe, so they are not affected by rings.

    // Defense
    // helm grants a defensive skill with a cooldown of x seconds, that trigger when you get hit.
    // health always good
    // armor has some great early game mods, like 1234 health or start each combat with shield
    // shield > healing until you have perma shield up, then diversify
    // res always nice
    // see defensive layers for more

    // levels ending in 5 increase the max rank of items you can find. 
    // levels ending in 0 increase the amount of items in the chest.
    // chests contain 1 guarenteed high rank item, the rest is random.
    // see dungeon for more
}

fn mod_list(ui: &mut Ui) {
    for item_type in ItemType::iter() {
        ui.horizontal(|ui| {
            item_type.image().ui(ui);
            ui.heading(format!("{:?}", item_type));
        });
        section(ui, |ui| {
            item_type.roll_table().mods()
        });
    }
}

fn todo(ui: &mut Ui) {
    ui.label("This page is still under construction. Please come back later");
}

fn section<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    Frame::new()
        .inner_margin(8)
        .outer_margin(Margin { left: 12, right: 12, top: 4, bottom:12 })
        .fill(Color32::from_rgb(30, 46, 73))
        .corner_radius(5.)
        .show(ui, add_contents)
}

// I think I want some kind of "building blocks"
// like some kind of boxes I can wrap around i.e. formulas
// I should prolly "concept out" some of the pages and then look what tools/blocks would be cool
// like I certainly need some kind of sections, with maybe headers, maybe some graphics, blocks for tips, quuotes, math. Links to other pages, a slightly gray section with less important additonal info

// keep in mind that for now, it just needs to be there and better then nothing, don't go too crazy on perfection

// maybe prototype in word or obsidian?


// Pages for:

// categories

// Guides
    // the beginning
    // defensive layers

// Items
    // items with skills vs without
    // attacks
    // targeting / aoe
    // defensivew
    // mod list

// Stats
    // Health & Healing
    // Shield
    // Resistances & Penetration
    // Buffs

// dungeon
    // enemy types
    // progression
    // enemy mods
    // rewards


