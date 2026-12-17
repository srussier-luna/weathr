use crate::animation::garden::{self, Blink, Bubble, GardenLayout};
use crate::animation::lore::Unlocks;
use crate::render::TerminalRenderer;
use crate::scene::tree::Tree;
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use rand::prelude::*;
use std::io;

pub const HEAD: &str = "(o,o)";
pub const BODY: &str = "( : )";
pub const FEATHERS: Color = Color::Rgb {
    r: 160,
    g: 120,
    b: 80,
};
const BRANCH: Color = Color::Rgb {
    r: 110,
    g: 75,
    b: 40,
};

pub struct Owl {
    blink: Blink,
    hoot: Bubble,
    is_staring: bool,
}

impl Owl {
    pub fn new() -> Self {
        Self {
            blink: Blink::new(),
            hoot: Bubble::new(),
            is_staring: false,
        }
    }

    pub fn set_staring(&mut self, is_staring: bool) {
        self.is_staring = is_staring;
    }

    pub fn update(&mut self, conditions: &WeatherConditions, rng: &mut impl Rng) {
        if conditions.is_day {
            self.hoot.hide();
            return;
        }

        self.blink.update(rng.random_range(90..240));
        self.hoot.update(0.002, 45, rng.random::<f32>());
    }

    pub fn render(
        &self,
        renderer: &mut TerminalRenderer,
        layout: &GardenLayout,
        conditions: &WeatherConditions,
        unlocks: &Unlocks,
    ) -> io::Result<()> {
        let Some(tree) = layout.plan.tree else {
            return Ok(());
        };
        if conditions.is_day {
            return Ok(());
        }

        let (x, y) = Self::perch(&tree);
        let is_closed = self.blink.is_closed() && !self.is_staring;
        let (head, eye) = if self.is_staring {
            ("(O,O)", 'O')
        } else if is_closed {
            ("(-,-)", '-')
        } else {
            (HEAD, 'o')
        };

        let owls = if unlocks.owl_friend {
            vec![x, x + 6]
        } else {
            vec![x]
        };
        for owl_x in owls {
            garden::draw_solid(renderer, owl_x, y, &[head, BODY], FEATHERS)?;
            garden::draw_solid(renderer, owl_x, y + 2, &["-\"-\"-"], BRANCH)?;
            if !is_closed {
                renderer.render_char(owl_x + 1, y, eye, Color::Yellow)?;
                renderer.render_char(owl_x + 3, y, eye, Color::Yellow)?;
            }
        }

        if self.hoot.is_visible() && !unlocks.choices.owl_silent {
            garden::draw_solid(renderer, x, y.saturating_sub(2), &["Hou!"], Color::White)?;
        }
        Ok(())
    }

    pub fn head(
        &self,
        layout: &GardenLayout,
        conditions: &WeatherConditions,
    ) -> Option<(u16, u16)> {
        let tree = layout.plan.tree.filter(|_| !conditions.is_day)?;
        let (x, y) = Self::perch(&tree);
        Some((x + 2, y))
    }

    fn perch(tree: &Tree) -> (u16, u16) {
        (
            tree.center_x() - 2,
            tree.top_y + (tree.canopy_height / 2).saturating_sub(1),
        )
    }
}

impl Default for Owl {
    fn default() -> Self {
        Self::new()
    }
}
