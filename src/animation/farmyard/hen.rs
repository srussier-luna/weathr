use super::roamer::Roamer;
use crossterm::style::Color;
use rand::prelude::*;
use std::ops::Range;

pub const WIDTH: u16 = 6;
pub const FROM_ABOVE_WIDTH: u16 = 2;
const WALK_SPEED: f32 = 0.08;
const PECKING_FRAMES: Range<u16> = 60..240;
const PECK_FRAMES: u32 = 12;

struct Poses {
    right: [&'static str; 3],
    pecking_right: [&'static str; 3],
    left: [&'static str; 3],
    pecking_left: [&'static str; 3],
}

const HEN: Poses = Poses {
    right: ["   o> ", "\\(__) ", "  ||  "],
    pecking_right: ["      ", "\\(__)o", "  ||  "],
    left: [" <o   ", " (__)/", "  ||  "],
    pecking_left: ["      ", "o(__)/", "  ||  "],
};
const ROOSTER: Poses = Poses {
    right: ["  ^o> ", "{(__) ", "  ||  "],
    pecking_right: ["      ", "{(__)o", "  ||  "],
    left: [" <o^  ", " (__)}", "  ||  "],
    pecking_left: ["      ", "o(__)}", "  ||  "],
};
const FROM_ABOVE_RIGHT: &str = "@>";
const FROM_ABOVE_LEFT: &str = "<@";

pub const WHITE: Color = Color::Rgb {
    r: 240,
    g: 238,
    b: 225,
};
const RUSSET: Color = Color::Rgb {
    r: 200,
    g: 110,
    b: 50,
};
const SPECKLED: Color = Color::Rgb {
    r: 165,
    g: 150,
    b: 130,
};
const ROOSTER_RED: Color = Color::Rgb {
    r: 215,
    g: 60,
    b: 35,
};
pub const STANDING: [&str; 3] = HEN.right;
pub const COUNT: usize = COLORS.len();
const COLORS: [Color; 3] = [WHITE, RUSSET, SPECKLED];
/// The hens seen through the poulailler's hatch.
pub const INSIDE: Color = WHITE;

/// One of the three hens, or the rooster when the player wanted one.
pub struct Hen {
    roamer: Roamer,
    color: Color,
    is_rooster: bool,
}

impl Hen {
    /// The first `COUNT` are hens, the next one the rooster.
    pub fn new(index: usize, rng: &mut impl Rng) -> Self {
        Self {
            roamer: Roamer::new(rng),
            color: COLORS.get(index).copied().unwrap_or(ROOSTER_RED),
            is_rooster: index >= COUNT,
        }
    }

    pub fn update(&mut self, span: u16, rng: &mut impl Rng) {
        self.roamer
            .update(WALK_SPEED / f32::from(span.max(1)), PECKING_FRAMES, rng);
    }

    pub fn spot(&self) -> f32 {
        self.roamer.spot()
    }

    pub fn color(&self) -> Color {
        self.color
    }

    #[cfg(test)]
    pub fn is_rooster(&self) -> bool {
        self.is_rooster
    }

    pub fn sprite(&self) -> [&'static str; 3] {
        let poses = if self.is_rooster { &ROOSTER } else { &HEN };
        match (
            self.roamer.is_facing_left(),
            self.roamer.is_head_down(PECK_FRAMES),
        ) {
            (false, false) => poses.right,
            (false, true) => poses.pecking_right,
            (true, false) => poses.left,
            (true, true) => poses.pecking_left,
        }
    }

    pub fn seen_from_above(&self) -> &'static str {
        if self.roamer.is_facing_left() {
            FROM_ABOVE_LEFT
        } else {
            FROM_ABOVE_RIGHT
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_pose_is_as_wide_as_a_hen() {
        for poses in [HEN, ROOSTER] {
            let rows = [
                poses.right,
                poses.pecking_right,
                poses.left,
                poses.pecking_left,
            ];
            for row in rows.into_iter().flatten() {
                assert_eq!(row.chars().count(), WIDTH as usize, "{row}");
            }
        }
        for row in [FROM_ABOVE_LEFT, FROM_ABOVE_RIGHT] {
            assert_eq!(row.chars().count(), FROM_ABOVE_WIDTH as usize);
        }
    }

    #[test]
    fn test_rooster_comes_after_the_three_hens() {
        let mut rng = StdRng::seed_from_u64(3);
        let birds: Vec<Hen> = (0..=COUNT).map(|index| Hen::new(index, &mut rng)).collect();
        assert!(birds[..COUNT].iter().all(|bird| !bird.is_rooster()));
        assert!(birds[COUNT].is_rooster());
        assert_eq!(birds[COUNT].color(), ROOSTER_RED);
    }
}
