use macroquad::prelude::*;

use super::Game;
use crate::draw::{self, Coat, Leap};
use crate::input::Input;
use crate::logic::{ping_pong, pounce_distance, pounce_points, POUNCE_BEST_METRES};
use crate::{HEIGHT, WIDTH};

const JUMPS: usize = 3;
const AIR_TIME: f32 = 1.0;
const LANDED_PAUSE: f32 = 1.4;
const TAKEOFF_X: f32 = 170.0;
const PIXELS_PER_METRE: f32 = 115.0;
const GROUND: f32 = 420.0;

#[derive(Clone, Copy)]
enum Phase {
    Power,
    Angle { power: f32 },
    Air { angle: f32, metres: f32 },
    Landed { metres: f32 },
}

pub struct Pounce {
    phase: Phase,
    time: f32,
    jumps: Vec<f32>,
}

impl Pounce {
    pub fn new() -> Self {
        Pounce { phase: Phase::Power, time: 0.0, jumps: Vec::new() }
    }

    fn best(&self) -> f32 {
        self.jumps.iter().copied().fold(0.0, f32::max)
    }

    fn power_now(&self) -> f32 {
        ping_pong(self.time, 1.4)
    }

    fn angle_now(&self) -> f32 {
        10.0 + 70.0 * ping_pong(self.time, 1.6)
    }

    fn next(&mut self, phase: Phase) {
        self.phase = phase;
        self.time = 0.0;
    }
}

impl Game for Pounce {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32> {
        self.time += dt;
        match self.phase {
            Phase::Power if input.pressed() => {
                let power = self.power_now();
                self.next(Phase::Angle { power });
            }
            Phase::Angle { power } if input.pressed() => {
                let angle = self.angle_now();
                self.next(Phase::Air { angle, metres: pounce_distance(power, angle) });
            }
            Phase::Air { metres, .. } if self.time >= AIR_TIME => {
                self.jumps.push(metres);
                self.next(Phase::Landed { metres });
            }
            Phase::Landed { .. } if self.time >= LANDED_PAUSE => {
                if self.jumps.len() == JUMPS {
                    return Some(pounce_points(self.best()));
                }
                self.next(Phase::Power);
            }
            _ => {}
        }
        None
    }

    fn draw(&self, coat: Coat) {
        draw_rectangle(0.0, 0.0, WIDTH, GROUND, draw::SKY);
        draw_rectangle(0.0, GROUND, WIDTH, HEIGHT - GROUND, draw::GRASS);
        draw_rectangle(TAKEOFF_X, GROUND, POUNCE_BEST_METRES * PIXELS_PER_METRE + 60.0, 36.0, Color::new(0.93, 0.82, 0.55, 1.0));
        draw_rectangle(TAKEOFF_X - 6.0, GROUND, 6.0, 36.0, WHITE);
        for m in 1..=POUNCE_BEST_METRES as u32 {
            let x = TAKEOFF_X + m as f32 * PIXELS_PER_METRE;
            draw_line(x, GROUND + 36.0, x, GROUND + 48.0, 3.0, draw::INK);
            draw::text_centered(&format!("{m}m"), x, GROUND + 72.0, 26.0, draw::INK);
        }
        if self.best() > 0.0 {
            let x = TAKEOFF_X + self.best() * PIXELS_PER_METRE;
            draw_line(x, GROUND - 30.0, x, GROUND + 36.0, 4.0, draw::PINK);
            draw::text_centered("best", x, GROUND - 38.0, 22.0, draw::INK);
        }

        let (mut x, mut y, mut pose) = (TAKEOFF_X, GROUND, Leap::Crouch);
        match self.phase {
            Phase::Power => x += (self.time * 20.0).sin() * 3.0,
            Phase::Angle { .. } => {
                let angle = self.angle_now().to_radians();
                let from = vec2(TAKEOFF_X + 80.0, GROUND - 60.0);
                let to = from + vec2(angle.cos(), -angle.sin()) * 110.0;
                draw_line(from.x, from.y, to.x, to.y, 6.0, draw::INK);
                draw_circle(to.x, to.y, 9.0, draw::PINK);
                draw_text(&format!("{:.0} deg", self.angle_now()), to.x + 16.0, to.y, 30.0, draw::INK);
            }
            Phase::Air { angle, metres } => {
                let t = (self.time / AIR_TIME).min(1.0);
                let height = metres * PIXELS_PER_METRE * angle.to_radians().tan() / 4.0;
                x += metres * PIXELS_PER_METRE * t;
                y -= 4.0 * height.min(300.0) * t * (1.0 - t);
                // Rear up, stretch out, then gather for the landing.
                pose = match t {
                    t if t < 0.2 => Leap::Takeoff,
                    t if t < 0.85 => Leap::Flight,
                    _ => Leap::Crouch,
                };
            }
            Phase::Landed { metres } => {
                x += metres * PIXELS_PER_METRE;
                draw::text_centered(&format!("{metres:.2} m!"), WIDTH / 2.0, 170.0, 70.0, draw::INK);
            }
        }
        draw::jumper(x, y, 1.0, coat, pose, false);

        let jump = match self.phase {
            Phase::Landed { .. } => self.jumps.len(),
            _ => self.jumps.len() + 1,
        };
        draw_text(&format!("Jump {jump} of {JUMPS}"), 24.0, 50.0, 40.0, draw::INK);
        draw_text(&format!("Best {:.2} m", self.best()), 24.0, 84.0, 30.0, draw::INK);

        let power = match self.phase {
            Phase::Power => Some(self.power_now()),
            Phase::Angle { power } => Some(power),
            _ => None,
        };
        if let Some(power) = power {
            draw_rectangle(330.0, 40.0, 300.0, 34.0, draw::CREAM);
            draw_rectangle(330.0, 40.0, 300.0 * power, 34.0, draw::PINK);
            draw_rectangle_lines(330.0, 40.0, 300.0, 34.0, 4.0, draw::INK);
            let hint = if matches!(self.phase, Phase::Power) { "Lock your POWER" } else { "Lock your ANGLE" };
            draw::text_centered(hint, 480.0, 110.0, 32.0, draw::INK);
        }
    }

    fn summary(&self) -> String {
        format!("Best jump {:.2} metres", self.best())
    }
}
