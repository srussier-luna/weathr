use super::roamer::Roamer;
use crate::animation::lore::Choices;
use crossterm::style::Color;
use rand::prelude::*;
use std::ops::Range;

pub const WIDTH: u16 = 8;
pub const FROM_ABOVE_WIDTH: u16 = 6;
const WALK_SPEED: f32 = 0.05;
const GRAZING_FRAMES: Range<u16> = 150..450;
const NIBBLE_FRAMES: u32 = 20;
pub const STANDING_RIGHT: [&str; 3] = ["     )) ", "\\____/o>", " ||  || "];
const GRAZING_RIGHT: [&str; 3] = ["        ", "\\_____))", " ||  ||o"];
const STANDING_LEFT: [&str; 3] = [" ((     ", "<o\\____/", " ||  || "];
const GRAZING_LEFT: [&str; 3] = ["        ", "((_____/", "o||  || "];
/// Column of the neck on the body row, where the bell or the ribbon hangs.
const NECK_RIGHT: u16 = 5;
const NECK_LEFT: u16 = 2;
const FROM_ABOVE_RIGHT: &str = "(===)o";
const FROM_ABOVE_LEFT: &str = "o(===)";
const NECK_FROM_ABOVE_RIGHT: u16 = 4;
const NECK_FROM_ABOVE_LEFT: u16 = 1;
pub const COAT: Color = Color::Rgb {
    r: 232,
    g: 226,
    b: 210,
};
const BELL: Color = Color::Rgb {
    r: 240,
    g: 195,
    b: 40,
};
const RIBBON: Color = Color::Rgb {
    r: 230,
    g: 70,
    b: 120,
};

/// What the goat wears at the neck, from its Question; nothing unanswered.
pub fn collar(choices: &Choices) -> Option<(char, Color)> {
    if choices.goat_bell {
        Some(('o', BELL))
    } else if choices.goat_ribbon {
        Some(('~', RIBBON))
    } else {
        None
    }
}

pub struct Goat {
    roamer: Roamer,
}

impl Goat {
    pub fn new(rng: &mut impl Rng) -> Self {
        Self {
            roamer: Roamer::new(rng),
        }
    }

    pub fn update(&mut self, span: u16, rng: &mut impl Rng) {
        self.roamer
            .update(WALK_SPEED / f32::from(span.max(1)), GRAZING_FRAMES, rng);
    }

    pub fn spot(&self) -> f32 {
        self.roamer.spot()
    }

    pub fn sprite(&self) -> [&'static str; 3] {
        match (
            self.roamer.is_facing_left(),
            self.roamer.is_head_down(NIBBLE_FRAMES),
        ) {
            (false, false) => STANDING_RIGHT,
            (false, true) => GRAZING_RIGHT,
            (true, false) => STANDING_LEFT,
            (true, true) => GRAZING_LEFT,
        }
    }

    /// Column of the neck from the goat's left edge, on its body row.
    pub fn neck(&self) -> u16 {
        if self.roamer.is_facing_left() {
            NECK_LEFT
        } else {
            NECK_RIGHT
        }
    }

    pub fn seen_from_above(&self) -> (&'static str, u16) {
        if self.roamer.is_facing_left() {
            (FROM_ABOVE_LEFT, NECK_FROM_ABOVE_LEFT)
        } else {
            (FROM_ABOVE_RIGHT, NECK_FROM_ABOVE_RIGHT)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn test_every_pose_is_as_wide_as_the_goat() {
        let rows = [STANDING_RIGHT, GRAZING_RIGHT, STANDING_LEFT, GRAZING_LEFT];
        for row in rows.into_iter().flatten() {
            assert_eq!(row.chars().count(), WIDTH as usize, "{row}");
        }
        for row in [FROM_ABOVE_LEFT, FROM_ABOVE_RIGHT] {
            assert_eq!(row.chars().count(), FROM_ABOVE_WIDTH as usize);
        }
    }

    #[test]
    fn test_collar_follows_its_answer_and_defaults_to_none() {
        let collar_for = |answer: Option<u8>| {
            let answers: BTreeMap<String, u8> = answer
                .map(|option| ("goat_bell".to_string(), option))
                .into_iter()
                .collect();
            collar(&Choices::from_answers(&answers))
        };
        assert_eq!(collar_for(None), None);
        assert_eq!(collar_for(Some(1)), Some(('o', BELL)));
        assert_eq!(collar_for(Some(2)), Some(('~', RIBBON)));
    }
}
