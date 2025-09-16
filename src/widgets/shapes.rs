use std::f32::consts::PI;

use crate::prelude::*;

use rand::distr::Uniform;
use rand_chacha::ChaCha12Rng;

use egui::{emath::inverse_lerp, epaint::RectShape};

pub fn circle(center: Pos2, diameter: f32, color: Color32) -> RectShape {
    RectShape::new(
        Rect::from_center_size(center, vec2(diameter, diameter)),
        255,
        color,
        Stroke::NONE,
        StrokeKind::Outside,
    )
    .with_blur_width(diameter * 0.5)
}

pub fn rays(
    seed: [u8; 32],
    screen: Rect,
    amount: usize,
    duration: f32,
    spread_between: RangeInclusive<f32>,
    reverse: bool,
    t: f32,
) -> Vec<Shape> {
    let mut rng = ChaCha12Rng::from_seed(seed);

    let start_uniform =
        Uniform::new(spread_between.start(), spread_between.end() - duration).unwrap();
    let angle_uniform = Uniform::new(0., 2. * PI).unwrap();
    const COLORS: [Color32; 6] = [
        Color32::RED,
        Color32::ORANGE,
        Color32::YELLOW,
        Color32::CYAN,
        Color32::LIGHT_BLUE,
        Color32::LIGHT_GREEN,
    ];

    let mut rays = Vec::new();
    for _ in 0..amount {
        let start = start_uniform.sample(&mut rng);
        let angle = angle_uniform.sample(&mut rng);
        let color = *COLORS.pick(&mut rng);

        let mut progress = inverse_lerp(start..=start + duration, t).unwrap();
        if progress < 0. || progress > 1.0 {
            continue;
        };
        if reverse {
            progress = 1. - progress
        };
        rays.push(ray(screen, angle, color, progress));
    }
    rays
}

pub fn ray(screen: Rect, angle: f32, color: Color32, progress: f32) -> Shape {
    let center = screen.center();
    let vec = Vec2::from(angle.sin_cos());
    let len = screen.size().max_elem() / 2.;

    let max = center + (vec * len);
    let max_extended = center + (vec * len * 1.3);

    let start = max.lerp(center, progress);
    let end = max_extended.lerp(center, progress);

    Shape::LineSegment { points: [start, end], stroke: Stroke { width: 8., color }}
}