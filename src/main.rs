mod draw;
mod events;
mod input;
mod logic;

use macroquad::prelude::*;

use draw::{button, text_centered, Coat, COATS, COLLARS, HATS, CREAM, INK, SKY};
use events::Game;
use input::{Input, TouchListener, View};
use logic::{Event, EVENTS};

/// The game is laid out on this canvas and scaled to fit the window.
pub const WIDTH: f32 = 960.0;
pub const HEIGHT: f32 = 540.0;

enum Screen {
    Menu,
    DressUp,
    Intro(Event),
    Playing(Event, Box<dyn Game>),
    Result { event: Event, points: u32, summary: String },
    Podium,
}

struct App {
    screen: Screen,
    coat: usize,
    hat: usize,
    collar: usize,
    best: [Option<u32>; 4],
    /// Scores so far when playing all four events in a row.
    championship: Option<Vec<u32>>,
    /// Seconds on the current screen, so a frantic tapper doesn't skip the next one.
    age: f32,
}

fn card(i: usize) -> Rect {
    Rect::new(40.0 + i as f32 * 225.0, 150.0, 205.0, 170.0)
}

fn coat_spot(i: usize) -> Rect {
    Rect::new(270.0 + i as f32 * 115.0, 350.0, 80.0, 80.0)
}

const DRESS_UP: Rect = Rect { x: 745.0, y: 365.0, w: 180.0, h: 52.0 };

/// The left or right arrow on a row of the dress-up screen.
fn arrow(row: usize, right: bool) -> Rect {
    Rect::new(if right { 830.0 } else { 470.0 }, 160.0 + row as f32 * 85.0, 70.0, 56.0)
}

const CHAMPIONSHIP: Rect = Rect { x: 280.0, y: 462.0, w: 400.0, h: 56.0 };
const CONTINUE: Rect = Rect { x: 330.0, y: 440.0, w: 300.0, h: 60.0 };
const BACK: Rect = Rect { x: 868.0, y: 76.0, w: 76.0, h: 34.0 };

impl App {
    /// The chosen coat with its accessories.
    fn look(&self) -> Coat {
        Coat { hat: self.hat, collar: self.collar, ..COATS[self.coat] }
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.age = 0.0;
    }

    fn update(&mut self, input: &Input, dt: f32) {
        self.age += dt;
        let ready = self.age > 0.5;
        if !matches!(self.screen, Screen::Menu) && (input.back || input.tapped(BACK)) {
            self.championship = None;
            self.go(Screen::Menu);
            return;
        }
        match &mut self.screen {
            Screen::Menu => {
                if let Some(i) = (0..COATS.len()).find(|&i| input.tapped(coat_spot(i))) {
                    self.coat = i;
                }
                if input.left {
                    self.coat = (self.coat + COATS.len() - 1) % COATS.len();
                }
                if input.right {
                    self.coat = (self.coat + 1) % COATS.len();
                }
                if input.tapped(DRESS_UP) {
                    self.go(Screen::DressUp);
                    return;
                }
                let picked = (0..EVENTS.len()).find(|&i| input.tapped(card(i)) || input.number == Some(i));
                if let Some(i) = picked {
                    self.go(Screen::Intro(EVENTS[i]));
                } else if input.tapped(CHAMPIONSHIP) || input.action {
                    self.championship = Some(Vec::new());
                    self.go(Screen::Intro(EVENTS[0]));
                }
            }
            Screen::DressUp => {
                // Click the arrows, or press 1, 2 or 3 to step through a row.
                let rows = [(&mut self.coat, COATS.len()), (&mut self.hat, HATS.len()), (&mut self.collar, COLLARS.len())];
                for (row, (value, count)) in rows.into_iter().enumerate() {
                    if input.tapped(arrow(row, true)) || input.number == Some(row) {
                        *value = (*value + 1) % count;
                    }
                    if input.tapped(arrow(row, false)) {
                        *value = (*value + count - 1) % count;
                    }
                }
                if ready && (input.action || input.tapped(CONTINUE)) {
                    self.go(Screen::Menu);
                }
            }
            Screen::Intro(event) => {
                let event = *event;
                if ready && input.pressed() {
                    self.go(Screen::Playing(event, events::start(event)));
                }
            }
            Screen::Playing(event, game) => {
                let event = *event;
                if let Some(points) = game.update(input, dt) {
                    let summary = game.summary();
                    let best = &mut self.best[event.index()];
                    *best = Some(best.map_or(points, |b| b.max(points)));
                    if let Some(scores) = &mut self.championship {
                        scores.push(points);
                    }
                    self.go(Screen::Result { event, points, summary });
                }
            }
            Screen::Result { .. } => {
                if ready && self.age > 1.0 && (input.action || input.tapped(CONTINUE)) {
                    let next = match &self.championship {
                        Some(scores) if scores.len() < EVENTS.len() => Screen::Intro(EVENTS[scores.len()]),
                        Some(_) => Screen::Podium,
                        None => Screen::Menu,
                    };
                    self.go(next);
                }
            }
            Screen::Podium => {
                if ready && (input.action || input.tapped(CONTINUE)) {
                    self.championship = None;
                    self.go(Screen::Menu);
                }
            }
        }
    }

    fn draw(&self, hover: Vec2) {
        let coat = self.look();
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, SKY);
        match &self.screen {
            Screen::Menu => self.draw_menu(hover),
            Screen::DressUp => {
                text_centered("Dress up your cat", WIDTH / 2.0, 90.0, 56.0, INK);
                draw_rectangle(60.0, 420.0, 340.0, 14.0, draw::WOOD);
                draw::swatter(84.0, 420.0, 4.0, coat, draw::Paw::Resting);
                let values = [COATS[self.coat].name, HATS[self.hat], COLLARS[self.collar]];
                for (row, value) in values.iter().enumerate() {
                    button(arrow(row, false), "<", hover);
                    button(arrow(row, true), ">", hover);
                    text_centered(value, 685.0, arrow(row, false).y + 38.0, 36.0, INK);
                }
                button(CONTINUE, "Done", hover);
            }
            Screen::Intro(event) => {
                text_centered(event.name(), WIDTH / 2.0, 120.0, 72.0, INK);
                let [a, b] = events::instructions(*event);
                draw_rectangle(90.0, 160.0, 780.0, 110.0, CREAM);
                text_centered(a, WIDTH / 2.0, 205.0, 30.0, INK);
                text_centered(b, WIDTH / 2.0, 248.0, 30.0, INK);
                draw::cat(WIDTH / 2.0, 410.0, 1.6, coat, get_time() as f32 * 12.0);
                text_centered("Press SPACE, click or tap to start", WIDTH / 2.0, 480.0, 34.0, INK);
            }
            Screen::Playing(_, game) => game.draw(coat),
            Screen::Result { event, points, summary } => {
                let medal = event.medal(*points);
                text_centered(event.name(), WIDTH / 2.0, 80.0, 56.0, INK);
                draw::medal(WIDTH / 2.0, 205.0, 62.0, medal);
                text_centered(medal.name(), WIDTH / 2.0, 310.0, 48.0, INK);
                text_centered(&format!("{points} points"), WIDTH / 2.0, 356.0, 40.0, INK);
                text_centered(summary, WIDTH / 2.0, 398.0, 30.0, INK);
                let [bronze, silver, gold] = event.thresholds();
                draw_text(&format!("Gold {gold}"), 40.0, 200.0, 28.0, INK);
                draw_text(&format!("Silver {silver}"), 40.0, 234.0, 28.0, INK);
                draw_text(&format!("Bronze {bronze}"), 40.0, 268.0, 28.0, INK);
                draw::cat(800.0, 320.0, 1.3, coat, 0.0);
                button(CONTINUE, "Continue", hover);
            }
            Screen::Podium => {
                let scores = self.championship.as_deref().unwrap_or_default();
                let total: u32 = scores.iter().sum();
                text_centered("Championship Results", WIDTH / 2.0, 80.0, 60.0, INK);
                for (i, (event, &points)) in EVENTS.iter().zip(scores).enumerate() {
                    let y = 150.0 + i as f32 * 55.0;
                    draw::medal(150.0, y - 8.0, 18.0, event.medal(points));
                    draw_text(event.name(), 190.0, y, 34.0, INK);
                    draw_text(&points.to_string(), 460.0, y, 34.0, INK);
                }
                text_centered(&format!("Total: {total} / 4000"), WIDTH / 2.0, 400.0, 46.0, INK);
                draw_rectangle(660.0, 270.0, 200.0, 90.0, draw::WOOD);
                text_centered("1", 760.0, 335.0, 60.0, CREAM);
                draw::cat(750.0, 270.0, 1.4, coat, 0.0);
                button(CONTINUE, "Back to menu", hover);
            }
        }
        if !matches!(self.screen, Screen::Menu) {
            draw_rectangle(BACK.x, BACK.y, BACK.w, BACK.h, CREAM);
            text_centered("MENU", BACK.x + BACK.w / 2.0, BACK.y + 24.0, 24.0, INK);
        }
    }

    fn draw_menu(&self, hover: Vec2) {
        draw_rectangle(0.0, 490.0, WIDTH, 50.0, draw::GRASS);
        text_centered("THE CATLYMPICS", WIDTH / 2.0, 82.0, 88.0, INK);
        text_centered("Pick an event, or enter the whole championship", WIDTH / 2.0, 122.0, 28.0, INK);
        for (i, event) in EVENTS.iter().enumerate() {
            let r = card(i);
            button(r, "", hover);
            let lift = if r.contains(hover) { 3.0 } else { 0.0 };
            let middle = r.x + r.w / 2.0;
            text_centered(&format!("{}. {}", i + 1, event.name()), middle, r.y + 36.0 - lift, 23.0, INK);
            match self.best[i] {
                Some(points) => {
                    draw::medal(middle, r.y + 98.0 - lift, 24.0, event.medal(points));
                    text_centered(&format!("Best {points}"), middle, r.y + 152.0 - lift, 26.0, INK);
                }
                None => {
                    draw::medal(middle, r.y + 98.0 - lift, 24.0, logic::Medal::None);
                    text_centered("Not played", middle, r.y + 152.0 - lift, 26.0, INK);
                }
            }
        }
        button(DRESS_UP, "Dress up", hover);
        for (i, coat) in COATS.iter().enumerate() {
            let r = coat_spot(i);
            if i == self.coat {
                draw_circle(r.x + 40.0, r.y + 40.0, 44.0, CREAM);
                draw_circle_lines(r.x + 40.0, r.y + 40.0, 44.0, 4.0, INK);
            }
            let shown = if i == self.coat { self.look() } else { *coat };
            draw::head(r.x + 40.0, r.y + 46.0, 1.4, shown);
        }
        text_centered(&format!("Your athlete: {}", COATS[self.coat].name), WIDTH / 2.0, 452.0, 24.0, INK);
        button(CHAMPIONSHIP, "Enter the Championship", hover);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "The Catlympics".to_string(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    // Touches are read directly, so two thumbs can both tap.
    simulate_mouse_with_touch(false);
    // Build the font atlas up front; growing it mid-frame garbles text.
    let font = get_default_font();
    for size in [22, 23, 36, 24, 26, 27, 28, 30, 32, 34, 40, 46, 48, 56, 60, 64, 70, 72, 80, 88, 110] {
        font.populate_font_cache(&Font::ascii_character_list(), size);
    }
    let mut touches = TouchListener::new();
    let mut app = App { screen: Screen::Menu, coat: 0, hat: 0, collar: 0, best: [None; 4], championship: None, age: 0.0 };
    loop {
        let view = View::current();
        let input = Input::read(view, &mut touches);
        app.update(&input, get_frame_time().min(0.05));

        clear_background(INK);
        let dpi = screen_dpi_scale();
        let (w, h) = (WIDTH * view.scale * dpi, HEIGHT * view.scale * dpi);
        set_camera(&Camera2D {
            target: vec2(WIDTH / 2.0, HEIGHT / 2.0),
            zoom: vec2(2.0 / WIDTH, 2.0 / HEIGHT),
            viewport: Some(((view.offset.x * dpi) as i32, (view.offset.y * dpi) as i32, w as i32, h as i32)),
            ..Default::default()
        });
        app.draw(input.mouse);
        set_default_camera();
        next_frame().await;
    }
}
