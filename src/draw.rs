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
    pub id: usize,
    /// Position in `HATS` and `COLLARS`.
    pub hat: usize,
    pub collar: usize,
}


pub const COATS: [Coat; 4] = [
    Coat { name: "Marmalade", id: 0, hat: 0, collar: 0 },
    Coat { name: "Smokey", id: 1, hat: 0, collar: 0 },
    Coat { name: "Void", id: 2, hat: 0, collar: 0 },
    Coat { name: "Biscuit", id: 3, hat: 0, collar: 0 },
];

pub const HATS: [&str; 5] = ["No hat", "Crown", "Party hat", "Cap", "Flower"];
pub const COLLARS: [&str; 4] = ["No collar", "Red", "Blue", "Green"];

/// Hats drawn in art pixels: `k` outline, `y` gold, `r` red, `b` blue, `w` white,
/// `p` pink. The bottom row sits on top of the head.
const HAT_ART: [&[&str]; 4] = [
    &[
        "k....k....k",
        "kk..kyk..kk",
        "kyk.kyk.kyk",
        "kyykyyykyyk",
        "kyyyyryyyyk",
        "kyyyyyyyyyk",
        "kkkkkkkkkkk",
    ],
    &[
        ".....ww.....",
        ".....kk.....",
        "....kbbk....",
        "....kbbk....",
        "...kyyyyk...",
        "...kbbbbk...",
        "..kbbbbbbk..",
        "..kyyyyyyk..",
        ".kbbbbbbbbk.",
        ".kkkkkkkkkk.",
    ],
    &[
        "...kkkkk.......",
        "..krrrrrk......",
        ".krrrwrrrk.....",
        "krrrrrrrrrk....",
        "krrrrrrrrrkkkkk",
        "kkkkkkkkkkrrrrk",
    ],
    &[
        "..kk.kk..",
        ".kppkppk.",
        ".kpppppk.",
        "..kpypk..",
        ".kpppppk.",
        ".kppkppk.",
        "..kk.kk..",
    ],
];

/// Draws the hat and collar over a sprite whose top left is at `origin`, with
/// `px` game units per art pixel. `eyes` is the point between the cat's eyes in
/// the frame, `turn` how far the middle of the head is from there.
fn dress(coat: Coat, origin: Vec2, px: f32, frame_width: f32, eyes: Vec2, turn: f32, flip: bool) {
    let block = |x: f32, y: f32, w: f32, h: f32, color: Color| {
        let x = if flip { frame_width - x - w } else { x };
        draw_rectangle(origin.x + x * px, origin.y + y * px, w * px, h * px, color);
    };
    let head = eyes.x + turn;
    if coat.collar > 0 {
        let color = [RED, Color::new(0.25, 0.45, 0.85, 1.0), Color::new(0.20, 0.62, 0.35, 1.0)][coat.collar - 1];
        let y = eyes.y + 12.0;
        block(head - 8.0, y - 0.5, 16.0, 4.0, INK);
        block(head - 7.0, y + 0.5, 14.0, 2.0, color);
        block(head - 2.0, y + 2.0, 4.0, 4.0, INK);
        block(head - 1.0, y + 3.0, 2.0, 2.0, GOLD);
    }
    if coat.hat > 0 {
        let art = HAT_ART[coat.hat - 1];
        let width = art[0].len() as f32;
        // The flower sits by one ear, the hats in the middle.
        let left = (head - width / 2.0 + if coat.hat == 4 { -8.0 } else { 0.0 }).round();
        let top = eyes.y.round() - 9.0 - art.len() as f32 + if coat.hat == 4 { 3.0 } else { 0.0 };
        for (row, line) in art.iter().enumerate() {
            for (col, c) in line.chars().enumerate() {
                let color = match c {
                    'k' => INK,
                    'y' => GOLD,
                    'r' => RED,
                    'b' => BLUE,
                    'w' => WHITE,
                    'p' => PINK,
                    _ => continue,
                };
                block(left + col as f32, top + row as f32, 1.0, 1.0, color);
            }
        }
    }
}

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
    let px = size.x / FRAME.x;
    dress(coat, vec2(x - size.x / 2.0, y - size.y), px, FRAME.x, vec2(87.0, 18.5), -4.0, false);
}

/// Just the face, centred on `(x, y)`.
pub fn head(x: f32, y: f32, s: f32, coat: Coat) {
    SPRITES.with(|sprites| {
        let texture = &sprites[coat.id][1];
        let size = texture.size() * PIXEL * s;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, x - size.x / 2.0, y - size.y / 2.0, WHITE, params);
        let bare = Coat { collar: 0, ..coat };
        dress(bare, vec2(x, y) - size / 2.0, PIXEL * s, texture.width(), vec2(21.0, 16.5), -4.0, false);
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
    dress(coat, vec2(x, y - size.y), scale, SWAT_FRAME.x, vec2(45.0, 16.5), -0.5, false);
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
pub fn jumper(x: f32, y: f32, size: f32, coat: Coat, pose: Leap, flip: bool) {
    let scale = size;
    let size = JUMP_FRAME * PIXEL * scale;
    SPRITES.with(|sprites| {
        let params = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(pose as u8 as f32 * JUMP_FRAME.x, 0.0, JUMP_FRAME.x, JUMP_FRAME.y)),
            flip_x: flip,
            ..Default::default()
        };
        draw_texture_ex(&sprites[coat.id][3], x - size.x / 2.0, y - size.y, WHITE, params);
    });
    let eyes = [vec2(82.0, 46.5), vec2(68.0, 16.0), vec2(79.0, 31.5)][pose as usize];
    dress(coat, vec2(x - size.x / 2.0, y - size.y), PIXEL * scale, JUMP_FRAME.x, eyes, -4.0, flip);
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
