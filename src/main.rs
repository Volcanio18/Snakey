use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::rect::Rect;

use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

use std::io::Write;

mod snake;
use crate::snake::*;

mod apple;
use crate::apple::*;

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

    sdl3::hint::set("SDL_RENDER_VSYNC", "1"); // Cap fps to screen refresh rate
    // sdl3::hint::set("SDL_MAIN_CALLBACK_RATE", "60"); // Cap fps to 60 per sec

    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window(GAME_TITLE, WINDOW_WIDTH - WINDOW_WIDTH % CELL_SIZE, WINDOW_HEIGHT - WINDOW_HEIGHT % CELL_SIZE)
        .position_centered()
        .borderless() // Temporary, on some OS the window's height include the top bar which causes a ton of problem. Need to use SDL_GetWindowBordersSize to fix it.
        .build()
        .unwrap();

    let mut canvas = window.into_canvas();

    let mut input_number = String::new();
    let mut apple_num: i32 = 3;

    print!("Enter the number of apples (MAX 20 | DEFAULT 3): ");

    'apple_loop: loop {
        std::io::stdout().flush().expect("Output error");
        if std::io::stdin().read_line(&mut input_number).ok().is_none() {
            eprintln!("Read error");
            return;
        }

        if input_number.trim().is_empty() {
            // Default
            break 'apple_loop;
        }

        match input_number.trim().parse::<i32>() {
            Ok(res) => {
                if res <= 0 || res > 20 {
                    print!("Retry: pick a number between 1 and 20: ");
                    input_number.clear();
                    continue;
                }
                println!("You pick {res} apple(s)\n\n");
                apple_num = res;
                break 'apple_loop;
            }
            Err(e) => {
                println!("That's not a valide number, reason : {e}");
                print!("Retry: ");
                input_number.clear();
            }
        };
    }

    input_number.clear();

    let snake_colors = [
        Color::RGB(251, 247, 43),
        Color::RGB(251, 164, 43),
        Color::RGB(251, 43, 43),
        Color::RGB(71, 218, 255),
        Color::RGB(71, 136, 255),
        Color::RGB(51, 43, 251),
        Color::RGB(248, 166, 246),
        Color::RGB(247, 43, 251),
        Color::RGB(159, 43, 251),
    ];

    for (index, color) in snake_colors.iter().enumerate() {
        print!("{}) \x1b[38;2;{};{};{}m███\x1b[0m", index + 1, color.r, color.g, color.b);
        if (index + 1) % 3 == 0 {
            print!("\n\n");
        } else {
            print!("\t\t\t");
        }
    }

    // Initialize Game variables

    let (wind_w, wind_h) = canvas.window().size();
    let cols = (wind_w / CELL_SIZE) as i32;
    let rows = (wind_h / CELL_SIZE) as i32;

    assert!(cols >= 0 && rows >= 0);

    let mut snake = Snake {
        body: VecDeque::from([
            SnakeSegment {
                pos: Vec2 { x: 0, y: 0 },
                dir: Direction::Right,
            },
            SnakeSegment {
                pos: Vec2 { x: 1, y: 0 },
                dir: Direction::Right,
            },
            SnakeSegment {
                pos: Vec2 { x: 2, y: 0 },
                dir: Direction::Right,
            },
        ]),
        color: Color::RGB(51, 43, 251),
        next_dir: Direction::Right,
    };

    print!("Enter a color for snake (DEFAULT 6 | CUSTOM 0): ");

    'snake_color: loop {
        std::io::stdout().flush().expect("Output error");
        if std::io::stdin().read_line(&mut input_number).ok().is_none() {
            eprintln!("Read error");
            return;
        }

        if input_number.trim().is_empty() {
            input_number.clear();
            break 'snake_color;
        }

        match input_number.trim().parse::<i32>() {
            Ok(num) => {
                let max_preset: i32 = snake_colors.len().try_into().unwrap();
                if num < 0 || num > max_preset {
                    print!("You picked an invalid number! Choose again: ");
                    input_number.clear();
                    continue;
                }

                if num == 0 {
                    let mut rgb_number = String::new();
                    print!("Enter your RGB color (format: 111 211 192): ");

                    'rgb: loop {
                        std::io::stdout().flush().expect("Output error");
                        rgb_number.clear();
                        if std::io::stdin().read_line(&mut rgb_number).ok().is_none() {
                            eprintln!("Read error");
                            return;
                        }

                        let parts: Vec<&str> = rgb_number.split_whitespace().collect();
                        if parts.len() != 3 {
                            print!("Invalid RGB values. Try again: ");
                            continue 'rgb;
                        }

                        let mut rgb_palette = [0u8; 3];
                        for (i, part) in parts.iter().enumerate() {
                            match part.trim().parse::<u8>() {
                                Ok(color) => rgb_palette[i] = color,
                                Err(_) => {
                                    print!("Invalid RGB values. Try again: ");
                                    continue 'rgb;
                                }
                            }
                        }

                        snake.color = Color::RGB(rgb_palette[0], rgb_palette[1], rgb_palette[2]);
                        break 'snake_color;
                    }
                } else {
                    snake.color = snake_colors[(num - 1) as usize];
                    break 'snake_color;
                }
            }
            Err(e) => {
                print!("Invalid input ({e}). Try again: ");
                input_number.clear();
            }
        }
    }

    if rows * cols < apple_num {
        print!("Too many apple for a map this size!");
        return;
    }

    let mut apples: Vec<Apple> = Vec::new();
    while (apples.len() as i32) < apple_num {
        let new_apple = loop {
            let empty_cell = Vec2::rand(0..cols, 0..rows); // Randomly trying in a loop is an horribly unoptimized way of doing it, but it'll do for now
            if !(snake.body.iter().any(|segment| segment.pos == empty_cell) || apples.iter().any(|apple| apple.pos == empty_cell)) {
                break empty_cell;
            }
        };
        apples.push(Apple {
            pos: new_apple,
            kind: AppleType::rand(),
        });
    }

    let mut last_upd = Instant::now();

    // Start of game loop

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        // std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60)); // Limits game to 60 frame / updates per sec.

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

        let snake_thickness = (CELL_SIZE as f64) * 40.0 / 100.0;
        canvas.set_draw_color(snake.color);
        for i in 0..snake.body.len() {
            let segment = snake.body.get(i).unwrap();
            // Temporary, until I find the math operation to get the correct one in one go
            let mut rect = match segment.dir {
                Direction::Up => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    snake_thickness as u32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                ),
                Direction::Down => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    segment.pos.y * CELL_SIZE as i32,
                    snake_thickness as u32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                ),
                Direction::Left => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                    snake_thickness as u32,
                ),
                Direction::Right => Rect::new(
                    segment.pos.x * CELL_SIZE as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                    snake_thickness as u32,
                ),
            };
            canvas.fill_rect(rect).unwrap();
            if i == snake.body.len() - 1 {
                break;
            }

            let next = snake.body.get(i + 1).unwrap();
            rect = match next.dir {
                Direction::Down => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    snake_thickness as u32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                ),
                Direction::Up => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    segment.pos.y * CELL_SIZE as i32,
                    snake_thickness as u32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                ),
                Direction::Right => Rect::new(
                    (segment.pos.x as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                    snake_thickness as u32,
                ),
                Direction::Left => Rect::new(
                    segment.pos.x * CELL_SIZE as i32,
                    (segment.pos.y as f64 * CELL_SIZE as f64 + CELL_SIZE as f64 / 2.0 - snake_thickness / 2.0) as i32,
                    (CELL_SIZE as f64 / 2.0 + snake_thickness / 2.0) as u32,
                    snake_thickness as u32,
                ),
            };
            canvas.fill_rect(rect).unwrap();
        }

        // Draw apples

        for apple in apples.iter() {
            canvas.set_draw_color(apple.kind);
            canvas
                .fill_rect(Rect::new(apple.pos.x * CELL_SIZE as i32 + 1, apple.pos.y * CELL_SIZE as i32 + 1, CELL_SIZE - 2, CELL_SIZE - 2))
                .unwrap();
        }

        // Update window
        canvas.present();

        // Only continue if last snake update was over 200ms ago
        if last_upd.elapsed() < Duration::from_millis(200) {
            continue 'running;
        }
        last_upd = Instant::now();

        // Prevent player from going the opposite direction of current
        snake.next_dir = if snake.body.back().unwrap().dir.opposite_of(&snake.next_dir) {
            snake.body.back().unwrap().dir
        } else {
            snake.next_dir
        };

        let next_pos = snake.body.back().unwrap().pos + snake.next_dir.into();

        // Kill game if body contains next head position
        if snake.body.iter().any(|segment| segment.pos == next_pos) {
            break 'running;
        }
        snake.body.push_back(SnakeSegment {
            pos: next_pos,
            dir: snake.next_dir,
        }); // Move snake forward

        // Kill game if head is out of the map
        if let head = snake.body.back().unwrap().pos
            && (head.x >= cols || head.x < 0 || head.y >= rows || head.y < 0)
        {
            break 'running;
        }

        let mut i = 0;
        while i < apples.len() {
            if apples[i].pos != snake.body.back().unwrap().pos {
                i += 1;
                continue;
            }

            apples[i].eaten_by(&mut snake); // Might inverse it in the futur : snake.eat(apple[i].kind)
            apples.remove(i);

            // Amount of empty cell (-1 to account for the tail which is removed in filter, to get rid of duplicates created when eating an apple)
            let cells_left = rows * cols
                - snake.body.iter().filter(|segment| segment.pos != snake.body.front().unwrap().pos).count() as i32
                - apples.len() as i32
                - 1;

            if cells_left <= 0 {
                continue;
            }

            let new_apple = loop {
                let empty_cell = Vec2::rand(0..cols, 0..rows); // Randomly trying in a loop is an horribly unoptimized way of doing it, but it'll do for now
                if !(snake.body.iter().any(|segment| segment.pos == empty_cell) || apples.iter().any(|apple| apple.pos == empty_cell)) {
                    break empty_cell;
                }
            };
            apples.push(Apple {
                pos: new_apple,
                kind: AppleType::rand(),
            });
        }

        snake.body.pop_front();
    }
}
