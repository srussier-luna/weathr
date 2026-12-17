use crate::animation::duck::puddle_x;
use crate::animation::garden::{self, GardenLayout};
use crate::render::TerminalRenderer;
use crate::scene::river::River;
use crossterm::style::Color;
use rand::prelude::*;
use std::io;
use std::ops::Range;

const WIDTH: u16 = 7;
const HEIGHT: u16 = 3;
const MIN_X: u16 = 1;
const POND_CLEARANCE: u16 = 2;
const WALK_SPEED: f32 = 0.1;
const STRIDE_FRAMES: u32 = 6;
const NIBBLE_FRAMES: u32 = 20;
const GRAZING_FRAMES: Range<u16> = 120..360;
pub const STANDING_RIGHT: [&str; 3] = ["     {}", "(____/*", r" /\ /\ "];
const GRAZING_RIGHT: [&str; 3] = ["       ", "(____{}", r" /\ /\*"];
const STRIDE_RIGHT: &str = r" |\ |\ ";
const STANDING_LEFT: [&str; 3] = ["{}     ", r"*\____)", r" /\ /\ "];
const GRAZING_LEFT: [&str; 3] = ["       ", "{}____)", r"*/\ /\ "];
const STRIDE_LEFT: &str = " /| /| ";
pub const DAY_FUR: Color = Color::Rgb {
    r: 200,
    g: 150,
    b: 100,
};
const NIGHT_FUR: Color = Color::Rgb {
    r: 110,
    g: 80,
    b: 55,
};

enum Activity {
    Grazing(u16),
    Walking(f32),
}

pub struct Reindeer {
    is_home: bool,
    x: Option<f32>,
    is_facing_left: bool,
    activity: Activity,
    frame: u32,
}

impl Reindeer {
    pub fn new() -> Self {
        Self {
            is_home: false,
            x: None,
            is_facing_left: false,
            activity: Activity::Grazing(GRAZING_FRAMES.start),
            frame: 0,
        }
    }

    pub fn set_home(&mut self, is_home: bool) {
        self.is_home = is_home;
    }

    pub fn update(&mut self, layout: &GardenLayout, river: &River, rng: &mut impl Rng) {
        let Some(range) = self.is_home.then(|| roaming(layout, river)).flatten() else {
            self.x = None;
            return;
        };
        self.frame = self.frame.wrapping_add(1);
        let x = self
            .x
            .unwrap_or_else(|| rng.random_range(range.clone()))
            .clamp(range.start, range.end);
        self.x = Some(x);

        match self.activity {
            Activity::Grazing(remaining) if remaining > 0 => {
                self.activity = Activity::Grazing(remaining - 1);
            }
            Activity::Grazing(_) => {
                let target = rng.random_range(range);
                self.is_facing_left = target < x;
                self.activity = Activity::Walking(target);
            }
            Activity::Walking(target) => {
                let target = target.clamp(range.start, range.end);
                if (target - x).abs() <= WALK_SPEED {
                    self.x = Some(target);
                    self.activity = Activity::Grazing(rng.random_range(GRAZING_FRAMES));
                } else {
                    self.x = Some(x + WALK_SPEED.copysign(target - x));
                }
            }
        }
    }

    pub fn render(
        &self,
        renderer: &mut TerminalRenderer,
        layout: &GardenLayout,
        is_day: bool,
    ) -> io::Result<()> {
        let Some(x) = self.x else {
            return Ok(());
        };
        let x = x.round() as u16;
        let y = layout.horizon_y + 1 - HEIGHT;
        let fur = if is_day { DAY_FUR } else { NIGHT_FUR };
        let sprite = self.sprite();
        garden::draw(renderer, x, y, &sprite, fur)?;
        for (row, line) in sprite.iter().enumerate() {
            if let Some(col) = line.find('*') {
                renderer.render_char(x + col as u16, y + row as u16, '*', Color::Red)?;
            }
        }
        Ok(())
    }

    fn sprite(&self) -> [&'static str; 3] {
        let (standing, grazing, stride) = if self.is_facing_left {
            (STANDING_LEFT, GRAZING_LEFT, STRIDE_LEFT)
        } else {
            (STANDING_RIGHT, GRAZING_RIGHT, STRIDE_RIGHT)
        };
        match self.activity {
            Activity::Walking(_) if (self.frame / STRIDE_FRAMES) % 2 == 1 => {
                [standing[0], standing[1], stride]
            }
            Activity::Walking(_) => standing,
            Activity::Grazing(_) if (self.frame / NIBBLE_FRAMES) % 3 == 2 => standing,
            Activity::Grazing(_) => grazing,
        }
    }
}

impl Default for Reindeer {
    fn default() -> Self {
        Self::new()
    }
}

fn roaming(layout: &GardenLayout, river: &River) -> Option<Range<f32>> {
    let top = layout.horizon_y + 1 - HEIGHT;
    let river_x = (0..river.stretch_count())
        .filter_map(|index| river.stretch(index))
        .filter(|stretch| (top..=layout.horizon_y).contains(&stretch.y))
        .map(|stretch| stretch.x)
        .min()
        .unwrap_or(u16::MAX);
    let end = puddle_x(layout.width)
        .saturating_sub(POND_CLEARANCE)
        .min(river_x)
        .saturating_sub(WIDTH);
    (end > MIN_X).then(|| f32::from(MIN_X)..f32::from(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::tree::Growth;

    fn garden(width: u16, height: u16) -> (GardenLayout, River) {
        let layout = GardenLayout::new(width, height, Growth::Full);
        let river = River::new(layout.width, layout.horizon_y);
        (layout, river)
    }

    #[test]
    fn test_sprites_are_as_wide_as_the_reindeer() {
        let rows = [STANDING_RIGHT, GRAZING_RIGHT, STANDING_LEFT, GRAZING_LEFT]
            .into_iter()
            .flatten()
            .chain([STRIDE_RIGHT, STRIDE_LEFT]);
        for row in rows {
            assert_eq!(row.chars().count(), WIDTH as usize, "{row}");
        }
    }

    #[test]
    fn test_every_pose_has_a_red_nose() {
        for sprite in [STANDING_RIGHT, GRAZING_RIGHT, STANDING_LEFT, GRAZING_LEFT] {
            assert_eq!(sprite.concat().matches('*').count(), 1);
        }
    }

    #[test]
    fn test_reindeer_stays_away_until_home() {
        let (layout, river) = garden(120, 40);
        let mut reindeer = Reindeer::new();
        let mut rng = rand::rng();
        reindeer.update(&layout, &river, &mut rng);
        assert!(reindeer.x.is_none());
        reindeer.set_home(true);
        reindeer.update(&layout, &river, &mut rng);
        assert!(reindeer.x.is_some());
        reindeer.set_home(false);
        reindeer.update(&layout, &river, &mut rng);
        assert!(reindeer.x.is_none());
    }

    #[test]
    fn test_reindeer_walks_then_grazes_inside_the_garden() {
        for (width, height) in [(80, 24), (120, 40), (200, 50)] {
            let (layout, river) = garden(width, height);
            let range = roaming(&layout, &river).unwrap();
            let mut reindeer = Reindeer::new();
            reindeer.set_home(true);
            let mut rng = rand::rng();
            let (mut has_walked, mut has_grazed) = (false, false);
            for _ in 0..20_000 {
                reindeer.update(&layout, &river, &mut rng);
                let x = reindeer.x.unwrap();
                assert!(range.start <= x && x <= range.end, "{width}: {x}");
                match reindeer.activity {
                    Activity::Walking(_) => has_walked = true,
                    Activity::Grazing(_) => has_grazed = true,
                }
            }
            assert!(has_walked && has_grazed, "{width}");
        }
    }

    #[test]
    fn test_reindeer_still_arrives_after_the_garden_shrinks() {
        let (wide, wide_river) = garden(200, 50);
        let (narrow, narrow_river) = garden(80, 24);
        let wide_end = roaming(&wide, &wide_river).unwrap().end;
        let narrow_end = roaming(&narrow, &narrow_river).unwrap().end;
        assert!(narrow_end < wide_end);
        let mut reindeer = Reindeer::new();
        reindeer.set_home(true);
        reindeer.x = Some(wide_end - 1.0);
        reindeer.activity = Activity::Walking(wide_end);
        let mut rng = rand::rng();
        reindeer.update(&narrow, &narrow_river, &mut rng);
        assert!(matches!(reindeer.activity, Activity::Grazing(_)));
        assert_eq!(reindeer.x, Some(narrow_end));
    }

    #[test]
    fn test_reindeer_never_steps_into_the_river_or_the_pond() {
        for width in 80..300 {
            for height in [24, 40] {
                let (layout, river) = garden(width, height);
                let Some(range) = roaming(&layout, &river) else {
                    continue;
                };
                let top = layout.horizon_y + 1 - HEIGHT;
                let right = range.end as u16 + WIDTH;
                assert!(right <= puddle_x(layout.width), "{width}");
                let crossing = (0..river.stretch_count())
                    .filter_map(|index| river.stretch(index))
                    .filter(|stretch| (top..=layout.horizon_y).contains(&stretch.y))
                    .find(|stretch| stretch.x < right && MIN_X < stretch.x + stretch.width);
                assert!(crossing.is_none(), "{width}x{height}");
            }
        }
    }

    #[test]
    fn test_no_garden_room_no_reindeer() {
        let (layout, river) = garden(120, 40);
        let narrow = GardenLayout {
            width: 10,
            ..layout
        };
        assert!(roaming(&narrow, &river).is_none());
    }

    #[test]
    fn test_reindeer_lowers_its_head_to_graze() {
        let mut reindeer = Reindeer::new();
        assert_eq!(reindeer.sprite(), GRAZING_RIGHT);
        reindeer.frame = 2 * NIBBLE_FRAMES;
        assert_eq!(reindeer.sprite(), STANDING_RIGHT);
        reindeer.is_facing_left = true;
        reindeer.activity = Activity::Walking(10.0);
        reindeer.frame = STRIDE_FRAMES;
        assert_eq!(reindeer.sprite()[2], STRIDE_LEFT);
    }
}
