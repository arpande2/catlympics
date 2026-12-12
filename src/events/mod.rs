pub mod dash;
pub mod pounce;
pub mod red_dot;
pub mod swipe;

use crate::draw::Coat;
use crate::input::Input;
use crate::logic::Event;

/// One playable event. `update` returns the points once the event is over.
pub trait Game {
    fn update(&mut self, input: &Input, dt: f32) -> Option<u32>;
    fn draw(&self, coat: Coat);
    /// A short line for the results screen, such as the finishing time.
    fn summary(&self) -> String;
}

pub fn start(event: Event) -> Box<dyn Game> {
    match event {
        Event::Dash => Box::new(dash::Dash::new()),
        Event::Pounce => Box::new(pounce::Pounce::new()),
        Event::Swipe => Box::new(swipe::Swipe::new()),
        Event::RedDot => Box::new(red_dot::RedDot::new()),
    }
}

pub fn instructions(event: Event) -> [&'static str; 2] {
    match event {
        Event::Dash => [
            "Alternate LEFT and RIGHT (or A and D) as fast as you can.",
            "On a phone, tap the left and right sides in turn.",
        ],
        Event::Pounce => [
            "Press once to lock your power, again to lock your angle.",
            "Space, click or tap. Best of three jumps counts.",
        ],
        Event::Swipe => [
            "Swat things as they pass your paw. Spare the fishbowls!",
            "Space, click or tap to swipe.",
        ],
        Event::RedDot => [
            "Click or tap the red dot before it gets away.",
            "You have 20 seconds. The dot gets quicker.",
        ],
    }
}
