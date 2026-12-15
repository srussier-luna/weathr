use crate::animation::garden::{self, GardenLayout};
use crate::render::TerminalRenderer;
use crate::scene::decorations::{ARCANE_VIOLET, VIOLET_MAILBOX_WIDTH, violet_mailbox_at};
use crossterm::style::Color;
use std::io;
use std::ops::Range;

const SPEED: f32 = 0.5;
const MAGE: [&str; 4] = ["      /*\\", "     /___\\", "     (o.o)", "     \\vvv/"];
const BROOM: &str = "}}}==     ====-";
const WAND: [&str; 3] = ["            *", "           /", "          /"];
pub(super) const SPRITE_WIDTH: f32 = 15.0;
pub(super) const BEARD_COLUMN: u16 = 7;
const SPARKLE_ROWS: u16 = 2;
const SPARKLE_MARGIN: u16 = 2;
const SPARKLE_CHANCE: f32 = 0.35;
const SPARKLE_FRAMES: u16 = 5;
const SPARKLES: [char; 4] = ['*', '+', '.', '\''];
const BROOM_BROWN: Color = Color::Rgb {
    r: 150,
    g: 100,
    b: 50,
};
const SPARKLE_GLOW: Color = Color::Rgb {
    r: 225,
    g: 190,
    b: 255,
};
const TURQUOISE: Color = Color::Rgb {
    r: 64,
    g: 224,
    b: 208,
};

/// What the garden needs from the Arcanes: whether one waits to be read (turquoise flag) and
/// whether the Arcano-Facteur is by the violet mailbox tonight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round {
    pub is_arcane_waiting: bool,
    pub is_postman_here: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flight {
    Waiting,
    Arriving,
    Casting(u16),
    Leaving,
}

pub struct ArcanoPostman {
    flight: Flight,
    x: f32,
    round: Option<Round>,
}

pub(super) fn violet_mailbox(layout: &GardenLayout) -> Option<(u16, u16)> {
    let mailbox_x = layout.plan.mailbox_x?;
    Some(violet_mailbox_at(mailbox_x, layout.horizon_y))
}

pub(super) fn stop_x(mailbox_x: u16) -> f32 {
    (f32::from(mailbox_x + VIOLET_MAILBOX_WIDTH / 2) - f32::from(BEARD_COLUMN)).max(0.0)
}

pub(super) fn altitude(mailbox_y: u16) -> u16 {
    mailbox_y.saturating_sub(SPARKLE_ROWS + MAGE.len() as u16)
}

impl ArcanoPostman {
    pub fn new() -> Self {
        Self {
            flight: Flight::Waiting,
            x: -SPRITE_WIDTH,
            round: None,
        }
    }

    pub fn set_round(&mut self, round: Option<Round>) {
        self.round = round;
    }

    fn hides_flag(&self) -> bool {
        matches!(self.flight, Flight::Arriving | Flight::Casting(_))
    }

    pub fn update(&mut self, layout: &GardenLayout) {
        let (Some(round), Some((mailbox_x, _))) = (self.round, violet_mailbox(layout)) else {
            self.flight = Flight::Waiting;
            return;
        };
        let stop_x = stop_x(mailbox_x);
        let is_called = round.is_postman_here;

        self.flight = match self.flight {
            Flight::Waiting if is_called => {
                self.x = -SPRITE_WIDTH;
                Flight::Arriving
            }
            Flight::Waiting => Flight::Waiting,
            Flight::Arriving if is_called && self.x + SPEED < stop_x => {
                self.x += SPEED;
                Flight::Arriving
            }
            Flight::Arriving if is_called => {
                self.x = stop_x;
                Flight::Casting(0)
            }
            Flight::Casting(elapsed) if is_called => Flight::Casting(elapsed.wrapping_add(1)),
            Flight::Arriving | Flight::Casting(_) => Flight::Leaving,
            Flight::Leaving if self.x <= f32::from(layout.width) => {
                self.x += SPEED;
                Flight::Leaving
            }
            Flight::Leaving => Flight::Waiting,
        };
    }

    pub fn render(&self, renderer: &mut TerminalRenderer, layout: &GardenLayout) -> io::Result<()> {
        let (Some(round), Some((mailbox_x, mailbox_y))) = (self.round, violet_mailbox(layout))
        else {
            return Ok(());
        };

        if round.is_arcane_waiting && !self.hides_flag() {
            let flag_x = mailbox_x + VIOLET_MAILBOX_WIDTH;
            renderer.render_char(flag_x, mailbox_y, '>', TURQUOISE)?;
            renderer.render_char(flag_x, mailbox_y + 1, '|', TURQUOISE)?;
        }

        if self.flight == Flight::Waiting {
            return Ok(());
        }

        let casting = match self.flight {
            Flight::Casting(elapsed) => Some(elapsed),
            _ => None,
        };
        draw_mage(
            renderer,
            self.x.round() as i32,
            (mailbox_x, mailbox_y),
            casting,
        )
    }
}

pub(super) fn draw_mage(
    renderer: &mut TerminalRenderer,
    x: i32,
    (mailbox_x, mailbox_y): (u16, u16),
    casting: Option<u16>,
) -> io::Result<()> {
    let y = altitude(mailbox_y);
    let broom_y = y + MAGE.len() as u16 - 1;
    garden::draw_clipped(renderer, x, broom_y, &[BROOM], BROOM_BROWN)?;
    garden::draw_clipped(renderer, x, y, &MAGE, ARCANE_VIOLET)?;

    if let Some(elapsed) = casting {
        garden::draw_clipped(renderer, x, y, &WAND, ARCANE_VIOLET)?;
        render_sparkles(
            renderer,
            mailbox_x.saturating_sub(SPARKLE_MARGIN)
                ..mailbox_x + VIOLET_MAILBOX_WIDTH + SPARKLE_MARGIN,
            mailbox_y.saturating_sub(SPARKLE_ROWS)..mailbox_y,
            SPARKLE_CHANCE,
            elapsed,
        )?;
    }
    Ok(())
}

pub(super) fn render_sparkles(
    renderer: &mut TerminalRenderer,
    columns: Range<u16>,
    rows: Range<u16>,
    chance: f32,
    elapsed: u16,
) -> io::Result<()> {
    let seed = u32::from(elapsed / SPARKLE_FRAMES);
    for row in rows {
        for column in columns.clone() {
            let roll = garden::scatter(column.wrapping_add(row.wrapping_mul(columns.end)), seed);
            if roll < chance {
                let sparkle = SPARKLES[(roll * 100.0) as usize % SPARKLES.len()];
                let color = if roll < chance / 2.0 {
                    ARCANE_VIOLET
                } else {
                    SPARKLE_GLOW
                };
                renderer.render_char(column, row, sparkle, color)?;
            }
        }
    }
    Ok(())
}

impl Default for ArcanoPostman {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::tree::Growth;

    fn layout() -> GardenLayout {
        GardenLayout::new(80, 24, Growth::Full)
    }

    fn called(is_postman_here: bool) -> Option<Round> {
        Some(Round {
            is_arcane_waiting: true,
            is_postman_here,
        })
    }

    fn fly_until_not(mage: &mut ArcanoPostman, flight: Flight) {
        for _ in 0..1000 {
            if mage.flight != flight {
                return;
            }
            mage.update(&layout());
        }
    }

    #[test]
    fn test_stays_home_while_the_secret_is_locked_or_nothing_waits() {
        let mut mage = ArcanoPostman::new();
        mage.update(&layout());
        assert_eq!(mage.flight, Flight::Waiting);
        mage.set_round(called(false));
        mage.update(&layout());
        assert_eq!(mage.flight, Flight::Waiting);
    }

    #[test]
    fn test_comes_at_once_and_stays_while_he_is_here() {
        let layout = layout();
        let (mailbox_x, mailbox_y) = violet_mailbox(&layout).unwrap();
        let mut mage = ArcanoPostman::new();
        mage.set_round(called(true));
        mage.update(&layout);
        assert_eq!(mage.flight, Flight::Arriving);
        assert!(mage.hides_flag());
        fly_until_not(&mut mage, Flight::Arriving);
        assert_eq!(mage.flight, Flight::Casting(0));
        assert_eq!(mage.x, stop_x(mailbox_x));
        assert!(altitude(mailbox_y) + (MAGE.len() as u16) < mailbox_y);

        for _ in 0..10_000 {
            mage.update(&layout);
        }
        assert!(matches!(mage.flight, Flight::Casting(_)));
        assert_eq!(mage.x, stop_x(mailbox_x));

        mage.set_round(called(false));
        mage.update(&layout);
        assert_eq!(mage.flight, Flight::Leaving);
        assert!(!mage.hides_flag());
        fly_until_not(&mut mage, Flight::Leaving);
        assert_eq!(mage.flight, Flight::Waiting);
    }

    #[test]
    fn test_turns_back_if_he_is_gone_before_he_lands() {
        let mut mage = ArcanoPostman::new();
        mage.set_round(called(true));
        mage.update(&layout());
        mage.set_round(called(false));
        mage.update(&layout());
        assert_eq!(mage.flight, Flight::Leaving);
    }

    #[test]
    fn test_sprite_fits_its_width() {
        let widest = MAGE
            .iter()
            .chain(&WAND)
            .chain(&[BROOM])
            .map(|row| row.chars().count())
            .max()
            .unwrap();
        assert_eq!(widest as f32, SPRITE_WIDTH);
    }
}
