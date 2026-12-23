use rand::seq::IndexedRandom;
use sdl3::pixels::Color;

use std::ops::Range;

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
            AppleType::Shrink => Color::RGB(160, 187, 32),
        }
    }
}

impl AppleType {
    pub fn rand() -> AppleType {
        //*[AppleType::Classic, AppleType::Reverse, AppleType::Shrink].choose(&mut rand::rng()).unwrap()
        AppleType::Classic
    }
}

impl Apple {
    pub fn rand(r_x: Range<i32>, r_y: Range<i32>) -> Apple {
        Apple {
            pos: Vec2::rand(r_x, r_y),
            kind: AppleType::rand(),
        }
    }

    pub fn eaten_by(&self, snake: &mut Snake) -> () {
        match self.kind {
            AppleType::Classic => Self::classic_effect(snake),
            // AppleType::Warp => Self::classic_effect(snake),
            AppleType::Reverse => Self::reverse_effet(snake),
            AppleType::Shrink => Self::shrink_effet(snake),
        }
    }

    pub fn classic_effect(snake: &mut Snake) {
        if snake.pos.iter().filter(|pos| *pos == snake.pos.front().unwrap()).count() == 1 {
            snake.pos.push_front(*snake.pos.front().unwrap());
        } else {
            snake.pos.push_front(Vec2 { x: i32::MIN, y: i32::MIN }); // That specific position is now cursed and if we end up making an infinite world mode, player might suffer unpredictable consequences for going there
        }
    }

    // fn warp_effect(snake: &mut Snake) {
    //     snake.pos.back_mut().unwrap().x = 5;
    // }

    pub fn reverse_effet(snake: &mut Snake) {
        snake.pos.make_contiguous().reverse();
    }

    pub fn shrink_effet(snake: &mut Snake) {
        snake.pos.pop_front();
    }
}
