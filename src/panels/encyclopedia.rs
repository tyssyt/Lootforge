use crate::{prelude::*, widgets::selectable_image::SelectableImage};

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
            .fill(Color32::from_rgb(13, 69, 0))
            .stroke(Stroke::new(2., Color32::from_gray(240)));
        Window::new("Encyclopedia")
            .frame(frame)
            .open(&mut self.open)
            .collapsible(false)
            .resizable(false) // TODO consider making this resizable with a min width
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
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
                        // TODO scrollbox around the page?
                        self.page.show(ui);
                    });
                });
                // SidePanel::left("encyclopedia_index").resizable(false).show_inside(ui, |ui| {
                // });

                // CentralPanel::default().show_inside(ui, |ui| {
                // });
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
        }
    }
}

#[apply(UnitEnum)]
#[derive(Default)]
enum Page {
    #[default]
    GettingStarted,
    DefensiveLayers,

    ItemTypes,
    Skills,
    ModList,

    Health,
    Shield,
    Resistances,
    Buffs,

    Enemies,
    Progression,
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
            DefensiveLayers => todo!(),
            ItemTypes => todo!(),
            Skills => todo!(),
            ModList => todo!(),
            Health => todo!(),
            Shield => todo!(),
            Resistances => todo!(),
            Buffs => todo!(),
            Enemies => todo!(),
            Progression => todo!(),
            Rewards => todo!(),
        }
    }
}

fn getting_started(ui: &mut Ui) {
    ui.label("todo");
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


