use macroquad::prelude::*;
use macroquad::rand::gen_range;

use super::Game;
use crate::draw::{self, Coat};
use crate::input::Input;
use crate::logic::swipe_quality;
use crate::{HEIGHT, WIDTH};

const ITEMS: usize = 20;
const FISHBOWLS: usize = 4;
const PAW_X: f32 = 250.0;
const TABLE: f32 = 360.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Mug,
    Vase,
    Fishbowl,
}

struct Item {
    kind: Kind,
    x: f32,
    speed: f32,
    /// Set once swatted: velocity and height while flying off the table.
    fall: Option<(f32, f32, f32)>,
}

pub struct Swipe {
    queue: Vec<Kind>,
    items: Vec<Item>,
    spawned: usize,
    wait: f32,
    paw: f32,
    score: f32,
    swatted: u32,
    fish_hit: u32,
    message: (&'static str, f32),
}

impl Swipe {
    pub fn new() -> Self {
        let mut queue: Vec<Kind> = (0..ITEMS - FISHBOWLS)
            .map(|i| if i % 2 == 0 { Kind::Mug } else { Kind::Vase })
            .collect();
        for _ in 0..FISHBOWLS {
            // Never first, so the player sees something to hit before anything to avoid.
            let at = gen_range(1, queue.len() + 1);
            queue.insert(at, Kind::Fishbowl);
        }
        Swipe {
            queue,
            items: Vec::new(),
            spawned: 0,
            wait: 0.8,
            paw: 0.0,
            score: 0.0,
            swatted: 0,
            fish_hit: 0,
            message: ("", 0.0),
        }
    }

    fn points(&self) -> u32 {
        let each = 1000.0 / (ITEMS - FISHBOWLS) as f32;
        (self.score * each).round().clamp(0.0, 1000.0) as u32
    }

    fn swat(&mut self) {
        self.paw = 0.22;
        let target = self
            .items
            .iter_mut()
            .filter(|i| i.fall.is_none() && swipe_quality(i.x - PAW_X).is_some())
            .min_by(|a, b| (a.x - PAW_X).abs().total_cmp(&(b.x - PAW_X).abs()));
        let Some(item) = target else {
            self.message = ("Whiff!", 0.6);
            return;
        };
        let quality = swipe_quality(item.x - PAW_X).unwrap_or(0.0);
        item.fall = Some((gen_range(-260.0, -120.0), -320.0, TABLE));
        if item.kind == Kind::Fishbowl {
            self.score -= 2.0;
            self.fish_hit += 1;
            self.message = ("NOT THE FISH!", 0.9);
        } else {
            self.score += quality;
            self.swatted += 1;
            self.message = (if quality >= 1.0 { "PURRFECT!" } else { "Nice" }, 0.6);
        }
    }
}

impl Game for Swipe {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32> {
        self.wait -= dt;
        if self.wait <= 0.0 && self.spawned < ITEMS {
            let progress = self.spawned as f32 / ITEMS as f32;
            self.items.push(Item {
                kind: self.queue[self.spawned],
                x: WIDTH + 40.0,
                speed: 300.0 + 260.0 * progress + gen_range(-30.0, 30.0),
                fall: None,
            });
            self.spawned += 1;
            self.wait = gen_range(0.65, 1.15) - 0.2 * progress;
        }
        self.paw = (self.paw - dt).max(0.0);
        self.message.1 -= dt;
        if input.pressed() && self.paw <= 0.05 {
            self.swat();
        }
        for item in &mut self.items {
            match &mut item.fall {
                Some((vx, vy, y)) => {
                    *vy += 1200.0 * dt;
                    item.x += *vx * dt;
                    *y += *vy * dt;
                }
                None => item.x -= item.speed * dt,
            }
        }
        self.items.retain(|i| i.x > -60.0 && i.fall.is_none_or(|f| f.2 < HEIGHT + 80.0));
        (self.spawned == ITEMS && self.items.is_empty()).then(|| self.points())
    }

    fn draw(&self, coat: Coat) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.80, 0.74, 0.90, 1.0));
        draw_rectangle(0.0, 470.0, WIDTH, 70.0, Color::new(0.45, 0.35, 0.50, 1.0));
        // The cat sits behind the table, so draw its body first.
        draw_ellipse(PAW_X - 135.0, TABLE - 48.0, 58.0, 70.0, 0.0, coat.fur);
        draw_rectangle(60.0, TABLE, WIDTH, 26.0, draw::WOOD);
        for x in [110.0, 880.0] {
            draw_rectangle(x, TABLE + 26.0, 30.0, 100.0, draw::WOOD);
        }
        draw_rectangle(PAW_X - 70.0, TABLE - 6.0, 140.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.5));
        draw_rectangle(PAW_X - 30.0, TABLE - 6.0, 60.0, 6.0, draw::PINK);

        for item in &self.items {
            let y = item.fall.map_or(TABLE, |f| f.2);
            draw_item(item.kind, item.x, y);
        }

        // The cat peeks over the table from behind and swats downwards.
        draw::head(PAW_X - 135.0, TABLE - 125.0, 2.2, coat);
        let reach = if self.paw > 0.0 { 1.0 } else { 0.0 };
        let paw = vec2(PAW_X - 50.0 + 50.0 * reach, TABLE - 70.0 + 36.0 * reach);
        draw_line(PAW_X - 115.0, TABLE - 62.0, paw.x, paw.y, 26.0, coat.fur);
        draw_circle(paw.x, paw.y, 19.0, coat.fur);
        for dx in [-9.0, 0.0, 9.0] {
            draw_circle(paw.x + dx, paw.y + 9.0, 4.0, draw::PINK);
        }

        draw_text(&format!("Score {}", self.points()), 24.0, 50.0, 40.0, draw::INK);
        draw_text(&format!("{} left", ITEMS - self.spawned), 24.0, 84.0, 30.0, draw::INK);
        if self.message.1 > 0.0 {
            draw::text_centered(self.message.0, 560.0, 140.0, 64.0, draw::INK);
        }
    }

    fn summary(&self) -> String {
        format!("{} things on the floor, {} fish upset", self.swatted, self.fish_hit)
    }
}

fn draw_item(kind: Kind, x: f32, y: f32) {
    match kind {
        Kind::Mug => {
            draw_circle_lines(x + 22.0, y - 26.0, 13.0, 7.0, draw::TRACK);
            draw_rectangle(x - 22.0, y - 50.0, 44.0, 50.0, draw::TRACK);
            draw_ellipse(x, y - 50.0, 22.0, 6.0, 0.0, draw::INK);
        }
        Kind::Vase => {
            let blue = Color::new(0.25, 0.45, 0.75, 1.0);
            draw_circle(x, y - 26.0, 26.0, blue);
            draw_rectangle(x - 10.0, y - 68.0, 20.0, 30.0, blue);
            draw_circle(x, y - 80.0, 11.0, draw::PINK);
            draw_circle(x, y - 80.0, 4.0, GOLD);
        }
        Kind::Fishbowl => {
            draw_circle(x, y - 34.0, 34.0, Color::new(0.45, 0.80, 0.95, 0.85));
            draw_circle_lines(x, y - 34.0, 34.0, 4.0, WHITE);
            draw_ellipse(x - 2.0, y - 30.0, 14.0, 8.0, 0.0, ORANGE);
            draw_triangle(vec2(x + 8.0, y - 30.0), vec2(x + 24.0, y - 40.0), vec2(x + 24.0, y - 20.0), ORANGE);
            draw_circle(x - 9.0, y - 32.0, 2.0, draw::INK);
        }
    }
}
