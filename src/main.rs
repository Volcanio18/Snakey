use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::rect::Rect;

use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

mod snake;
use crate::snake::*;

pub fn main() {
    const _VERSION: &str = env!("CARGO_PKG_VERSION");
    const GAME_TITLE: &str = concat!("Snakey v", env!("CARGO_PKG_VERSION"));

    // Not absolute, will try to make the window as close to it as possible while satisfying CELL_SIZE.
    const WINDOW_WIDTH: u32 = 800;
    const WINDOW_HEIGHT: u32 = 600;

    const CELL_SIZE: u32 = 20; // Temporary
    const {
        assert!(CELL_SIZE > 3);
    }

    // Initialize SDL ressources

    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window(GAME_TITLE, WINDOW_WIDTH - WINDOW_WIDTH % CELL_SIZE, WINDOW_HEIGHT - WINDOW_HEIGHT % CELL_SIZE)
        .position_centered()
        .borderless() // Temporary, on some OS the window's height include the top bar which causes a ton of problem. Need to use SDL_GetWindowBordersSize to fix it.
        .build()
        .unwrap();

    let mut canvas = window.into_canvas();

    // Initialize Game variables

    let (wind_w, wind_h) = canvas.window().size();
    let cols = (wind_w / CELL_SIZE) as i32;
    let rows = (wind_h / CELL_SIZE) as i32;

    assert!(cols >= 0 && rows >= 0);

    let mut snake = Snake {
        pos: VecDeque::from([Vec2 { x: 0, y: 0 }, Vec2 { x: 1, y: 0 }, Vec2 { x: 2, y: 0 }]),
        color: Color::RGB(51, 43, 251),
        dir: Direction::Right,
        next_dir: Direction::Right,
    };

    let mut apples: Vec<Vec2> = Vec::new();
    for _ in 0..3 {
        apples.push(Vec2::rand(0..cols, 0..rows));
    }

    let mut last_upd = Instant::now();

    // Start of game loop

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60)); // Limits game to 60 frames / updates per sec.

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

        // Draw background

        canvas.set_draw_color(Color::RGB(145, 251, 43));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(0, 191, 57));
        for row in 0..rows {
            for col in 0..cols {
                if (row + col) % 2 == 0 {
                    continue;
                }
                canvas.fill_rect(Rect::new(col * CELL_SIZE as i32, row * CELL_SIZE as i32, CELL_SIZE, CELL_SIZE)).unwrap();
            }
        }

        // Draw snake

        canvas.set_draw_color(snake.color);
        for pos in snake.pos.iter() {
            canvas.fill_rect(Rect::new(pos.x * CELL_SIZE as i32 + 1, pos.y * CELL_SIZE as i32 + 1, CELL_SIZE - 2, CELL_SIZE - 2)).unwrap();
        }

        // Draw apples

        canvas.set_draw_color(Color::RGB(220, 0, 0));
        for apple in apples.iter() {
            canvas.fill_rect(Rect::new(apple.x * CELL_SIZE as i32 + 1, apple.y * CELL_SIZE as i32 + 1, CELL_SIZE - 2, CELL_SIZE - 2)).unwrap();
        }

        // Update window
        canvas.present();

        // Only continue if last snake update was over 200ms ago
        if last_upd.elapsed() < Duration::from_millis(200) {
            continue 'running;
        }
        last_upd = Instant::now();

        // Prevent player from going the opposite direction of current
        snake.dir = if snake.dir.opposite_of(&snake.next_dir) {
            snake.dir
        } else {
            snake.next_dir
        };

        let next_pos = *snake.pos.back().unwrap() + snake.dir.into();

        // Kill game if body contains next head position
        if snake.pos.contains(&next_pos) {
            break 'running;
        }
        snake.pos.push_back(next_pos); // Move snake forward

        // Kill game if head is out of the map
        if let Some(&head) = snake.pos.back()
            && (head.x >= cols || head.x < 0 || head.y >= rows || head.y < 0)
        {
            break 'running;
        }

        // Note current amount of apple, then remove any apples inside the snake's head
        let old_apple_count = apples.len();

        apples.retain(|apple| *apple != *snake.pos.back().unwrap());

        // Amount of empty cell
        // Note: if the snake eats 2 apples at once (might happen when we add more stuff), that amount will be inferior to the actual amount of empty cells
        let cells_left = rows * cols - snake.pos.len() as i32 - apples.len() as i32;

        // With `x` the amount of apples eaten
        // Grow the snake `x` times, then respawn `x` apples if enough space is available
        for _ in 0..(old_apple_count - apples.len()) {
            // Push duplicate Vec2 at the front of snake to compensate for removal below
            // Also means that if the snake somehow eats 2 apples at once it will indeed grow twice
            snake.pos.push_front(*snake.pos.front().unwrap());

            if cells_left <= 0 {
                continue;
            }

            let new_apple = loop {
                let empty_cell = Vec2::rand(0..cols, 0..rows); // Randomly trying in a loop is an horribly unoptimized way of doing it, but it'll do for now
                if !(snake.pos.contains(&empty_cell) || apples.contains(&empty_cell)) {
                    break empty_cell;
                }
            };
            apples.push(new_apple);
        }

        snake.pos.pop_front();
    }
}
