use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::rect::Rect;

use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

use std::ops::Add;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Vec2 {
    x: i32,
    y: i32,
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, vec: Self) -> Self::Output {
        Self {
            x: self.x + vec.x,
            y: self.y + vec.y,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<Direction> for Vec2 {
    fn from(dir: Direction) -> Vec2 {
        match dir {
            Direction::Up => Vec2 { x: 0, y: -1 },
            Direction::Down => Vec2 { x: 0, y: 1 },
            Direction::Left => Vec2 { x: -1, y: 0 },
            Direction::Right => Vec2 { x: 1, y: 0 },
        }
    }
}

impl Direction {
    fn opposite_of(&self, dir: &Direction) -> bool {
        (*self == Direction::Up && *dir == Direction::Down)
            | (*self == Direction::Down && *dir == Direction::Up)
            | (*self == Direction::Left && *dir == Direction::Right)
            | (*self == Direction::Right && *dir == Direction::Left)
    }
}

struct Snake {
    pos: VecDeque<Vec2>,
    color: Color,
    dir: Direction,
    next_dir: Direction,
}

pub fn main() {
    const _VERSION: &str = env!("CARGO_PKG_VERSION");
    const GAME_TITLE: &str = concat!("Snakey v", env!("CARGO_PKG_VERSION"));

    const CELL_SIZE: i32 = 20; // Temporary
    const {
        assert!(CELL_SIZE > 3);
    }

    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem.window(GAME_TITLE, 800, 600).position_centered().build().unwrap();

    let mut canvas = window.into_canvas();

    let mut snake = Snake {
        pos: VecDeque::from([Vec2 { x: 0, y: 0 }, Vec2 { x: 1, y: 0 }, Vec2 { x: 2, y: 0 }]),
        color: Color::RGB(51, 43, 251),
        dir: Direction::Right,
        next_dir: Direction::Right,
    };

    let mut apples: Vec<Vec2> = Vec::new();
    for _ in 0..3 {
        apples.push(Vec2 {
            x: rand::random_range(0..(canvas.window().size().0 as i32 / CELL_SIZE - 1)),
            y: rand::random_range(0..(canvas.window().size().1 as i32 / CELL_SIZE - 1)),
        });
    }

    let mut last_upd = Instant::now();

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60)); // Limits game to 60 frame / updates per sec.

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown { keycode: Some(keycode), .. } => {
                    snake.next_dir = match keycode {
                        Keycode::Escape => break 'running,
                        Keycode::Z | Keycode::Up => Direction::Up,
                        Keycode::S | Keycode::Down => Direction::Down,
                        Keycode::Q | Keycode::Left => Direction::Left,
                        Keycode::D | Keycode::Right => Direction::Right,
                        _ => continue,
                    };
                }
                _ => {}
            }
        }

        let (wind_w, wind_h) = canvas.window().size();
        let cols = (wind_w as i32) / CELL_SIZE;
        let rows = (wind_h as i32) / CELL_SIZE;

        canvas.set_draw_color(Color::RGB(145, 251, 43));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(0, 191, 57));
        for row in 0..rows {
            for col in 0..cols {
                if (row + col) % 2 == 0 {
                    continue;
                }
                canvas.fill_rect(Rect::new(col * CELL_SIZE, row * CELL_SIZE, CELL_SIZE as u32, CELL_SIZE as u32)).unwrap();
            }
        }

        // Out of bounds
        if let Some(&head) = snake.pos.back()
            && (head.x >= cols || head.x < 0 || head.y >= rows || head.y < 0)
        {
            break 'running;
        }

        canvas.set_draw_color(snake.color);
        for pos in snake.pos.iter() {
            canvas
                .fill_rect(sdl3::rect::Rect::new(pos.x * CELL_SIZE + 1, pos.y * CELL_SIZE + 1, CELL_SIZE as u32 - 2, CELL_SIZE as u32 - 2))
                .unwrap();
        }

        canvas.set_draw_color(Color::RGB(220, 0, 0));
        for apple in apples.iter() {
            canvas
                .fill_rect(sdl3::rect::Rect::new(apple.x * CELL_SIZE + 1, apple.y * CELL_SIZE + 1, CELL_SIZE as u32 - 2, CELL_SIZE as u32 - 2))
                .unwrap();
        }

        canvas.present();

        // Only continue if last snake update was over 200ms ago
        if last_upd.elapsed() < Duration::from_millis(200) {
            continue;
        } else {
            last_upd = Instant::now();
        }

        snake.dir = if snake.dir.opposite_of(&snake.next_dir) {
            snake.dir
        } else {
            snake.next_dir
        };

        snake.pos.push_back(*snake.pos.back().unwrap() + snake.dir.into());

        for i in 0..apples.len() {
            let pos = *snake.pos.back().unwrap();

            if *apples.get(i).unwrap() == pos {
                // TODO: not working perfectly yet
                let mut apple = Vec2 {
                    x: rand::random_range(0..(canvas.window().size().0 as i32 / CELL_SIZE - 1)),
                    y: rand::random_range(0..(canvas.window().size().1 as i32 / CELL_SIZE - 1)),
                };
                while snake.pos.contains(&apple) || apples.contains(&apple) {
                    apple = Vec2 {
                        x: rand::random_range(0..(canvas.window().size().0 as i32 / CELL_SIZE - 1)),
                        y: rand::random_range(0..(canvas.window().size().1 as i32 / CELL_SIZE - 1)),
                    };
                }
                apples.remove(i);
                apples.push(apple);
                continue 'running;
            }
        }

        // TODO: prevent player from going backwards and instantly dying
        for i in 0..snake.pos.len() - 1 {
            let last_pos: Vec2 = *snake.pos.back().unwrap();

            if *snake.pos.get(i).unwrap() == last_pos {
                break 'running;
            }
        }

        snake.pos.pop_front();
    }
}
