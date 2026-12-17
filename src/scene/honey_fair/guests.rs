use crate::animation::farmyard::{goat, hen};
use crate::animation::garden;
use crate::animation::lore::Unlocks;
use crate::animation::neighbours_party::{self, Look, Neighbour};
use crate::animation::{cat, dog, duck, frog, reindeer, snail, squirrel};
use crate::render::TerminalRenderer;
use crate::scene::potager::lit;
use crossterm::style::Color;
use std::io;

const FIGURE_WIDTH: u16 = 3;
const SUITCASE: [&str; 2] = [" n ", "[_]"];
const SUITCASE_GAP: u16 = 1;
const CAT: [&str; 2] = [cat::EARS, cat::FACE];
const DOG: [&str; 5] = [
    dog::BODY_RIGHT[0],
    dog::BODY_RIGHT[1],
    dog::BODY_RIGHT[2],
    dog::LEGS_RIGHT[0],
    dog::LEGS_RIGHT[1],
];
const SNAIL_SIZE: (u16, u16) = (6, 2);
const DUCK_BEAK: u16 = 4;
const HONEY: Color = Color::Rgb {
    r: 235,
    g: 170,
    b: 40,
};
const LEATHER: Color = Color::Rgb {
    r: 140,
    g: 85,
    b: 40,
};
const TRAVEL_COAT: Color = Color::Rgb {
    r: 70,
    g: 120,
    b: 80,
};

/// Nadia and Claire, who throw the fête at their house.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Nadia,
    Claire,
}

/// The Habitants who come along, as drawn in the garden. The owl sits on
/// the house instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habitant {
    Cat,
    Dog,
    Duck,
    Frog,
    Snail,
    Squirrel,
    Hen,
    Goat,
    Reindeer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guest {
    Host(Host),
    Voisin(Neighbour),
    Habitant(Habitant),
    /// Back from his travels, suitcase at his feet.
    Sam,
}

/// Arrived Habitants, in the order they stand in line.
pub fn habitants(unlocks: &Unlocks, has_reindeer: bool) -> Vec<Habitant> {
    [
        (unlocks.cat, Habitant::Cat),
        (unlocks.dog, Habitant::Dog),
        (unlocks.duck, Habitant::Duck),
        (unlocks.frog, Habitant::Frog),
        (unlocks.snail, Habitant::Snail),
        (unlocks.squirrel, Habitant::Squirrel),
        (unlocks.hens, Habitant::Hen),
        (unlocks.goat, Habitant::Goat),
        (has_reindeer, Habitant::Reindeer),
    ]
    .into_iter()
    .filter_map(|(has_arrived, habitant)| has_arrived.then_some(habitant))
    .collect()
}

impl Habitant {
    /// Lines and colour of its garden sprite. The snail, in two colours,
    /// draws itself.
    fn sprite(self) -> Option<(&'static [&'static str], Color)> {
        match self {
            Habitant::Cat => Some((&CAT, cat::DAY_FUR)),
            Habitant::Dog => Some((&DOG, dog::DOG_FUR)),
            Habitant::Duck => Some((&duck::DUCK_RIGHT, Color::White)),
            Habitant::Frog => Some((&frog::SPRITE, Color::Green)),
            Habitant::Snail => None,
            Habitant::Squirrel => Some((&squirrel::SPRITE_RIGHT, squirrel::FUR)),
            Habitant::Hen => Some((&hen::STANDING, hen::WHITE)),
            Habitant::Goat => Some((&goat::STANDING_RIGHT, goat::COAT)),
            Habitant::Reindeer => Some((&reindeer::STANDING_RIGHT, reindeer::DAY_FUR)),
        }
    }

    fn size(self) -> (u16, u16) {
        match self.sprite() {
            Some((lines, _)) => {
                let width = lines.iter().map(|line| line.chars().count()).max();
                (width.unwrap_or_default() as u16, lines.len() as u16)
            }
            None => SNAIL_SIZE,
        }
    }

    fn render(
        self,
        renderer: &mut TerminalRenderer,
        x: u16,
        base_y: u16,
        is_day: bool,
    ) -> io::Result<()> {
        let (_, height) = self.size();
        let y = (base_y + 1).saturating_sub(height);
        let Some((lines, color)) = self.sprite() else {
            return snail::draw(renderer, x, y);
        };
        garden::draw_solid(renderer, x, y, lines, lit(color, is_day))?;
        if self == Habitant::Duck {
            renderer.render_char(x + DUCK_BEAK, y, '>', duck::BEAK_COLOR)?;
        }
        Ok(())
    }
}

fn host_look(host: Host) -> Look {
    match host {
        Host::Nadia => Look {
            hat: Some(('^', HONEY)),
            body: [HONEY; 3],
        },
        Host::Claire => Look {
            hat: Some(('#', Color::White)),
            body: [Color::White; 3],
        },
    }
}

const SAM: Look = Look {
    hat: Some(('~', LEATHER)),
    body: [TRAVEL_COAT; 3],
};

impl Guest {
    pub fn width(self) -> u16 {
        match self {
            Guest::Host(_) | Guest::Voisin(_) => FIGURE_WIDTH,
            Guest::Sam => FIGURE_WIDTH + SUITCASE_GAP + SUITCASE[1].len() as u16,
            Guest::Habitant(habitant) => habitant.size().0,
        }
    }

    /// Draws the guest standing with its feet on row `base_y`.
    pub fn render(
        self,
        renderer: &mut TerminalRenderer,
        x: u16,
        base_y: u16,
        is_day: bool,
    ) -> io::Result<()> {
        let ground_y = base_y + 1;
        match self {
            Guest::Host(host) => {
                neighbours_party::render_guest(renderer, x, ground_y, &host_look(host))
            }
            Guest::Voisin(neighbour) => neighbours_party::render_guest(
                renderer,
                x,
                ground_y,
                &neighbours_party::look(neighbour),
            ),
            Guest::Sam => {
                neighbours_party::render_guest(renderer, x, ground_y, &SAM)?;
                let suitcase_y = ground_y.saturating_sub(SUITCASE.len() as u16);
                garden::draw_solid(
                    renderer,
                    x + FIGURE_WIDTH + SUITCASE_GAP,
                    suitcase_y,
                    &SUITCASE,
                    LEATHER,
                )
            }
            Guest::Habitant(habitant) => habitant.render(renderer, x, base_y, is_day),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_arrived_habitants_come() {
        assert!(habitants(&Unlocks::default(), false).is_empty());
        let unlocks = Unlocks {
            cat: true,
            goat: true,
            ..Unlocks::default()
        };
        assert_eq!(
            habitants(&unlocks, true),
            [Habitant::Cat, Habitant::Goat, Habitant::Reindeer]
        );
    }

    #[test]
    fn test_every_habitant_comes_once_all_arrived() {
        let all = habitants(&Unlocks::default().with_every_habitant(), true);
        assert_eq!(all.len(), 9);
    }

    #[test]
    fn test_habitants_keep_their_garden_size() {
        assert_eq!(Habitant::Dog.size(), (11, 5));
        assert_eq!(Habitant::Cat.size(), (7, 2));
        assert_eq!(Habitant::Goat.size(), (goat::WIDTH, 3));
        assert_eq!(Habitant::Hen.size(), (hen::WIDTH, 3));
    }

    #[test]
    fn test_sam_comes_with_his_suitcase() {
        assert!(Guest::Sam.width() > Guest::Voisin(Neighbour::Paulo).width());
    }
}
