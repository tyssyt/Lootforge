use egui_double_slider::DoubleSlider;

use crate::item::item_type::ItemType;
use crate::item::tags::Rating;
use crate::mods::{roll_tables, ModType};
use crate::prelude::*;
use crate::stash::filters::ItemFilter;
use crate::stash::order::{Order, PartialOrder};
use crate::stash::stash::{FilterSource, Stash};
use crate::tutorials::visibility::Visibility;
use crate::widgets::item_drop_zone::DndItemPayload;
use crate::widgets::selectable_image::SelectableImage;

#[apply(Default)]
pub struct LootPanel {
    order: Order,
    filter: ItemFilter,
    #[default(true)]
    rank_at_max: bool,
    search_text: String,
    #[default(roll_tables::ALL_MODS.values().map(|m| *m).collect())]
    shown_mods: Vec<&'static ModType>,
}
impl LootPanel {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        stash: &mut Stash,
        filter_override: Option<(FilterSource, &ItemFilter)>,
        visibility: &Visibility,
    ) {
        ui.heading("Loot");
        if visibility.loot_filter {
            self.show_filters(stash.max_rank(), ui);
            ui.separator();
            self.show_order(ui);
        }
        ui.separator();
        self.show_items(ui, stash, filter_override, visibility);
    }

    fn show_filters(&mut self, max_rank: u8, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Filters:"));
            self.show_type_filter(ui);
            ui.add_space(3.0);
            self.show_rating_filter(ui);
            ui.add_space(3.0);
            self.show_rank_filter(max_rank, ui);
            ui.add_space(3.0);
            self.show_mod_filter(ui);
        });

        if ui.button("Reset All").clicked() {
            self.filter.clear();
        }
    }

    fn show_type_filter(&mut self, ui: &mut Ui) {
        ui.menu_button("Type", |ui| {
            ui.set_max_width(3.0 * 85.0);
            ui.horizontal_wrapped(|ui| {
                for item_type in ItemType::iter() {
                    let resp = ui.add(SelectableImage::new(
                        self.filter.has_type(item_type),
                        item_type.image(),
                    ));
                    if resp.clicked() {
                        self.filter.toggle_type(item_type);
                        self.update_shown_mods();
                    }
                }
            });
        });
    }

    fn show_rating_filter(&mut self, ui: &mut Ui) {
        ui.menu_button("Rating", |ui| {
            for rating in Rating::iter() {
                if rating_button(ui, rating, self.filter.has_rating(rating)) {
                    self.filter.toggle_rating(rating);
                }
            }
        });
    }

    fn show_rank_filter(&mut self, max_rank: u8, ui: &mut Ui) {
        let (mut lower, mut upper) = self.filter.ranks().into_inner();
        if self.rank_at_max && upper != max_rank {
            upper = max_rank;
        }

        ui.menu_button("Rank", |ui| {
            ui.vertical_centered(|ui| {
                ui.label(format!("Rank: {}-{}", lower, upper));
            });
            if ui
                .add(
                    DoubleSlider::new(&mut lower, &mut upper, 1..=max_rank)
                        .width(300.0)
                        .separation_distance(0),
                )
                .changed()
            {
                self.rank_at_max = upper == max_rank;
                self.filter.set_ranks(lower..=upper);
            }
        });
    }

    fn show_mod_filter(&mut self, ui: &mut Ui) {
        ui.menu_button("Mods", |ui| {
            self.mod_search_bar(ui);
            ui.separator();
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);

            ScrollArea::vertical().show(ui, |ui| {
                for item_mod in self.shown_mods.iter() {
                    ui.horizontal(|ui| {
                        let mut job = (item_mod.tooltip)(item_mod, *item_mod.roll_range.end());
                        // job.replace_placeholder_color(ui.visuals().text_color());
                        job.prepend(&format!("{}          ", item_mod.prefix_name), None);
                        // instead, prepend with button text color and set button text color to text color

                        let mut checked = self.filter.has_mod(item_mod.id, 1);                        
                        let response = ui.checkbox(&mut checked, job);

                        if response.clicked() {
                            if checked {
                                self.filter.add_mod(item_mod.id, 1);
                            } else {
                                self.filter.remove_mod(item_mod.id);
                            }
                        }
                    });
                }
            });
        });
    }

    fn show_order(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Order by: ");
            self.parial_order_selection(ui, 0, Vec::new());
        });
    }

    fn parial_order_selection(&mut self, ui: &mut Ui, i: usize, mut used: Vec<PartialOrder>) {
        ui.menu_button(self.order.get(i).to_string(), |ui| {
            for ord in [
                PartialOrder::Age,
                PartialOrder::Type,
                PartialOrder::Rating,
                PartialOrder::Rank,
            ]
            .into_iter()
            .filter(|ord| !used.contains(ord))
            {
                if ui.button(ord.to_string()).clicked() {
                    self.order.set(i, ord);
                }
            }
            ui.menu_button("Mod Roll", |ui| {
                self.mod_search_bar(ui);
                ui.separator();

                ScrollArea::vertical().show(ui, |ui| {
                    for mod_type in self
                        .shown_mods
                        .iter()
                        .filter(|m| m.has_roll() && !used.contains(&PartialOrder::ModRoll(m)))
                    {
                        let mut job = (mod_type.tooltip)(mod_type, *mod_type.roll_range.end());
                        job.replace_placeholder_color(ui.visuals().text_color());
                        job.prepend(&format!("{}          ", mod_type.prefix_name), None);

                        if Button::new(job).truncate().ui(ui).clicked() {
                            self.order.set(i, PartialOrder::ModRoll(mod_type));
                        }
                    }
                });
            });
        });

        if !self.order.get(i).is_age() {
            used.push(self.order.get(i).clone());
            ui.weak(">");
            self.parial_order_selection(ui, i + 1, used);
        }
    }

    fn mod_search_bar(&mut self, ui: &mut Ui) {
        let resp = ui.add(TextEdit::singleline(&mut self.search_text).hint_text("search"));
        if resp.changed() {
            self.update_shown_mods();
        }
    }

    fn update_shown_mods(&mut self) {
        let mods = self
            .filter
            .types()
            .iter()
            .flat_map(|t| t.roll_table().mods())
            .sorted_by_key(|m| m.id)
            .dedup_by(|&a, &b| ptr::eq(a, b));

        if self.search_text.is_empty() {
            self.shown_mods = mods.collect();
        } else {
            self.shown_mods = mods
                .filter(|m|
                    m.prefix_name.contains(&self.search_text) ||
                    ((m.tooltip)(m, *m.roll_range.end()).text.contains(&self.search_text))
                ).collect()
        }
    }

    fn show_items(
        &mut self,
        ui: &mut Ui,
        stash: &mut Stash,
        filter_override: Option<(FilterSource, &ItemFilter)>,
        visibility: &Visibility,
    ) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let items = match filter_override {
                    Some((source, filter)) => {
                        stash.filtered_items_cached(source, filter, &self.order)
                    }
                    None => {
                        stash.filtered_items_cached(FilterSource::Stash, &self.filter, &self.order)
                    }
                };

                for item in items.iter() {
                    // without this surrounding ui the elements will not wrap around to a new line
                    // TODO with every update of egui, check if this is still necessary
                    ui.allocate_ui(vec2(64., 64.), |ui| {
                        let item_id = Id::new(("dnd_item", item.id));
                        let response = ui
                            .dnd_drag_source(item_id, DndItemPayload::from(item.as_ref()), |ui| {
                                item.show(ui, visibility);
                            })
                            .response;

                        if visibility.loot_filter {
                            response.context_menu(|ui| {
                                ui.label("Mark item as");
                                ui.separator();

                                for rating in Rating::iter() {
                                    if rating_button(ui, rating, false) {
                                        item.tags.set_rating(rating, stash);
                                        ui.close_menu();
                                    }
                                }
                            });
                        }

                        response.on_hover_ui(|ui| item.tooltip(ui, visibility));
                    });
                }
            });
        });
    }
}

fn rating_button(ui: &mut Ui, rating: Rating, selected: bool) -> bool {
    let text: &'static str = rating.into();
    if let Some(image) = rating.image() {
        ui.add(Button::image_and_text(image, text).selected(selected))
            .clicked()
    } else {
        ui.add(Button::new(text).selected(selected)).clicked()
    }
}
