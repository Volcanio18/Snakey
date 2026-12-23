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

struct Rgb {
    red: u8,
    green: u8,
    blue: u8,
}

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

    let mut input_number = String::new();
    let mut apple_num: i32 = 3;
    let mut verif_apple: bool = true;

    print!("Enter the number of apples (MAX 20 | DEFAULT 3): ");
    while verif_apple {
        std::io::stdout().flush().expect("Output error");
        if std::io::stdin().read_line(&mut input_number).ok().is_none(){
            eprintln!("Read error");
            return;
        }

        if input_number.trim().is_empty() { // Default
            break;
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
                verif_apple = false;
            },
            Err(e) => {
                println!("That's not a valide number, reason : {e}");
                print!("Retry: ");
                input_number.clear();
            },
        };
    }

    input_number.clear();

    let snake_colors = [
        Rgb { red:251, green:247, blue:43}, 
        Rgb { red:251, green:164, blue:43},
        Rgb { red:251, green:43, blue:43},
        Rgb { red:71, green:218, blue:255},
        Rgb { red:71, green:136, blue:255},
        Rgb { red:51, green:43, blue:251},
        Rgb { red:248, green:166, blue:246},
        Rgb { red:247, green:43, blue:251},
        Rgb { red:159, green:43, blue:251}
    ];

    for (index, color) in snake_colors.iter().enumerate(){
        print!("{}) \x1b[38;2;{};{};{}m███\x1b[0m", index + 1, color.red, color.green, color.blue);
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
        pos: VecDeque::from([Vec2 { x: 0, y: 0 }, Vec2 { x: 1, y: 0 }, Vec2 { x: 2, y: 0 }]),
        color: Color::RGB(51, 43, 251),
        dir: Direction::Right,
        next_dir: Direction::Right,
    };


    print!("Enter a color for snake (DEFAULT 6 | CUSTOM 0): "); 
    let mut verif_snake_color: bool = true;

    while verif_snake_color {
        std::io::stdout().flush().expect("Output error");
        if std::io::stdin().read_line(&mut input_number).ok().is_none() {
            eprintln!("Read error");
            return;
        }

        if input_number.trim().is_empty() {
            input_number.clear();
            break;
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
                    verif_snake_color = false;
                    break 'rgb;
                }
            } else {
                let rgb_snake_color: &Rgb = &snake_colors[(num - 1) as usize];
                snake.color = Color::RGB(
                    rgb_snake_color.red,
                    rgb_snake_color.green,
                    rgb_snake_color.blue,
                );
                verif_snake_color = false;
            }

            input_number.clear();
            }
            Err(e) => {
                print!("Invalid input ({e}). Try again: ");
                input_number.clear();
            }
        }
    }

    let mut apples: Vec<Vec2> = Vec::new();
    for _ in 0..apple_num {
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
