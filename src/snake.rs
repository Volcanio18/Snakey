use sdl3::pixels::Color;
use std::collections::VecDeque;

use std::ops::Add;
use std::ops::Range;

///////////////////////////////////////////////////////////////////////////////
// Vec2
///////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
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

impl Vec2 {
    pub fn rand(r_x: Range<i32>, r_y: Range<i32>) -> Vec2 {
        Vec2 {
            x: rand::random_range(r_x),
            y: rand::random_range(r_y),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////
// Direction
///////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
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
    pub fn opposite_of(&self, dir: &Direction) -> bool {
        *self == dir.get_opposite()
    }

    pub fn get_opposite(&self) -> Direction {
        // Could be done other ways, but Rust will probably optimise that better
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn direction_between(from: Vec2, to: Vec2) -> Result<Direction, ()> {
        match (to.x - from.x, to.y - from.y) {
            (1, 0) => Ok(Direction::Right),
            (-1, 0) => Ok(Direction::Left),
            (0, 1) => Ok(Direction::Down),
            (0, -1) => Ok(Direction::Up),
            _ => Err(()),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////
// Snake
///////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SnakeSegment {
    pub pos: Vec2,
    pub dir: Direction,
}

pub struct Snake {
    pub body: VecDeque<SnakeSegment>,
    pub color: Color,
    pub next_dir: Direction,
    pub growth_left: i32,
}
