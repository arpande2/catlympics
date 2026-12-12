use macroquad::prelude::*;
use macroquad::rand::gen_range;

use super::Game;
use crate::draw::{self, Coat, Leap, Paw};
use crate::input::Input;
use crate::logic::{penalty_points, ping_pong, shoot, Column, Shot, COLUMNS};
use crate::{HEIGHT, WIDTH};

const ROUNDS: usize = 5;
const FLIGHT: f32 = 0.6;
/// The paw stays raised this long before it strikes the ball.
const WIND_UP: f32 = 0.18;
const PAUSE: f32 = 1.3;
/// Seconds to choose a dive.
const DIVE_WINDOW: f32 = 1.6;
/// How often the rival's eyes give the shot away.
const HONEST: f32 = 0.75;

const MIDDLE: f32 = WIDTH / 2.0;
const HALF_GOAL: f32 = 240.0;
const GOAL_LINE: f32 = 390.0;
const GOAL_HEIGHT: f32 = 240.0;
const SPOT: Vec2 = Vec2::new(MIDDLE, 480.0);

#[derive(Clone, Copy)]
enum Phase {
    AimAcross,
    AimUp { x: f32 },
    /// The ball is on its way to your shot.
    Shooting { x: f32, height: f32, keeper: Column, result: Shot },
    /// The rival is lining up and you pick where to dive.
    Guarding { aim: Column, looks: Column },
    /// The ball is on its way to your goal.
    Diving { aim: Column, height: f32, dive: Column },
}

pub struct Penalty {
    phase: Phase,
    time: f32,
    /// One entry per kick: whether it went in.
    mine: Vec<bool>,
    theirs: Vec<bool>,
}

fn any_column() -> Column {
    COLUMNS[gen_range(0, 3)]
}

fn name(column: Column) -> &'static str {
    match column {
        Column::Left => "LEFT",
        Column::Middle => "MIDDLE",
        Column::Right => "RIGHT",
    }
}

fn side(column: Column) -> f32 {
    match column {
        Column::Left => -1.0,
        Column::Middle => 0.0,
        Column::Right => 1.0,
    }
}

/// Where a shot lands on screen; `x` is -1..1 between the posts.
fn in_goal(x: f32, height: f32) -> Vec2 {
    vec2(MIDDLE + x * HALF_GOAL, GOAL_LINE - height * GOAL_HEIGHT)
}

fn guard() -> Phase {
    let aim = any_column();
    let looks = if gen_range(0.0, 1.0) < HONEST {
        aim
    } else {
        COLUMNS[(aim as usize + gen_range(1, 3)) % 3]
    };
    Phase::Guarding { aim, looks }
}

impl Penalty {
    pub fn new() -> Self {
        Penalty { phase: Phase::AimAcross, time: 0.0, mine: Vec::new(), theirs: Vec::new() }
    }

    fn next(&mut self, phase: Phase) {
        self.phase = phase;
        self.time = 0.0;
    }

    fn goals(&self) -> usize {
        self.mine.iter().filter(|&&g| g).count()
    }

    fn conceded(&self) -> usize {
        self.theirs.iter().filter(|&&g| g).count()
    }

    fn saves(&self) -> usize {
        self.theirs.len() - self.conceded()
    }

    fn across(&self) -> f32 {
        ping_pong(self.time, 1.8) * 2.4 - 1.2
    }

    fn up(&self) -> f32 {
        ping_pong(self.time, 1.3) * 1.2
    }
}

impl Game for Penalty {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32> {
        self.time += dt;
        match self.phase {
            Phase::AimAcross if input.pressed() => {
                let x = self.across();
                self.next(Phase::AimUp { x });
            }
            Phase::AimUp { x } if input.pressed() => {
                let height = self.up();
                let keeper = any_column();
                let result = shoot(x, height, keeper);
                self.next(Phase::Shooting { x, height, keeper, result });
            }
            Phase::Shooting { result, .. } if self.time >= WIND_UP + FLIGHT + PAUSE => {
                self.mine.push(result == Shot::Goal);
                self.next(guard());
            }
            Phase::Guarding { aim, .. } => {
                let tapped = input.taps.first().map(|t| COLUMNS[((t.x / WIDTH * 3.0) as usize).min(2)]);
                let keyed = if input.left {
                    Some(Column::Left)
                } else if input.right {
                    Some(Column::Right)
                } else {
                    input.action.then_some(Column::Middle)
                };
                // The first moment is ignored so a late press from the shot doesn't count.
                let choice = keyed.or(tapped).filter(|_| self.time > 0.25);
                if choice.is_some() || self.time >= DIVE_WINDOW {
                    let height = gen_range(0.15, 0.7);
                    self.next(Phase::Diving { aim, height, dive: choice.unwrap_or(Column::Middle) });
                }
            }
            Phase::Diving { aim, dive, .. } if self.time >= WIND_UP + FLIGHT + PAUSE => {
                self.theirs.push(aim != dive);
                if self.theirs.len() == ROUNDS {
                    return Some(penalty_points(self.goals(), self.saves()));
                }
                self.next(Phase::AimAcross);
            }
            _ => {}
        }
        None
    }

    fn draw(&self, coat: Coat) {
        let rival = draw::COATS[(coat.id + 1) % draw::COATS.len()];
        let defending = matches!(self.phase, Phase::Guarding { .. } | Phase::Diving { .. });
        let (keeper, shooter) = if defending { (coat, rival) } else { (rival, coat) };
        let flight = ((self.time - WIND_UP) / FLIGHT).clamp(0.0, 1.0);

        draw_scene();

        // The keeper.
        let dive = match self.phase {
            Phase::Shooting { keeper, .. } => Some(keeper),
            Phase::Diving { dive, .. } => Some(dive),
            _ => None,
        };
        match dive {
            Some(column) if column != Column::Middle => {
                let x = MIDDLE + side(column) * 160.0 * flight;
                let y = GOAL_LINE - 30.0 * flight;
                draw::jumper(x, y, 1.3, keeper, Leap::Flight, column == Column::Left);
            }
            _ => {
                let paw = if dive.is_some() { Paw::Raised } else { Paw::Resting };
                draw::swatter(MIDDLE - 95.0, GOAL_LINE, 2.6, keeper, paw);
            }
        }

        // The kicker sits beside the ball and swats it.
        let kicking = matches!(self.phase, Phase::Shooting { .. } | Phase::Diving { .. });
        let paw = if !kicking {
            Paw::Resting
        } else if self.time < WIND_UP {
            Paw::Raised
        } else {
            Paw::Striking
        };
        // Placed so the outstretched paw meets the ball.
        draw::swatter(SPOT.x - 164.0, 516.0, 2.0, shooter, paw);

        // The ball.
        let target = match self.phase {
            Phase::Shooting { x, height, keeper, result } => {
                // A saved ball stops at the keeper.
                Some(if result == Shot::Saved { in_goal(side(keeper) * 0.6, height.min(0.6)) } else { in_goal(x, height) })
            }
            Phase::Diving { aim, height, .. } => Some(in_goal(side(aim) * 0.65, height)),
            _ => None,
        };
        match target {
            Some(to) => yarn(SPOT.lerp(to, flight), 24.0 - 8.0 * flight),
            None => yarn(SPOT, 24.0),
        }

        match self.phase {
            Phase::AimAcross => {
                let at = in_goal(self.across(), 0.0);
                draw_line(at.x, GOAL_LINE - GOAL_HEIGHT - 30.0, at.x, GOAL_LINE, 4.0, draw::INK);
                banner("Press to pick your SIDE");
            }
            Phase::AimUp { x } => {
                let at = in_goal(x, self.up());
                draw_line(at.x, GOAL_LINE - GOAL_HEIGHT - 30.0, at.x, GOAL_LINE, 2.0, draw::INK);
                draw_line(MIDDLE - HALF_GOAL - 40.0, at.y, MIDDLE + HALF_GOAL + 40.0, at.y, 4.0, draw::INK);
                draw_circle_lines(at.x, at.y, 18.0, 5.0, draw::PINK);
                banner("Press again to pick your HEIGHT");
            }
            Phase::Shooting { result, .. } if self.time >= WIND_UP + FLIGHT => banner(match result {
                Shot::Goal => "GOAL!",
                Shot::Saved => "Saved!",
                Shot::Missed => "Wide of the goal!",
            }),
            Phase::Guarding { looks, .. } => {
                banner(&format!("Rival is eyeing the {}...", name(looks)));
                let left = 300.0 * (1.0 - self.time / DIVE_WINDOW).max(0.0);
                draw_rectangle(MIDDLE - 150.0, 122.0, left, 10.0, draw::PINK);
                draw::text_centered("Dive: LEFT / SPACE / RIGHT, or tap that third", 690.0, 500.0, 24.0, draw::CREAM);
            }
            Phase::Diving { aim, dive, .. } if self.time >= WIND_UP + FLIGHT => {
                banner(if aim == dive { "SAVE!" } else { "They scored" });
            }
            _ => {}
        }

        score("You", &self.mine, 24.0);
        score("Rival", &self.theirs, 660.0);
    }

    fn summary(&self) -> String {
        let verdict = match self.goals().cmp(&self.conceded()) {
            std::cmp::Ordering::Greater => "You win",
            std::cmp::Ordering::Equal => "Draw",
            std::cmp::Ordering::Less => "You lose",
        };
        format!("{verdict} {}-{}, with {} saves", self.goals(), self.conceded(), self.saves())
    }
}

fn draw_scene() {
    draw_rectangle(0.0, 0.0, WIDTH, 300.0, draw::SKY);
    draw_rectangle(0.0, 300.0, WIDTH, HEIGHT - 300.0, draw::GRASS);
    let (left, top) = (MIDDLE - HALF_GOAL, GOAL_LINE - GOAL_HEIGHT);
    let net = Color::new(1.0, 1.0, 1.0, 0.45);
    for i in 0..=16 {
        let x = left + i as f32 * HALF_GOAL / 8.0;
        draw_line(x, top, x, GOAL_LINE, 1.5, net);
    }
    for i in 0..=8 {
        let y = top + i as f32 * GOAL_HEIGHT / 8.0;
        draw_line(left, y, left + HALF_GOAL * 2.0, y, 1.5, net);
    }
    draw_rectangle(left - 10.0, top - 10.0, HALF_GOAL * 2.0 + 20.0, 10.0, WHITE);
    for x in [left - 10.0, left + HALF_GOAL * 2.0] {
        draw_rectangle(x, top - 10.0, 10.0, GOAL_HEIGHT + 10.0, WHITE);
    }
    draw_line(0.0, GOAL_LINE, WIDTH, GOAL_LINE, 4.0, WHITE);
    draw_circle(SPOT.x, SPOT.y + 22.0, 8.0, WHITE);
}

fn yarn(at: Vec2, radius: f32) {
    draw_circle(at.x, at.y, radius, draw::PINK);
    draw_circle_lines(at.x, at.y, radius, 3.0, draw::INK);
    for k in [-0.5, 0.0, 0.5] {
        draw_line(at.x - radius * 0.7, at.y + radius * (k - 0.3), at.x + radius * 0.7, at.y + radius * (k + 0.3), 2.0, draw::CREAM);
    }
}

fn banner(text: &str) {
    draw::text_centered(text, MIDDLE, 108.0, 40.0, draw::INK);
}

fn score(label: &str, kicks: &[bool], x: f32) {
    draw_text(label, x, 40.0, 30.0, draw::INK);
    for i in 0..ROUNDS {
        let cx = x + 90.0 + i as f32 * 28.0;
        match kicks.get(i) {
            Some(true) => draw_circle(cx, 31.0, 11.0, draw::GRASS),
            Some(false) => draw_circle(cx, 31.0, 11.0, draw::TRACK),
            None => draw_circle(cx, 31.0, 11.0, draw::CREAM),
        }
        draw_circle_lines(cx, 31.0, 11.0, 3.0, draw::INK);
    }
}
