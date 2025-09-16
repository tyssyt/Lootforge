use std::f32::consts::PI;

use crate::prelude::*;

use crate::panels::forge::tabs::Tab;
use crate::item::item::Item;
use crate::tutorials::visibility::{Visibility};
use crate::widgets::item_list::item_list;
use crate::widgets::shapes;

use egui::emath::inverse_lerp;
use web_time::SystemTime;

#[derive(Debug)]
pub struct ForgeAnimation {
    pub tab: Tab,
    start: SystemTime,
    item_rects: Vec<Rect>,
    forge_rect: Rect,
    seed: [u8; 32],
}

impl ForgeAnimation {
    pub fn new(tab: Tab, item_rects: Vec<Rect>, forge_rect: Rect) -> Self {
        Self {
            tab,
            start: SystemTime::now(),
            item_rects,
            forge_rect,
            seed: rand::rng().random(),
        }
    }

    pub fn show(&self, ctx: &Context, items: Vec<Rc<Item>>, visibility: &Visibility) -> (bool, bool) {
        if items.len() != 1 && items.len() != self.item_rects.len() {
            warn!("We got here {}", items.len());
            return (true, false);
        }

        let mut ui = Ui::new(
            ctx.clone(),
            "ForgeAnimation".into(),
            UiBuilder::new().layer_id(LayerId::new(Order::Foreground, "ForgeAnimationLayer".into())),
        );

        let mat_count = self.item_rects.len()-1;
        let mat_move_dur = (MOVE_DUR - MAT_DELAY) + (MAT_DELAY * (mat_count as f32));
        
        let elapsed = self.start.elapsed().unwrap().as_secs_f32();

        if elapsed <= MOVE_DUR {
            self.move_base(&mut ui, &items[0], inverse_lerp(0.0..=MOVE_DUR, elapsed).unwrap(), visibility)
        } else if elapsed <= MOVE_DUR+mat_move_dur {
            self.move_mats(&mut ui, &items, elapsed-MOVE_DUR, visibility)
        } else if elapsed <= MOVE_DUR+mat_move_dur+SMACK_DUR {
            self.smack(&mut ui, &items[0], inverse_lerp(MOVE_DUR+mat_move_dur..=MOVE_DUR+mat_move_dur+SMACK_DUR, elapsed).unwrap(), visibility);
        } else if elapsed <= MOVE_DUR+mat_move_dur+SMACK_DUR+EXPLODE_DUR {
            self.explode(&mut ui, &items[0], inverse_lerp(MOVE_DUR+mat_move_dur+SMACK_DUR..=MOVE_DUR+mat_move_dur+SMACK_DUR+EXPLODE_DUR, elapsed).unwrap(), visibility);
        } else if elapsed <= MOVE_DUR+mat_move_dur+SMACK_DUR+EXPLODE_DUR+MOVE_DUR {
            self.move_back(&mut ui, &items[0], inverse_lerp(MOVE_DUR+mat_move_dur+SMACK_DUR+EXPLODE_DUR..=MOVE_DUR+mat_move_dur+SMACK_DUR+EXPLODE_DUR+MOVE_DUR, elapsed).unwrap(), visibility);
        } else {
            if self.tab.is_upgrade() {
                let finished = item_list("Forged Item", "Continue", ctx, &[items[0].as_ref()], visibility);
                return (finished, true)
            }
            return (true, true);
        }
        
        ctx.request_repaint();
        (false, elapsed > MOVE_DUR+mat_move_dur+SMACK_DUR)
    }

    fn move_base(&self, ui: &mut Ui, base: &Item, t: f32, visibility: &Visibility) {
        self.move_to_forge(ui, base, self.item_rects[0], t, visibility);
    }
    fn move_mats(&self, ui: &mut Ui, items: &[Rc<Item>], elapsed: f32, visibility: &Visibility) {
        items[0].show(&mut ui.new_child(UiBuilder::new().max_rect(self.forge_rect)), visibility);

        for (i, (mat, pos)) in items[1..].iter().zip(self.item_rects[1..].iter()).enumerate() {
            let start = (i as f32) * MAT_DELAY;
            let t = inverse_lerp(start..=start+MOVE_DUR, elapsed).unwrap();
            if 0. <= t && t <= 1. {
                self.move_to_forge(ui, mat, *pos, t, visibility);
            }
        }
    }

    fn move_to_forge(&self, ui: &mut Ui, item: &Item, pos: Rect, t: f32, visibility: &Visibility) {
        let pos = pos.lerp_towards(&self.forge_rect, easing::quadratic_in_out(t));
        item.show(&mut ui.new_child(UiBuilder::new().max_rect(pos)), visibility);
    }

    fn smack(&self, ui: &mut Ui, base: &Item, t: f32, visibility: &Visibility) {
        base.show(&mut ui.new_child(UiBuilder::new().max_rect(self.forge_rect)), visibility);

        let angle = lerp(-0.2*PI..=0.5*PI, easing::linear(t));
        ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(self.forge_rect.center() - vec2(50., 40.), Vec2::splat(64.)))).add(
            Image::new(include_image!("../../../assets/icons/hammer-drop.png")).fit_to_exact_size(vec2(64., 64.)).rotate(angle, vec2(0.71, 1.0))
        );
    }

    fn explode(&self, ui: &mut Ui, base: &Item, t: f32, visibility: &Visibility) {
        base.show(&mut ui.new_child(UiBuilder::new().max_rect(self.forge_rect)), visibility);

        let origin = self.forge_rect.center();

        let full_size = ui.max_rect().size().min_elem() * 4.0;
        let size = lerp(20.0..=full_size, t);
        ui.painter().add(shapes::circle(origin, size, Color32::YELLOW.gamma_multiply(0.8)));

        let rays_rect = Rect::from_center_size(origin, 1.5*ui.max_rect().size());
        ui.painter().extend(shapes::rays(self.seed, rays_rect, 50, 0.5, 0.0..=1.0, true, t));
    }

    fn move_back(&self, ui: &mut Ui, base: &Item, t: f32, visibility: &Visibility) {
        let target = if self.tab.is_upgrade() {
            Rect::from_center_size(ui.max_rect().center(), Vec2::splat(32.))
        } else {
            self.item_rects[0]
        };
        let pos = self.forge_rect.lerp_towards(&target, easing::quadratic_in_out(t));
        base.show(&mut ui.new_child(UiBuilder::new().max_rect(pos)), visibility);

        let origin = self.forge_rect.center();
        let full_size = ui.max_rect().size().min_elem() * 4.0;
        ui.painter().add(shapes::circle(origin, full_size, Color32::YELLOW.gamma_multiply(lerp(0.8..=0.0, easing::quadratic_in_out(t)))));
    }
}

const MOVE_DUR: f32 = 0.4;
const MAT_DELAY: f32 = 0.15;
const SMACK_DUR: f32 = 0.25;
const EXPLODE_DUR: f32 = 0.8;