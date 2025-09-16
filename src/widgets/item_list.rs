use crate::prelude::*;

use crate::item::item::Item;
use crate::tutorials::visibility::Visibility;

pub fn item_list<'a>(title: &str, button_text: &str, ctx: &Context, items: &[&Item], visibility: &Visibility) -> bool {
    let mut close = false;
    Window::new(title)
        .title_bar(false)
        .auto_sized()
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(Frame::window(&ctx.style()).fill(Color32::from_gray(48)))
        .show(ctx, |ui|
    {
        ScrollArea::vertical()
            .max_height(ctx.screen_rect().height() * 0.66)
            .max_width(0.)
            .show(ui, |ui|
        {
            for item in items {
                ui.horizontal_top(|ui| {
                    ui.add_space(5.);
                    item.show(ui, visibility);
                    ui.add_space(2.);
                    ui.vertical(|ui| {
                        item.targeting.as_ref().map(|t| ui.horizontal(|ui| t.tooltip(ui)));
                        for modifier in &item.mods {
                            ui.horizontal(|ui| modifier.show_tooltip(ui));
                        }
                    });
                });
                ui.separator();
            }
            ui.vertical_centered(|ui| {
                if ui.add(Button::new(button_text).fill(Color32::from_gray(14))).clicked() {
                    close = true;
                }
            });
        });
    });
    return close;
}