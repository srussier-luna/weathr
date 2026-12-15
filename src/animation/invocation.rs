use crate::animation::arcane::{self, BEARD_COLUMN, SPRITE_WIDTH};
use crate::animation::garden::GardenLayout;
use crate::render::TerminalRenderer;
use crate::scene::decorations::draw_violet_mailbox;
use std::io;

const SKY_TOP: u16 = 2;
const SKY_SPARKLE_CHANCE: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    Hidden,
    Arriving(f32),
    Casting(u16),
    Hovering,
    Leaving(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Invocation {
    pub mage: Pose,
    pub sky_sparkles: Option<u16>,
    pub shows_violet_mailbox: bool,
}

impl Invocation {
    fn mage_x(&self, layout: &GardenLayout, mailbox_x: u16) -> Option<f32> {
        let stop_x = arcane::stop_x(mailbox_x);
        match self.mage {
            Pose::Hidden => None,
            Pose::Arriving(progress) => Some(-SPRITE_WIDTH + (stop_x + SPRITE_WIDTH) * progress),
            Pose::Casting(_) | Pose::Hovering => Some(stop_x),
            Pose::Leaving(progress) => Some(stop_x + (f32::from(layout.width) - stop_x) * progress),
        }
    }

    pub fn render_sky(
        &self,
        renderer: &mut TerminalRenderer,
        layout: &GardenLayout,
    ) -> io::Result<()> {
        let Some(elapsed) = self.sky_sparkles else {
            return Ok(());
        };
        arcane::render_sparkles(
            renderer,
            0..layout.width,
            SKY_TOP..layout.house_y,
            SKY_SPARKLE_CHANCE,
            elapsed,
        )
    }

    pub fn render(&self, renderer: &mut TerminalRenderer, layout: &GardenLayout) -> io::Result<()> {
        let Some(mailbox) = arcane::violet_mailbox(layout) else {
            return Ok(());
        };
        if self.shows_violet_mailbox {
            draw_violet_mailbox(renderer, mailbox)?;
        }
        let Some(x) = self.mage_x(layout, mailbox.0) else {
            return Ok(());
        };
        let casting = match self.mage {
            Pose::Casting(elapsed) => Some(elapsed),
            _ => None,
        };
        arcane::draw_mage(renderer, x.round() as i32, mailbox, casting)
    }

    pub fn head(&self, layout: &GardenLayout) -> Option<(u16, u16)> {
        let (mailbox_x, mailbox_y) = arcane::violet_mailbox(layout)?;
        let x = self.mage_x(layout, mailbox_x)?.round() as i32 + i32::from(BEARD_COLUMN);
        let x = u16::try_from(x).ok().filter(|x| *x < layout.width)?;
        Some((x, arcane::altitude(mailbox_y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::tree::Growth;

    fn layout() -> GardenLayout {
        GardenLayout::new(80, 24, Growth::Full)
    }

    fn at(mage: Pose) -> Invocation {
        Invocation {
            mage,
            sky_sparkles: None,
            shows_violet_mailbox: false,
        }
    }

    fn mage_x(mage: Pose) -> Option<f32> {
        let layout = layout();
        let (mailbox_x, _) = arcane::violet_mailbox(&layout).unwrap();
        at(mage).mage_x(&layout, mailbox_x)
    }

    #[test]
    fn test_mage_flies_in_from_the_left_and_stops_above_the_violet_mailbox() {
        let layout = layout();
        let (mailbox_x, _) = arcane::violet_mailbox(&layout).unwrap();
        let stop_x = arcane::stop_x(mailbox_x);
        assert_eq!(mage_x(Pose::Hidden), None);
        assert_eq!(mage_x(Pose::Arriving(0.0)), Some(-SPRITE_WIDTH));
        assert_eq!(mage_x(Pose::Arriving(1.0)), Some(stop_x));
        assert_eq!(mage_x(Pose::Casting(4)), Some(stop_x));
        assert_eq!(mage_x(Pose::Hovering), Some(stop_x));
    }

    #[test]
    fn test_mage_leaves_the_screen_on_the_right() {
        assert_eq!(mage_x(Pose::Leaving(1.0)), Some(f32::from(layout().width)));
        assert_eq!(at(Pose::Leaving(1.0)).head(&layout()), None);
    }

    #[test]
    fn test_hovering_mage_speaks_from_the_sky() {
        let layout = layout();
        let (x, y) = at(Pose::Hovering).head(&layout).unwrap();
        assert!(x < layout.width);
        assert!(y < layout.horizon_y);
        assert_eq!(at(Pose::Hidden).head(&layout), None);
    }
}
