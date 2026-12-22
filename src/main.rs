use sdl3::pixels::Color;
use sdl3::rect::Rect;
use sdl3::sys::events::SDL_EventType;
use sdl3::sys::keycode::SDL_Keycode;
use sdl3::sys::timer::SDL_Delay;
use sdl3::video::Window;

use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

use std::ops::Add;

use sdl3::sys::events::SDL_Event;
use sdl3_main::{AppResult, MainThreadData, MainThreadToken, app_impl};
use std::sync::Mutex;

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

struct SdlResources {
    canvas: sdl3::render::Canvas<Window>,
    _video_subsystem: sdl3::VideoSubsystem,
    _sdl_context: sdl3::Sdl,
}

struct MyAppState {
    // Only accessible from the main thread
    sdl: MainThreadData<SdlResources>,

    cell_size: i32,

    snake: Snake,
    apples: Vec<Vec2>,
    last_upd: Instant,
    last_frame: Instant,
}

#[app_impl]
impl MyAppState {
    fn app_init() -> Option<Box<Mutex<MyAppState>>> {
        const _VERSION: &str = env!("CARGO_PKG_VERSION");
        const GAME_TITLE: &str = concat!("Snakey v", env!("CARGO_PKG_VERSION"));

        const CELL_SIZE: i32 = 20; // Temporary
        const {
            assert!(CELL_SIZE > 3);
        }

        let sdl_context = sdl3::init().ok()?;
        let video_subsystem = sdl_context.video().ok()?;

        let window = video_subsystem.window(GAME_TITLE, 800, 600).position_centered().build().ok()?;

        let canvas = window.into_canvas();

        let token = MainThreadToken::assert(); // Used to check we're on the main thread

        let sdl = MainThreadData::new(
            token,
            SdlResources {
                canvas,
                _video_subsystem: video_subsystem,
                _sdl_context: sdl_context,
            },
        );

        let mut app_state = MyAppState {
            sdl,

            cell_size: CELL_SIZE,

            snake: Snake {
                pos: VecDeque::from([Vec2 { x: 0, y: 0 }, Vec2 { x: 1, y: 0 }, Vec2 { x: 2, y: 0 }]),
                color: Color::RGB(51, 43, 251),
                dir: Direction::Right,
                next_dir: Direction::Right,
            },
            apples: Vec::new(),
            last_upd: Instant::now(),
            last_frame: Instant::now(),
        };

        let (wind_w, wind_h) = app_state.sdl.get(token).canvas.window().size();
        let cols = wind_w as i32 / CELL_SIZE - 1;
        let rows = wind_h as i32 / CELL_SIZE - 1;
        for _ in 0..3 {
            app_state.apples.push(Vec2 {
                x: rand::random_range(0..cols),
                y: rand::random_range(0..rows),
            });
        }

        Some(Box::new(Mutex::new(app_state)))
    }

    fn app_iterate(&mut self) -> AppResult {
        unsafe {
            let ms_elapsed = self.last_frame.elapsed().as_millis();
            if ms_elapsed < 17 {
                // If less than 17ms have passed since last frame, wait out the time left. Caps fps to around 58
                SDL_Delay(17 - ms_elapsed as u32);
            }
        }
        self.last_frame = Instant::now();

        let canvas = &mut self.sdl.assert_get_mut().canvas; // Will panic if not called from main thread
        let cell_size = self.cell_size;
        let snake = &mut self.snake;
        let last_upd = &mut self.last_upd;
        let apples = &mut self.apples;

        let (wind_w, wind_h) = canvas.window().size();
        let cols = (wind_w as i32) / cell_size;
        let rows = (wind_h as i32) / cell_size;

        canvas.set_draw_color(Color::RGB(145, 251, 43));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(0, 191, 57));
        for row in 0..rows {
            for col in 0..cols {
                if (row + col) % 2 == 0 {
                    continue;
                }
                canvas.fill_rect(Rect::new(col * cell_size, row * cell_size, cell_size as u32, cell_size as u32)).unwrap();
            }
        }

        // Out of bounds
        if let Some(&head) = snake.pos.back()
            && (head.x >= cols || head.x < 0 || head.y >= rows || head.y < 0)
        {
            return AppResult::Success;
        }

        canvas.set_draw_color(snake.color);
        for pos in snake.pos.iter() {
            canvas
                .fill_rect(sdl3::rect::Rect::new(pos.x * cell_size + 1, pos.y * cell_size + 1, cell_size as u32 - 2, cell_size as u32 - 2))
                .unwrap();
        }

        canvas.set_draw_color(Color::RGB(220, 0, 0));
        for apple in apples.iter() {
            canvas
                .fill_rect(sdl3::rect::Rect::new(apple.x * cell_size + 1, apple.y * cell_size + 1, cell_size as u32 - 2, cell_size as u32 - 2))
                .unwrap();
        }

        canvas.present();

        // Only continue if last snake update was over 200ms ago
        if last_upd.elapsed() < Duration::from_millis(200) {
            return AppResult::Continue;
        } else {
            *last_upd = Instant::now();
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
                    x: rand::random_range(0..(canvas.window().size().0 as i32 / self.cell_size - 1)),
                    y: rand::random_range(0..(canvas.window().size().1 as i32 / self.cell_size - 1)),
                };
                while snake.pos.contains(&apple) || apples.contains(&apple) {
                    apple = Vec2 {
                        x: rand::random_range(0..(canvas.window().size().0 as i32 / self.cell_size - 1)),
                        y: rand::random_range(0..(canvas.window().size().1 as i32 / self.cell_size - 1)),
                    };
                }
                apples.remove(i);
                apples.push(apple);
                return AppResult::Continue;
            }
        }

        for i in 0..snake.pos.len() - 1 {
            let last_pos: Vec2 = *snake.pos.back().unwrap();

            if *snake.pos.get(i).unwrap() == last_pos {
                return AppResult::Success;
            }
        }

        snake.pos.pop_front();
        AppResult::Continue
    }

    fn app_event(&mut self, event: &SDL_Event) -> AppResult {
        let result: AppResult;

        unsafe {
            let event_type = event.r#type;

            result = match SDL_EventType::new(event_type) {
                SDL_EventType::QUIT => AppResult::Success,
                SDL_EventType::KEY_DOWN => {
                    self.snake.next_dir = match event.key.key {
                        SDL_Keycode::ESCAPE => return AppResult::Success,
                        SDL_Keycode::Z | SDL_Keycode::UP => Direction::Up,
                        SDL_Keycode::S | SDL_Keycode::DOWN => Direction::Down,
                        SDL_Keycode::Q | SDL_Keycode::LEFT => Direction::Left,
                        SDL_Keycode::D | SDL_Keycode::RIGHT => Direction::Right,
                        _ => self.snake.next_dir,
                    };
                    AppResult::Continue
                }
                _ => AppResult::Continue,
            };
        }
        result
    }
}
