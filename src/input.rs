//! Merges mouse, touch and keyboard into one per-frame snapshot.

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad;
use macroquad::prelude::*;

use crate::{HEIGHT, WIDTH};

/// Maps the fixed game canvas onto the window, keeping its shape.
#[derive(Clone, Copy)]
pub struct View {
    pub scale: f32,
    pub offset: Vec2,
}

impl View {
    pub fn current() -> Self {
        let scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        let offset = vec2(
            (screen_width() - WIDTH * scale) / 2.0,
            (screen_height() - HEIGHT * scale) / 2.0,
        );
        View { scale, offset }
    }

    fn to_game(self, screen: Vec2) -> Vec2 {
        (screen - self.offset) / self.scale
    }
}

/// Records every new touch. macroquad's `touches()` only keeps each finger's
/// latest state, so a tap that starts and ends within one frame would be lost.
pub struct TouchListener {
    id: usize,
    starts: Vec<Vec2>,
}

impl TouchListener {
    pub fn new() -> Self {
        TouchListener { id: register_input_subscriber(), starts: Vec::new() }
    }

    /// Positions, in screen pixels, of touches begun since the last call.
    fn take(&mut self) -> Vec<Vec2> {
        repeat_all_miniquad_input(self, self.id);
        std::mem::take(&mut self.starts)
    }
}

impl miniquad::EventHandler for TouchListener {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn touch_event(&mut self, phase: miniquad::TouchPhase, _id: u64, x: f32, y: f32) {
        if phase == miniquad::TouchPhase::Started {
            self.starts.push(vec2(x, y));
        }
    }
}

pub struct Input {
    /// Positions of new clicks and taps, in game coordinates.
    pub taps: Vec<Vec2>,
    pub mouse: Vec2,
    /// Space or Enter.
    pub action: bool,
    pub left: bool,
    pub right: bool,
    pub back: bool,
    /// Number keys 1 to 5.
    pub number: Option<usize>,
}

impl Input {
    pub fn read(view: View, touches: &mut TouchListener) -> Self {
        // Touches arrive in device pixels; screen sizes are in logical pixels.
        let mut taps: Vec<Vec2> = touches
            .take()
            .into_iter()
            .map(|p| view.to_game(p / screen_dpi_scale()))
            .collect();
        let mouse = view.to_game(Vec2::from(mouse_position()));
        if is_mouse_button_pressed(MouseButton::Left) {
            taps.push(mouse);
        }
        let numbers = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
        ];
        Input {
            taps,
            mouse,
            action: is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter),
            left: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A),
            right: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D),
            back: is_key_pressed(KeyCode::Escape),
            number: numbers.iter().position(|&k| is_key_pressed(k)),
        }
    }

    /// Space, Enter, or a click anywhere.
    pub fn pressed(&self) -> bool {
        self.action || !self.taps.is_empty()
    }

    pub fn tapped(&self, rect: Rect) -> bool {
        self.taps.iter().any(|&p| rect.contains(p))
    }
}
