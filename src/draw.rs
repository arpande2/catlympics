//! Cats and other shared drawing, all built from simple shapes.

use macroquad::prelude::*;

use crate::logic::Medal;

pub const INK: Color = Color::new(0.16, 0.13, 0.22, 1.0);
pub const CREAM: Color = Color::new(0.99, 0.95, 0.87, 1.0);
pub const PINK: Color = Color::new(0.96, 0.56, 0.62, 1.0);
pub const SKY: Color = Color::new(0.69, 0.85, 0.95, 1.0);
pub const GRASS: Color = Color::new(0.51, 0.73, 0.42, 1.0);
pub const TRACK: Color = Color::new(0.82, 0.42, 0.33, 1.0);
pub const WOOD: Color = Color::new(0.60, 0.40, 0.25, 1.0);

#[derive(Clone, Copy)]
pub struct Coat {
    pub name: &'static str,
    pub fur: Color,
    pub marks: Color,
}

pub const COATS: [Coat; 4] = [
    Coat { name: "Marmalade", fur: Color::new(0.95, 0.60, 0.22, 1.0), marks: Color::new(0.75, 0.38, 0.10, 1.0) },
    Coat { name: "Smokey", fur: Color::new(0.55, 0.57, 0.63, 1.0), marks: Color::new(0.35, 0.37, 0.43, 1.0) },
    Coat { name: "Void", fur: Color::new(0.17, 0.15, 0.20, 1.0), marks: Color::new(0.32, 0.29, 0.38, 1.0) },
    Coat { name: "Biscuit", fur: Color::new(0.93, 0.83, 0.65, 1.0), marks: Color::new(0.55, 0.37, 0.25, 1.0) },
];

pub fn text_centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, x - width / 2.0, y, size, color);
}

pub fn button(rect: Rect, label: &str, hover: Vec2) {
    let lift = if rect.contains(hover) { 3.0 } else { 0.0 };
    draw_rectangle(rect.x, rect.y + 4.0, rect.w, rect.h, INK);
    draw_rectangle(rect.x, rect.y - lift, rect.w, rect.h, CREAM);
    draw_rectangle_lines(rect.x, rect.y - lift, rect.w, rect.h, 4.0, INK);
    text_centered(label, rect.x + rect.w / 2.0, rect.y - lift + rect.h / 2.0 + 9.0, 30.0, INK);
}

/// A side-on cat facing right. `(x, y)` is the ground point under its middle.
/// `stride` animates the legs and tail.
pub fn cat(x: f32, y: f32, size: f32, coat: Coat, stride: f32) {
    let s = size;
    let swing = stride.sin() * 9.0 * s;

    // Tail: a curve made of overlapping dots.
    for i in 0..14 {
        let t = i as f32 / 13.0;
        let tx = x - 32.0 * s - 26.0 * s * t;
        let ty = y - 34.0 * s - 40.0 * s * t * t + (stride * 0.7).sin() * 6.0 * s * t;
        draw_circle(tx, ty, 6.0 * s, if i > 10 { coat.marks } else { coat.fur });
    }
    // Legs, far pair first.
    for (base, dir, color) in [(-18.0, -1.0, coat.marks), (24.0, 1.0, coat.marks), (-26.0, 1.0, coat.fur), (16.0, -1.0, coat.fur)] {
        let foot = x + base * s + swing * dir;
        draw_line(x + base * s, y - 28.0 * s, foot, y - 3.0 * s, 10.0 * s, color);
        draw_circle(foot + 2.0 * s, y - 4.0 * s, 5.5 * s, color);
    }
    draw_ellipse(x, y - 34.0 * s, 38.0 * s, 20.0 * s, 0.0, coat.fur);
    for i in 0..3 {
        let sx = x - 16.0 * s + i as f32 * 13.0 * s;
        draw_line(sx, y - 53.0 * s, sx + 4.0 * s, y - 40.0 * s, 5.0 * s, coat.marks);
    }
    head(x + 36.0 * s, y - 52.0 * s, s, coat);
}

pub fn head(x: f32, y: f32, s: f32, coat: Coat) {
    for side in [-1.0, 1.0] {
        draw_triangle(
            vec2(x + side * 19.0 * s, y - 3.0 * s),
            vec2(x + side * 17.0 * s, y - 30.0 * s),
            vec2(x + side * 3.0 * s, y - 16.0 * s),
            coat.fur,
        );
        draw_triangle(
            vec2(x + side * 15.0 * s, y - 10.0 * s),
            vec2(x + side * 15.0 * s, y - 24.0 * s),
            vec2(x + side * 7.0 * s, y - 16.0 * s),
            PINK,
        );
    }
    draw_circle(x, y, 20.0 * s, coat.fur);
    for side in [-1.0, 1.0] {
        draw_circle(x + side * 8.0 * s, y - 3.0 * s, 5.0 * s, Color::new(0.80, 0.93, 0.35, 1.0));
        draw_ellipse(x + side * 8.0 * s, y - 3.0 * s, 1.8 * s, 4.2 * s, 0.0, INK);
        for dy in [4.0, 9.0] {
            draw_line(x + side * 9.0 * s, y + 7.0 * s, x + side * 30.0 * s, y + dy * s, 1.2 * s, INK);
        }
    }
    draw_circle(x, y + 5.0 * s, 2.6 * s, PINK);
}

pub fn medal(x: f32, y: f32, radius: f32, medal: Medal) {
    let color = match medal {
        Medal::Gold => Color::new(0.98, 0.79, 0.20, 1.0),
        Medal::Silver => Color::new(0.78, 0.80, 0.85, 1.0),
        Medal::Bronze => Color::new(0.79, 0.52, 0.29, 1.0),
        Medal::None => Color::new(0.5, 0.5, 0.5, 0.25),
    };
    if medal != Medal::None {
        draw_line(x - radius * 0.7, y - radius * 1.8, x, y, radius * 0.45, PINK);
        draw_line(x + radius * 0.7, y - radius * 1.8, x, y, radius * 0.45, PINK);
    }
    draw_circle(x, y, radius, color);
    draw_circle_lines(x, y, radius * 0.7, radius * 0.1, Color::new(0.0, 0.0, 0.0, 0.25));
}
