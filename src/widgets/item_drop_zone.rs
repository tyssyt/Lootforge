use crate::item::item_type::ItemType;
use crate::prelude::*;

use crate::{item::item::Item, stash::stash::Stash};

pub struct DndItemPayload {
    item_type: ItemType,
    rank: u8,
    id: usize,
}

impl From<&Item> for DndItemPayload {
    fn from(item: &Item) -> Self {
        Self { item_type: item.item_type, rank: item.rank(), id: item.id }
    }
}

// copied & modified from egui::Ui
pub fn item_drop_zone<R>(
    ui: &mut Ui,
    stash: &Stash,
    accepts: impl FnOnce(&Item) -> bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (InnerResponse<R>, Option<Rc<Item>>) {
    let is_anything_being_dragged = DragAndDrop::has_any_payload(ui.ctx());

    let dnd_payload = DragAndDrop::payload::<DndItemPayload>(ui.ctx())
        .and_then(|p| stash.find(p.item_type, p.rank, p.id))
        .filter(|id| accepts(id.as_ref()));

    let mut frame = Frame::new().inner_margin(5).begin(ui);
    let inner = add_contents(&mut frame.content_ui);
    let response = frame.allocate_space(ui);

    let style = if is_anything_being_dragged && dnd_payload.is_some() {
        ui.visuals().widgets.active
    } else {
        ui.visuals().widgets.inactive
    };

    let mut fill = style.bg_fill;
    let mut stroke = style.bg_stroke;

    if is_anything_being_dragged && dnd_payload.is_none() {
        // When dragging something else, show that it can't be dropped here:
        fill = ui.visuals().gray_out(fill);
        stroke.color = ui.visuals().gray_out(stroke.color);
    }

    frame.frame.fill = fill;
    frame.frame.stroke = stroke;

    frame.paint(ui);

    let payload = response
        .dnd_release_payload::<DndItemPayload>()
        .and_then(|_| dnd_payload);

    (InnerResponse::new(inner, response), payload)
}
