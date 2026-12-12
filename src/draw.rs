//! Cats and other shared drawing. The cats are pixel art from `assets/`,
//! everything else is built from simple shapes.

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
    /// Position in `COATS`, which picks the sprites.
    id: usize,
}

pub const COATS: [Coat; 4] = [
    Coat { name: "Marmalade", id: 0 },
    Coat { name: "Smokey", id: 1 },
    Coat { name: "Void", id: 2 },
    Coat { name: "Biscuit", id: 3 },
];

/// Size of one frame in art pixels.
const FRAME: Vec2 = Vec2::new(96.0, 60.0);
/// Game units per art pixel at size 1.
const PIXEL: f32 = 1.5;

/// Each coat's run sheet (standing, then three running poses), head icon and
/// swatting and jumping sheets.
const ART: [[&[u8]; 4]; 4] = [
    [
        include_bytes!("../assets/marmalade.png"),
        include_bytes!("../assets/marmalade_head.png"),
        include_bytes!("../assets/marmalade_swat.png"),
        include_bytes!("../assets/marmalade_jump.png"),
    ],
    [
        include_bytes!("../assets/smokey.png"),
        include_bytes!("../assets/smokey_head.png"),
        include_bytes!("../assets/smokey_swat.png"),
        include_bytes!("../assets/smokey_jump.png"),
    ],
    [
        include_bytes!("../assets/void.png"),
        include_bytes!("../assets/void_head.png"),
        include_bytes!("../assets/void_swat.png"),
        include_bytes!("../assets/void_jump.png"),
    ],
    [
        include_bytes!("../assets/biscuit.png"),
        include_bytes!("../assets/biscuit_head.png"),
        include_bytes!("../assets/biscuit_swat.png"),
        include_bytes!("../assets/biscuit_jump.png"),
    ],
];

fn texture(png: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Nearest);
    texture
}

thread_local! {
    // Loaded on first use, once the window exists.
    static SPRITES: [[Texture2D; 4]; 4] = ART.map(|coat| coat.map(texture));
}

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
/// `stride` steps through the run cycle; zero means standing still.
pub fn cat(x: f32, y: f32, size: f32, coat: Coat, stride: f32) {
    // Running frames in order. The standing pose doubles as the last step.
    const RUN: [usize; 4] = [1, 2, 3, 0];
    let frame = if stride.abs() < 0.5 {
        0
    } else {
        RUN[(stride / std::f32::consts::FRAC_PI_2).floor().rem_euclid(4.0) as usize]
    };
    let size = FRAME * PIXEL * size;
    SPRITES.with(|sprites| {
        let params = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(frame as f32 * FRAME.x, 0.0, FRAME.x, FRAME.y)),
            ..Default::default()
        };
        draw_texture_ex(&sprites[coat.id][0], x - size.x / 2.0, y - size.y, WHITE, params);
    });
}

/// Just the face, centred on `(x, y)`.
pub fn head(x: f32, y: f32, s: f32, coat: Coat) {
    SPRITES.with(|sprites| {
        let texture = &sprites[coat.id][1];
        let size = texture.size() * PIXEL * s;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, x - size.x / 2.0, y - size.y / 2.0, WHITE, params);
    });
}

/// Size of one swatting frame in art pixels.
const SWAT_FRAME: Vec2 = Vec2::new(73.0, 67.0);

#[derive(Clone, Copy)]
pub enum Paw {
    Resting,
    Raised,
    Striking,
}

/// A sitting cat facing right. `(x, y)` is the bottom left corner of the sprite.
pub fn swatter(x: f32, y: f32, scale: f32, coat: Coat, paw: Paw) {
    let size = SWAT_FRAME * scale;
    SPRITES.with(|sprites| {
        let params = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(paw as u8 as f32 * SWAT_FRAME.x, 0.0, SWAT_FRAME.x, SWAT_FRAME.y)),
            ..Default::default()
        };
        draw_texture_ex(&sprites[coat.id][2], x, y - size.y, WHITE, params);
    });
}

/// Size of one jumping frame in art pixels.
const JUMP_FRAME: Vec2 = Vec2::new(97.0, 86.0);

#[derive(Clone, Copy)]
pub enum Leap {
    Crouch,
    Takeoff,
    Flight,
}

/// A pouncing cat facing right. `(x, y)` is the ground point under its middle.
pub fn jumper(x: f32, y: f32, coat: Coat, pose: Leap) {
    let size = JUMP_FRAME * PIXEL;
    SPRITES.with(|sprites| {
        let params = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(pose as u8 as f32 * JUMP_FRAME.x, 0.0, JUMP_FRAME.x, JUMP_FRAME.y)),
            ..Default::default()
        };
        draw_texture_ex(&sprites[coat.id][3], x - size.x / 2.0, y - size.y, WHITE, params);
    });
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
