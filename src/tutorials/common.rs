use crate::prelude::*;

pub fn show_dialog<R>(ctx: &Context, title: impl Into<WidgetText>, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
    let frame = Frame::window(&ctx.style())
        .fill(Color32::from_rgb(5, 0, 60))
        .stroke(Stroke::new(2., Color32::from_gray(240)));

    Window::new(title.into().color(Color32::WHITE))
        .frame(frame)
        .resizable(false)
        .min_width(450.)
        .max_width(450.)
        .default_pos(Align2::CENTER_CENTER.align_size_within_rect(vec2(450., 450.), ctx.screen_rect()).left_top())
        .show(ctx, add_contents).unwrap()
}

pub fn dialog_text(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    ui.label(text.into().color(Color32::from_gray(210)))
}
pub fn dialog_action(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    ui.label(text.into().color(Color32::from_gray(240)))
}
pub fn dialog_button(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    ui.vertical_centered(|ui| ui.button(text.into())).inner
}

