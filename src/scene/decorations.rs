use crate::animation::garden;
use crate::holiday::Holiday;
use crate::render::TerminalRenderer;
use crate::scene::tree::{Growth, Tree};
use crossterm::style::Color;
use std::io;

pub const PINE_OFFSET: u16 = 18;
pub const PINE_WIDTH: u16 = 10;
pub const FENCE_GAP: u16 = 2;
const MAILBOX_WIDTH: u16 = 7;
const MAILBOX_DAY: Color = Color::Rgb {
    r: 255,
    g: 204,
    b: 0,
};
const MAILBOX_NIGHT: Color = Color::Rgb {
    r: 150,
    g: 120,
    b: 0,
};
const FENCE: [&str; 2] = ["|--|--|--|--|", "|  |  |  |  |"];
pub const FENCE_WIDTH: u16 = FENCE[0].len() as u16;
const MAILBOX: [&str; 3] = [" .--. ", "|____|", "  ||  "];
const VIOLET_MAILBOX: [&str; 2] = [".--.", "|__|"];
pub const VIOLET_MAILBOX_WIDTH: u16 = VIOLET_MAILBOX[1].len() as u16;
const VIOLET_MAILBOX_OFFSET: u16 = (MAILBOX[1].len() as u16 - VIOLET_MAILBOX_WIDTH) / 2;
pub const ARCANE_VIOLET: Color = Color::Rgb {
    r: 180,
    g: 90,
    b: 255,
};

pub fn violet_mailbox_at(mailbox_x: u16, horizon_y: u16) -> (u16, u16) {
    (
        mailbox_x + VIOLET_MAILBOX_OFFSET,
        horizon_y.saturating_sub((MAILBOX.len() + VIOLET_MAILBOX.len()) as u16),
    )
}

/// Column of the extra pine right of the house, when the terminal is wide
/// enough to show it whole.
pub fn pine_x(house_x: u16, house_width: u16, width: u16) -> Option<u16> {
    let x = house_x + house_width + PINE_OFFSET;
    (width > 120 && x + PINE_WIDTH < width).then_some(x)
}

pub fn draw_violet_mailbox(renderer: &mut TerminalRenderer, (x, y): (u16, u16)) -> io::Result<()> {
    garden::draw(renderer, x, y, &VIOLET_MAILBOX, ARCANE_VIOLET)
}

#[derive(Clone, Copy)]
pub struct GardenPlan {
    pub tree: Option<Tree>,
    pub mailbox_x: Option<u16>,
}

impl GardenPlan {
    pub fn new(house_x: u16, horizon_y: u16, growth: Growth) -> Self {
        Self {
            tree: Tree::grown(house_x, horizon_y, growth),
            mailbox_x: house_x.checked_sub(MAILBOX_WIDTH),
        }
    }
}

#[derive(Default)]
pub struct Decorations;

pub struct DecorationRenderConfig {
    pub horizon_y: u16,
    pub house_x: u16,
    pub house_width: u16,
    pub width: u16,
    pub is_day: bool,
    pub is_snowing: bool,
    pub holiday: Holiday,
    pub tree_growth: Growth,
    pub has_violet_mailbox: bool,
    pub is_tree_bare: bool,
}

impl Decorations {
    pub fn new() -> Self {
        Self
    }

    pub fn render(
        &self,
        renderer: &mut TerminalRenderer,
        config: &DecorationRenderConfig,
    ) -> io::Result<()> {
        let plan = GardenPlan::new(config.house_x, config.horizon_y, config.tree_growth);

        // Render Tree (Left of house)
        if let Some(tree) = plan.tree {
            tree.render(
                renderer,
                config.is_day,
                &config.holiday,
                config.is_snowing,
                config.is_tree_bare,
            )?;
        }

        // Render Fence (Right of house)
        let (fence_lines, fence_color) = self.get_fence(config.is_day);
        let fence_height = fence_lines.len() as u16;
        let fence_y = config.horizon_y.saturating_sub(fence_height); // Sitting on ground
        let fence_x = config.house_x + config.house_width + FENCE_GAP; // Slight gap

        if fence_x < config.width {
            for (i, line) in fence_lines.iter().enumerate() {
                for (j, ch) in line.chars().enumerate() {
                    if ch != ' ' {
                        renderer.render_char(
                            fence_x + j as u16,
                            fence_y + i as u16,
                            ch,
                            fence_color,
                        )?;
                    }
                }
            }
        }

        // Render Mailbox (On ground top level, left of tree)
        let (mailbox_lines, mailbox_color) = self.get_mailbox(config.is_day);
        let mailbox_height = mailbox_lines.len() as u16;
        let mailbox_y = config.horizon_y.saturating_sub(mailbox_height); // On ground top

        if let Some(mailbox_x) = plan.mailbox_x.filter(|x| *x < config.width) {
            for (i, line) in mailbox_lines.iter().enumerate() {
                for (j, ch) in line.chars().enumerate() {
                    if ch != ' ' {
                        renderer.render_char(
                            mailbox_x + j as u16,
                            mailbox_y + i as u16,
                            ch,
                            mailbox_color,
                        )?;
                    }
                }
            }
            if config.has_violet_mailbox {
                draw_violet_mailbox(renderer, violet_mailbox_at(mailbox_x, config.horizon_y))?;
            }
        }

        // Render Second Tree (Right of house, only if terminal is wide enough)
        if let Some(pine_x) = pine_x(config.house_x, config.house_width, config.width) {
            let (pine_lines, pine_color) = self.get_pine_tree(config.is_day);
            let pine_height = pine_lines.len() as u16;
            let pine_y = config.horizon_y.saturating_sub(pine_height);

            for (i, line) in pine_lines.iter().enumerate() {
                for (j, ch) in line.chars().enumerate() {
                    if ch != ' ' {
                        renderer.render_char(
                            pine_x + j as u16,
                            pine_y + i as u16,
                            ch,
                            pine_color,
                        )?;
                    }
                }
            }
        }

        Ok(())
    }

    fn get_fence(&self, is_day: bool) -> (Vec<&'static str>, Color) {
        (
            FENCE.to_vec(),
            if is_day { Color::White } else { Color::Grey },
        )
    }

    fn get_mailbox(&self, is_day: bool) -> (Vec<&'static str>, Color) {
        (
            MAILBOX.to_vec(),
            if is_day { MAILBOX_DAY } else { MAILBOX_NIGHT },
        )
    }

    fn get_pine_tree(&self, is_day: bool) -> (Vec<&'static str>, Color) {
        (
            vec![
                "    *    ",
                "   ***   ",
                "  *****  ",
                " ******* ",
                "   |||   ",
            ],
            if is_day {
                Color::DarkGreen
            } else {
                Color::Rgb { r: 0, g: 50, b: 0 }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_violet_mailbox_sits_centred_on_the_yellow_one() {
        let (mailbox_x, horizon_y) = (10, 20);
        let (x, y) = violet_mailbox_at(mailbox_x, horizon_y);
        assert_eq!(
            2 * x + VIOLET_MAILBOX_WIDTH,
            2 * mailbox_x + MAILBOX[1].len() as u16
        );
        assert_eq!(
            y + VIOLET_MAILBOX.len() as u16,
            horizon_y - MAILBOX.len() as u16
        );
    }
}
