//! Game rules with no drawing or input, so they can be unit tested.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Dash,
    Pounce,
    Swipe,
    Penalty,
}

pub const EVENTS: [Event; 4] = [Event::Dash, Event::Pounce, Event::Swipe, Event::Penalty];

impl Event {
    pub fn name(self) -> &'static str {
        match self {
            Event::Dash => "Zoomie Dash",
            Event::Pounce => "Long Pounce",
            Event::Swipe => "Table Swipe",
            Event::Penalty => "Penalty Shootout",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Minimum points for bronze, silver and gold.
    pub fn thresholds(self) -> [u32; 3] {
        match self {
            Event::Dash => [200, 440, 680],
            Event::Pounce => [580, 760, 900],
            Event::Swipe => [450, 650, 850],
            Event::Penalty => [400, 600, 800],
        }
    }

    pub fn medal(self, points: u32) -> Medal {
        let [bronze, silver, gold] = self.thresholds();
        if points >= gold {
            Medal::Gold
        } else if points >= silver {
            Medal::Silver
        } else if points >= bronze {
            Medal::Bronze
        } else {
            Medal::None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medal {
    None,
    Bronze,
    Silver,
    Gold,
}

impl Medal {
    pub fn name(self) -> &'static str {
        match self {
            Medal::None => "No medal",
            Medal::Bronze => "Bronze",
            Medal::Silver => "Silver",
            Medal::Gold => "Gold",
        }
    }
}

pub const DASH_METRES: f32 = 100.0;
const DASH_DRAG: f32 = 1.5;
const DASH_KICK: f32 = 2.2;
const DASH_TOP_SPEED: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paw {
    Left,
    Right,
}

#[derive(Default)]
pub struct Sprinter {
    pub distance: f32,
    pub speed: f32,
    last: Option<Paw>,
}

impl Sprinter {
    /// Alternating paws speeds the cat up; repeating a paw makes it stumble.
    pub fn step(&mut self, paw: Paw) {
        if self.last == Some(paw) {
            self.speed *= 0.8;
        } else {
            self.speed = (self.speed + DASH_KICK).min(DASH_TOP_SPEED);
        }
        self.last = Some(paw);
    }

    pub fn update(&mut self, dt: f32) {
        self.distance += self.speed * dt;
        self.speed -= self.speed * DASH_DRAG * dt;
    }
}

/// 8 seconds or faster scores 1000, 16 seconds or slower scores 0.
pub fn dash_points(seconds: f32) -> u32 {
    (((16.0 - seconds) / 8.0).clamp(0.0, 1.0) * 1000.0).round() as u32
}

pub const POUNCE_BEST_METRES: f32 = 6.0;

/// `power` is 0..=1. 45 degrees at full power is a perfect jump.
pub fn pounce_distance(power: f32, angle_degrees: f32) -> f32 {
    let speed = 0.35 + 0.65 * power.clamp(0.0, 1.0);
    let lift = (2.0 * angle_degrees.to_radians()).sin().max(0.0);
    POUNCE_BEST_METRES * speed * speed * lift
}

pub fn pounce_points(metres: f32) -> u32 {
    ((metres / POUNCE_BEST_METRES).clamp(0.0, 1.0) * 1000.0).round() as u32
}

/// A value that sweeps 0 → 1 → 0, taking `period` seconds for the round trip.
pub fn ping_pong(time: f32, period: f32) -> f32 {
    let phase = (time / period).fract() * 2.0;
    if phase <= 1.0 {
        phase
    } else {
        2.0 - phase
    }
}

/// Quality of a swipe from how far the object was from the paw, or `None` for a miss.
pub fn swipe_quality(offset: f32) -> Option<f32> {
    let offset = offset.abs();
    if offset <= 30.0 {
        Some(1.0)
    } else if offset <= 70.0 {
        Some(0.6)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Left,
    Middle,
    Right,
}

pub const COLUMNS: [Column; 3] = [Column::Left, Column::Middle, Column::Right];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    Goal,
    Saved,
    Missed,
}

/// `x` is -1..=1 between the posts and `height` 0..=1 up to the bar. The keeper
/// stops anything in their column except the top quarter.
pub fn shoot(x: f32, height: f32, keeper: Column) -> Shot {
    if x.abs() > 1.0 || height > 1.0 {
        return Shot::Missed;
    }
    let column = if x < -1.0 / 3.0 {
        Column::Left
    } else if x > 1.0 / 3.0 {
        Column::Right
    } else {
        Column::Middle
    };
    if column == keeper && height <= 0.75 {
        Shot::Saved
    } else {
        Shot::Goal
    }
}

/// Five kicks and five saves, 100 points each.
pub fn penalty_points(goals: usize, saves: usize) -> u32 {
    ((goals + saves) as u32 * 100).min(1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_dash(taps_per_second: f32, alternate: bool) -> f32 {
        let mut cat = Sprinter::default();
        let dt = 1.0 / 60.0;
        let (mut time, mut taps) = (0.0_f32, 0u32);
        while cat.distance < DASH_METRES && time < 60.0 {
            if time * taps_per_second >= taps as f32 {
                let left = !alternate || taps % 2 == 0;
                cat.step(if left { Paw::Left } else { Paw::Right });
                taps += 1;
            }
            cat.update(dt);
            time += dt;
        }
        time
    }

    #[test]
    fn faster_alternating_is_faster() {
        assert!(run_dash(10.0, true) < run_dash(6.0, true));
    }

    #[test]
    fn mashing_one_paw_never_finishes() {
        assert!(run_dash(10.0, false) >= 60.0);
    }

    #[test]
    fn gold_dash_is_reachable() {
        assert_eq!(Event::Dash.medal(dash_points(run_dash(8.0, true))), Medal::Gold);
    }

    #[test]
    fn perfect_pounce_scores_full_marks() {
        assert_eq!(pounce_points(pounce_distance(1.0, 45.0)), 1000);
        assert!(pounce_distance(1.0, 20.0) < pounce_distance(1.0, 45.0));
        assert!(pounce_distance(0.5, 45.0) < pounce_distance(1.0, 45.0));
    }

    #[test]
    fn ping_pong_goes_up_and_back() {
        assert_eq!(ping_pong(0.0, 2.0), 0.0);
        assert_eq!(ping_pong(1.0, 2.0), 1.0);
        assert_eq!(ping_pong(1.5, 2.0), 0.5);
    }

    #[test]
    fn swipe_window() {
        assert_eq!(swipe_quality(-10.0), Some(1.0));
        assert_eq!(swipe_quality(50.0), Some(0.6));
        assert_eq!(swipe_quality(90.0), None);
    }

    #[test]
    fn penalty_shots() {
        assert_eq!(shoot(-0.8, 0.2, Column::Left), Shot::Saved);
        assert_eq!(shoot(-0.8, 0.9, Column::Left), Shot::Goal);
        assert_eq!(shoot(0.0, 0.2, Column::Right), Shot::Goal);
        assert_eq!(shoot(1.1, 0.2, Column::Right), Shot::Missed);
        assert_eq!(shoot(0.0, 1.1, Column::Left), Shot::Missed);
        assert_eq!(penalty_points(5, 5), 1000);
    }

    #[test]
    fn medals_follow_thresholds() {
        assert_eq!(Event::Swipe.medal(449), Medal::None);
        assert_eq!(Event::Swipe.medal(450), Medal::Bronze);
        assert_eq!(Event::Swipe.medal(850), Medal::Gold);
    }
}
