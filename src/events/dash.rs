use macroquad::prelude::*;

use super::Game;
use crate::draw::{self, Coat};
use crate::input::Input;
use crate::logic::{dash_points, Paw, Sprinter, DASH_METRES};
use crate::{HEIGHT, WIDTH};

const COUNTDOWN: f32 = 3.0;
const TIME_LIMIT: f32 = 20.0;
/// Rival name, coat index offset and finishing time in seconds.
const RIVALS: [(&str, usize, f32); 3] = [("Mittens", 1, 10.2), ("Sir Purrcival", 2, 11.8), ("Beans", 3, 13.6)];

pub struct Dash {
    cat: Sprinter,
    clock: f32,
    stride: f32,
    finished_at: Option<f32>,
    linger: f32,
}

impl Dash {
    pub fn new() -> Self {
        Dash { cat: Sprinter::default(), clock: -COUNTDOWN, stride: 0.0, finished_at: None, linger: 0.0 }
    }

    fn place(&self) -> usize {
        let time = self.finished_at.unwrap_or(TIME_LIMIT);
        1 + RIVALS.iter().filter(|r| r.2 < time).count()
    }
}

impl Game for Dash {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32> {
        self.clock += dt;
        if self.clock < 0.0 {
            return None;
        }
        if let Some(time) = self.finished_at {
            self.linger += dt;
            self.stride += dt * 8.0;
            return (self.linger > 1.2).then(|| dash_points(time));
        }
        if input.left {
            self.cat.step(Paw::Left);
        }
        if input.right {
            self.cat.step(Paw::Right);
        }
        for tap in &input.taps {
            self.cat.step(if tap.x < WIDTH / 2.0 { Paw::Left } else { Paw::Right });
        }
        self.cat.update(dt);
        self.stride += self.cat.speed * dt * 2.2;
        if self.cat.distance >= DASH_METRES || self.clock >= TIME_LIMIT {
            self.finished_at = Some(self.clock.min(TIME_LIMIT));
        }
        None
    }

    fn draw(&self, coat: Coat) {
        draw_rectangle(0.0, 0.0, WIDTH, 150.0, draw::SKY);
        draw_rectangle(0.0, 150.0, WIDTH, HEIGHT - 150.0, draw::TRACK);

        let (start_x, finish_x) = (90.0, 860.0);
        for lane in 0..5 {
            let y = 165.0 + lane as f32 * 90.0;
            draw_line(0.0, y, WIDTH, y, 3.0, draw::CREAM);
        }
        for i in 0..20 {
            let color = if i % 2 == 0 { draw::INK } else { WHITE };
            draw_rectangle(finish_x + 35.0, 165.0 + i as f32 * 18.0, 14.0, 18.0, color);
        }

        let along = |d: f32| start_x + (finish_x - start_x) * (d / DASH_METRES).min(1.0);
        let coat_index = draw::COATS.iter().position(|c| c.name == coat.name).unwrap_or(0);
        let racing = self.clock.max(0.0);
        for (lane, (name, offset, time)) in RIVALS.iter().enumerate() {
            let y = 250.0 + lane as f32 * 90.0;
            let distance = DASH_METRES * racing / time;
            let stride = if distance < DASH_METRES { racing * 18.0 } else { 0.0 };
            let rival = draw::COATS[(coat_index + offset) % draw::COATS.len()];
            draw::cat(along(distance), y, 0.8, rival, stride);
            draw_text(name, 12.0, y - 62.0, 22.0, draw::CREAM);
        }
        draw::cat(along(self.cat.distance), 520.0, 0.95, coat, self.stride);
        draw_text("YOU", 12.0, 462.0, 26.0, WHITE);

        draw_text(&format!("{:.2}s", self.finished_at.unwrap_or(racing)), 24.0, 52.0, 48.0, draw::INK);
        draw_text(&format!("{:.0} / 100 m", self.cat.distance.min(DASH_METRES)), 24.0, 90.0, 30.0, draw::INK);
        draw_rectangle(24.0, 106.0, 300.0, 20.0, draw::CREAM);
        draw_rectangle(24.0, 106.0, 300.0 * (self.cat.speed / 16.0).min(1.0), 20.0, draw::PINK);
        draw_rectangle_lines(24.0, 106.0, 300.0, 20.0, 3.0, draw::INK);

        if self.clock < 0.0 {
            draw::text_centered(&format!("{:.0}", (-self.clock).ceil()), WIDTH / 2.0, 110.0, 110.0, draw::INK);
        } else if self.finished_at.is_some() {
            draw::text_centered("FINISH!", WIDTH / 2.0, 100.0, 80.0, draw::INK);
        } else if self.clock < 1.0 {
            draw::text_centered("GO!", WIDTH / 2.0, 110.0, 110.0, draw::INK);
        }
    }

    fn summary(&self) -> String {
        let place = ["1st", "2nd", "3rd", "4th"][self.place() - 1];
        match self.finished_at {
            Some(t) if t < TIME_LIMIT => format!("{t:.2} seconds, {place} place"),
            _ => "Stopped for a nap before the finish".to_string(),
        }
    }
}
