use macroquad::prelude::*;
use macroquad::rand::gen_range;

use super::Game;
use crate::draw::{self, Coat};
use crate::input::Input;
use crate::logic::red_dot_points;
use crate::{HEIGHT, WIDTH};

const DURATION: f32 = 20.0;

pub struct RedDot {
    time: f32,
    dot: Vec2,
    hop_in: f32,
    cat: Vec2,
    target: Vec2,
    catches: u32,
    caught_flash: f32,
}

impl RedDot {
    pub fn new() -> Self {
        let start = vec2(WIDTH / 2.0, 380.0);
        RedDot {
            time: 0.0,
            dot: vec2(700.0, 240.0),
            hop_in: 1.4,
            cat: start,
            target: start,
            catches: 0,
            caught_flash: 0.0,
        }
    }

    fn progress(&self) -> f32 {
        (self.time / DURATION).min(1.0)
    }

    fn radius(&self) -> f32 {
        24.0 - 10.0 * self.progress()
    }

    fn hop(&mut self) {
        let old = self.dot;
        // Move far enough that the player has to aim again.
        for _ in 0..10 {
            self.dot = vec2(gen_range(60.0, WIDTH - 60.0), gen_range(170.0, HEIGHT - 50.0));
            if self.dot.distance(old) > 220.0 {
                break;
            }
        }
        self.hop_in = 1.4 - 0.6 * self.progress();
    }
}

impl Game for RedDot {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32> {
        self.time += dt;
        self.hop_in -= dt;
        self.caught_flash -= dt;
        for &tap in &input.taps {
            self.target = tap;
            // A little forgiveness for fingers.
            if tap.distance(self.dot) <= self.radius() + 22.0 {
                self.catches += 1;
                self.caught_flash = 0.3;
                self.hop();
            }
        }
        if self.hop_in <= 0.0 {
            self.hop();
        }
        self.cat += (self.target - self.cat) * (dt * 14.0).min(1.0);
        (self.time >= DURATION).then(|| red_dot_points(self.catches))
    }

    fn draw(&self, coat: Coat) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.93, 0.85, 0.72, 1.0));
        for i in 0..10 {
            draw_line(0.0, i as f32 * 60.0, WIDTH, i as f32 * 60.0, 3.0, Color::new(0.82, 0.71, 0.55, 1.0));
        }
        let moving = self.target.distance(self.cat);
        draw::cat(self.cat.x - 30.0, self.cat.y + 50.0, 1.0, coat, if moving > 4.0 { self.time * 25.0 } else { 0.0 });

        let glow = 1.0 + (self.time * 12.0).sin() * 0.15;
        draw_circle(self.dot.x, self.dot.y, self.radius() * 1.8 * glow, Color::new(1.0, 0.1, 0.1, 0.25));
        draw_circle(self.dot.x, self.dot.y, self.radius(), RED);
        draw_circle(self.dot.x - 4.0, self.dot.y - 4.0, self.radius() * 0.25, WHITE);

        draw_text(&format!("Catches {}", self.catches), 24.0, 50.0, 40.0, draw::INK);
        let left = (DURATION - self.time).max(0.0);
        draw_text(&format!("{left:.1}s"), WIDTH - 140.0, 50.0, 40.0, draw::INK);
        if self.caught_flash > 0.0 {
            draw::text_centered("GOTCHA!", WIDTH / 2.0, 90.0, 60.0, draw::INK);
        }
    }

    fn summary(&self) -> String {
        format!("Caught the dot {} times", self.catches)
    }
}
