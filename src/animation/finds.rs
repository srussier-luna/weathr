use crate::animation::garden::GardenLayout;
use crate::animation::lore::Unlocks;
use crate::render::TerminalRenderer;
use crate::scene::river::{River, Stretch};
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use rand::prelude::*;
use std::io;

const BOTTLE_SPEED: f32 = 1.0 / 75.0;
const FIRST_OBJECT_WAIT: u32 = 1800;
const FIRST_BOTTLE_WAIT: u32 = 1200;
const POND_BOTTLE_DEPTH: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bottle {
    Drifting(f32),
    InPond,
}

pub struct Finds {
    object_x: Option<u16>,
    object_wait: u32,
    bottle: Option<Bottle>,
    bottle_wait: u32,
    has_objects_left: bool,
    has_bottles_left: bool,
    frame: u32,
}

impl Finds {
    pub fn new() -> Self {
        Self {
            object_x: None,
            object_wait: FIRST_OBJECT_WAIT,
            bottle: None,
            bottle_wait: FIRST_BOTTLE_WAIT,
            has_objects_left: true,
            has_bottles_left: true,
            frame: 0,
        }
    }

    pub fn set_remaining(&mut self, has_objects_left: bool, has_bottles_left: bool) {
        self.has_objects_left = has_objects_left;
        self.has_bottles_left = has_bottles_left;
    }

    pub fn has_object(&self) -> bool {
        self.object_x.is_some()
    }

    pub fn has_bottle(&self) -> bool {
        self.bottle.is_some()
    }

    pub fn take_object(&mut self, rng: &mut impl Rng) -> bool {
        let taken = self.object_x.take().is_some();
        if taken {
            self.object_wait = rng.random_range(18000..54000);
        }
        taken
    }

    pub fn take_bottle(&mut self, rng: &mut impl Rng) -> bool {
        let taken = self.bottle.take().is_some();
        if taken {
            self.bottle_wait = rng.random_range(27000..81000);
        }
        taken
    }

    pub fn update(
        &mut self,
        layout: &GardenLayout,
        conditions: &WeatherConditions,
        unlocks: &Unlocks,
        river: &River,
        is_frozen: bool,
        rng: &mut impl Rng,
    ) {
        self.frame = self.frame.wrapping_add(1);
        let width = layout.width;

        if unlocks.found_objects && self.has_objects_left && conditions.is_day {
            if self.object_x.is_none() {
                if self.object_wait > 0 {
                    self.object_wait -= 1;
                } else if width > 6 {
                    self.object_x = Some(rng.random_range(2..width - 3));
                }
            }
        } else {
            self.object_x = None;
        }

        if !unlocks.bottles || !self.has_bottles_left || is_frozen {
            self.bottle = None;
            return;
        }
        match self.bottle {
            Some(Bottle::Drifting(position)) if position >= river.stretch_count() as f32 => {
                self.bottle = Some(Bottle::InPond);
            }
            Some(Bottle::Drifting(position)) => {
                self.bottle = Some(Bottle::Drifting(position + BOTTLE_SPEED));
            }
            Some(Bottle::InPond) => {}
            None if self.bottle_wait > 0 => self.bottle_wait -= 1,
            None => self.bottle = Some(Bottle::Drifting(0.0)),
        }
    }

    pub fn render_object(
        &self,
        renderer: &mut TerminalRenderer,
        layout: &GardenLayout,
    ) -> io::Result<()> {
        for (x, y, ch, color) in self.object_cells(layout.horizon_y).into_iter().flatten() {
            renderer.render_char(x, y, ch, color)?;
        }
        Ok(())
    }

    fn object_cells(&self, horizon_y: u16) -> Option<[(u16, u16, char, Color); 2]> {
        let x = self.object_x?;
        let color = if (self.frame / 10) % 2 == 0 {
            Color::Yellow
        } else {
            Color::White
        };
        Some([(x, horizon_y, '?', color), (x, horizon_y + 1, 'R', color)])
    }

    pub fn render_bottle(&self, renderer: &mut TerminalRenderer, river: &River) -> io::Result<()> {
        let stretch = match self.bottle {
            Some(Bottle::Drifting(position)) => river.stretch(position as usize),
            Some(Bottle::InPond) => {
                let (y, span) = river.pond_row(POND_BOTTLE_DEPTH);
                Some(Stretch {
                    x: span.start,
                    y,
                    width: span.len() as u16,
                })
            }
            None => None,
        };
        if let Some(stretch) = stretch {
            Self::render_bottle_at(renderer, river, stretch)?;
        }
        Ok(())
    }

    fn render_bottle_at(
        renderer: &mut TerminalRenderer,
        river: &River,
        stretch: Stretch,
    ) -> io::Result<()> {
        let sprite = match stretch.width {
            0 => return Ok(()),
            1 => "o",
            2 => "[]",
            _ => "=[]",
        };
        let start_x = stretch.x + (stretch.width - sprite.len() as u16) / 2;
        for (offset, ch) in sprite.chars().enumerate() {
            let x = start_x + offset as u16;
            if river.is_water(x, stretch.y) {
                renderer.render_char(x, stretch.y, ch, Color::Cyan)?;
            }
        }
        Ok(())
    }
}

impl Default for Finds {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::tree::Growth;
    use rand::rngs::StdRng;

    struct Garden {
        layout: GardenLayout,
        river: River,
        unlocks: Unlocks,
        rng: StdRng,
    }

    impl Garden {
        fn new() -> Self {
            let layout = GardenLayout::new(160, 40, Growth::Full);
            let river = River::new(layout.width, layout.horizon_y);
            Self {
                layout,
                river,
                unlocks: Unlocks {
                    bottles: true,
                    ..Unlocks::default()
                },
                rng: StdRng::seed_from_u64(207),
            }
        }

        fn tick(&mut self, finds: &mut Finds, is_frozen: bool) {
            finds.update(
                &self.layout,
                &WeatherConditions::default(),
                &self.unlocks,
                &self.river,
                is_frozen,
                &mut self.rng,
            );
        }

        fn drift_to_pond(&mut self, finds: &mut Finds) {
            finds.bottle = Some(Bottle::Drifting(self.river.stretch_count() as f32));
            self.tick(finds, false);
        }
    }

    #[test]
    fn test_missed_bottle_waits_in_pond() {
        let mut garden = Garden::new();
        let mut finds = Finds::new();
        garden.drift_to_pond(&mut finds);
        assert_eq!(finds.bottle, Some(Bottle::InPond));
        for _ in 0..1000 {
            garden.tick(&mut finds, false);
        }
        assert_eq!(finds.bottle, Some(Bottle::InPond));
        assert!(finds.has_bottle());
    }

    #[test]
    fn test_bottle_in_pond_pauses_next_bottle() {
        let mut garden = Garden::new();
        let mut finds = Finds::new();
        finds.bottle_wait = 5;
        garden.drift_to_pond(&mut finds);
        for _ in 0..100 {
            garden.tick(&mut finds, false);
        }
        assert_eq!(finds.bottle_wait, 5);
    }

    #[test]
    fn test_taking_bottle_from_pond_restarts_wait() {
        let mut garden = Garden::new();
        let mut finds = Finds::new();
        garden.drift_to_pond(&mut finds);
        assert!(finds.take_bottle(&mut garden.rng));
        assert!(!finds.has_bottle());
        assert!((27000..81000).contains(&finds.bottle_wait));
        garden.tick(&mut finds, false);
        assert!(finds.bottle.is_none());
    }

    #[test]
    fn test_frozen_river_clears_pond_bottle() {
        let mut garden = Garden::new();
        let mut finds = Finds::new();
        garden.drift_to_pond(&mut finds);
        garden.tick(&mut finds, true);
        assert!(finds.bottle.is_none());
    }

    #[test]
    fn test_no_bottles_left_clears_pond_bottle() {
        let mut garden = Garden::new();
        let mut finds = Finds::new();
        garden.drift_to_pond(&mut finds);
        finds.set_remaining(true, false);
        garden.tick(&mut finds, false);
        assert!(finds.bottle.is_none());
    }

    #[test]
    fn test_object_cells_put_blinking_r_below_question_mark() {
        let mut finds = Finds::new();
        finds.object_x = Some(12);

        for frame in [0, 10] {
            finds.frame = frame;
            let [question, letter] = finds.object_cells(20).unwrap();
            assert_eq!((question.0, question.1, question.2), (12, 20, '?'));
            assert_eq!((letter.0, letter.1, letter.2), (12, 21, 'R'));
            assert_eq!(question.3, letter.3);
        }

        finds.frame = 0;
        assert_eq!(finds.object_cells(20).unwrap()[1].3, Color::Yellow);
        finds.frame = 10;
        assert_eq!(finds.object_cells(20).unwrap()[1].3, Color::White);
    }

    #[test]
    fn test_object_cells_empty_without_object() {
        let finds = Finds::new();
        assert!(finds.object_cells(20).is_none());
    }
}
