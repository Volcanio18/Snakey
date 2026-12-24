use sdl3::pixels::Color;

use ::rand::prelude::IndexedRandom;

use crate::snake::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppleType {
    Classic,
    // Warp, // Need AppState or similar, can't be cleanly implemented without Callback API
    Reverse,
    Shrink,
}

pub struct Apple {
    pub pos: Vec2,
    pub kind: AppleType, // Make it "AppleKind" instead?
}

impl From<AppleType> for Color {
    fn from(kind: AppleType) -> Color {
        match kind {
            AppleType::Classic => Color::RGB(220, 0, 0),
            // AppleType::Warp => Color::RGB(111, 24, 163),
            AppleType::Reverse => Color::RGB(35, 255, 255),
            AppleType::Shrink => Color::RGB(130, 157, 02),
        }
    }
}

impl AppleType {
    pub fn rand() -> AppleType {
        *[AppleType::Classic, AppleType::Reverse, AppleType::Shrink].choose(&mut rand::rng()).unwrap()
    }
}

impl Apple {
    // pub fn rand(r_x: Range<i32>, r_y: Range<i32>) -> Apple {
    //     Apple {
    //         pos: Vec2::rand(r_x, r_y),
    //         kind: AppleType::rand(),
    //     }
    // }

    pub fn eaten_by(&self, snake: &mut Snake) -> () {
        match self.kind {
            AppleType::Classic => Self::classic_effect(snake),
            // AppleType::Warp => Self::classic_effect(snake),
            AppleType::Reverse => Self::reverse_effet(snake),
            AppleType::Shrink => Self::shrink_effet(snake),
        }
    }

    pub fn classic_effect(snake: &mut Snake) {
        snake.body.push_front(*snake.body.front().unwrap());
    }

    // fn warp_effect(snake: &mut Snake) {
    //     snake.pos.back_mut().unwrap().x = 5;
    // }

    pub fn reverse_effet(snake: &mut Snake) {
        snake.body.push_back(*snake.body.back().unwrap());
        snake.body.make_contiguous().reverse();
        for segment in &mut snake.body {
            segment.dir = segment.dir.get_opposite();
        }
        snake.next_dir = snake.body.back().unwrap().dir;
    }

    pub fn shrink_effet(snake: &mut Snake) {
        if snake.body.len() > 3 {
            snake.body.pop_front();
        }
    }
}
