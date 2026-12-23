use sdl3::pixels::Color;

use crate::snake::*;

enum AppleType {
    Classic,
    // Warp, // Need AppState or similar, can't be cleanly implemented without Callback API
    Reverse,
    Shrink,
}

struct Apple {
    pos: Vec2,
    kind: AppleType, // Make it "AppleKind" instead?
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

impl Apple {
    fn eaten_by(&self, snake: &mut Snake) -> () {
        match self.kind {
            AppleType::Classic => Self::classic_effect(snake),
            // AppleType::Warp => Self::classic_effect(snake),
            AppleType::Reverse => Self::reverse_effet(snake),
            AppleType::Shrink => Self::shrink_effet(snake),
        }
    }

    fn classic_effect(snake: &mut Snake) {
        snake.pos.push_front(*snake.pos.front().unwrap());
    }

    // fn warp_effect(snake: &mut Snake) {
    //     snake.pos.back_mut().unwrap().x = 5;
    // }

    fn reverse_effet(snake: &mut Snake) {
        snake.pos.make_contiguous().reverse();
    }

    fn shrink_effet(snake: &mut Snake) {
        snake.pos.pop_front();
    }
}
