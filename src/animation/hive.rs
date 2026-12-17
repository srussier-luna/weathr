use crate::animation::garden::{self, GardenLayout};
use crate::animation::lore::Unlocks;
use crate::holiday::Holiday;
use crate::render::TerminalRenderer;
use crate::scene::decorations::PINE_WIDTH;
use crate::scene::river::River;
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use rand::prelude::*;
use std::f32::consts::TAU;
use std::io;

pub const HIVE: [&str; 4] = [" _____ ", "/_____\\", "|=====|", "|__o__|"];
pub const WIDTH: u16 = HIVE[1].len() as u16;
pub const HEIGHT: u16 = HIVE.len() as u16;
const GAP: u16 = 1;
const BEE: &str = "*";
const BEE_COUNTS: std::ops::RangeInclusive<usize> = 2..=3;
const ORBIT_WIDTH: f32 = 6.0;
const ORBIT_HEIGHT: f32 = 2.0;
const BEE_SPEED: std::ops::Range<f32> = 0.04..0.09;
/// Day and night colours of a yellow Ruche.
pub const YELLOW: (Color, Color) = (
    Color::Rgb {
        r: 235,
        g: 190,
        b: 40,
    },
    Color::Rgb {
        r: 120,
        g: 95,
        b: 20,
    },
);
const BLUE: (Color, Color) = (
    Color::Rgb {
        r: 80,
        g: 130,
        b: 230,
    },
    Color::Rgb {
        r: 40,
        g: 65,
        b: 115,
    },
);
const BEE_COLOR: Color = Color::Rgb {
    r: 255,
    g: 210,
    b: 0,
};

/// Column of the Ruche: on the grass between the extra pine and the river or
/// the Mare, whichever comes first. No pine or no room → no Ruche.
pub fn hive_x(layout: &GardenLayout, river: &River) -> Option<u16> {
    let earliest = layout.pine_x()? + PINE_WIDTH + GAP;
    let top = layout.horizon_y.saturating_sub(HEIGHT);
    let latest = river.left_bank_below(top).checked_sub(GAP + WIDTH)?;
    (latest >= earliest).then(|| earliest + (latest - earliest) / 2)
}

struct Bee {
    angle: f32,
    speed: f32,
}

/// Nadia and Claire's Ruche in the garden, and the bees flying around it.
pub struct Hive {
    bees: Vec<Bee>,
    spot: Option<(u16, u16)>,
}

impl Hive {
    pub fn new() -> Self {
        Self {
            bees: Vec::new(),
            spot: None,
        }
    }

    fn has_bees(conditions: &WeatherConditions, holiday: &Holiday) -> bool {
        conditions.is_dry_day() && !holiday.is_winter
    }

    pub fn update(
        &mut self,
        layout: &GardenLayout,
        river: &River,
        unlocks: &Unlocks,
        conditions: &WeatherConditions,
        holiday: &Holiday,
        rng: &mut impl Rng,
    ) {
        self.spot = unlocks
            .hive
            .then(|| hive_x(layout, river))
            .flatten()
            .map(|x| (x, layout.horizon_y.saturating_sub(HEIGHT)));
        if self.spot.is_none() || !Self::has_bees(conditions, holiday) {
            self.bees.clear();
            return;
        }
        if self.bees.is_empty() {
            let count = rng.random_range(BEE_COUNTS);
            self.bees = (0..count)
                .map(|_| Bee {
                    angle: rng.random_range(0.0..TAU),
                    speed: rng.random_range(BEE_SPEED) * if rng.random() { 1.0 } else { -1.0 },
                })
                .collect();
        }
        for bee in &mut self.bees {
            bee.angle = (bee.angle + bee.speed).rem_euclid(TAU);
        }
    }

    fn bee_positions(&self) -> impl Iterator<Item = (u16, u16)> + '_ {
        let (x, y) = self.spot.unwrap_or_default();
        let centre = (x as f32 + WIDTH as f32 / 2.0, y as f32);
        self.bees.iter().map(move |bee| {
            let bee_x = centre.0 + ORBIT_WIDTH * bee.angle.cos();
            let bee_y = centre.1 + ORBIT_HEIGHT * (2.0 * bee.angle).sin() - 1.0;
            (bee_x.max(0.0) as u16, bee_y.max(0.0) as u16)
        })
    }

    pub fn render(
        &self,
        renderer: &mut TerminalRenderer,
        unlocks: &Unlocks,
        is_day: bool,
    ) -> io::Result<()> {
        let Some((x, y)) = self.spot else {
            return Ok(());
        };
        let (day, night) = if unlocks.choices.blue_hive {
            BLUE
        } else {
            YELLOW
        };
        garden::draw_solid(renderer, x, y, &HIVE, if is_day { day } else { night })
    }

    pub fn render_bees(&self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        for (x, y) in self.bee_positions() {
            garden::draw(renderer, x, y, &[BEE], BEE_COLOR)?;
        }
        Ok(())
    }
}

impl Default for Hive {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::duck::puddle_x;
    use crate::scene::tree::Growth;

    const WIDE: (u16, u16) = (200, 40);

    fn garden(width: u16, height: u16) -> (GardenLayout, River) {
        let layout = GardenLayout::new(width, height, Growth::Full);
        let river = River::new(width, layout.horizon_y);
        (layout, river)
    }

    fn with_hive() -> Unlocks {
        Unlocks {
            hive: true,
            ..Unlocks::default()
        }
    }

    fn summer() -> Holiday {
        Holiday::on(chrono::NaiveDate::from_ymd_opt(2026, 7, 20).unwrap())
    }

    fn winter() -> Holiday {
        Holiday::on(chrono::NaiveDate::from_ymd_opt(2026, 1, 20).unwrap())
    }

    fn bees_after(unlocks: &Unlocks, conditions: WeatherConditions, holiday: Holiday) -> Hive {
        let (layout, river) = garden(WIDE.0, WIDE.1);
        let mut hive = Hive::new();
        let mut rng = StdRng::seed_from_u64(9);
        for _ in 0..30 {
            hive.update(&layout, &river, unlocks, &conditions, &holiday, &mut rng);
        }
        hive
    }

    #[test]
    fn test_hive_sits_between_the_pine_and_the_pond() {
        for (width, height) in [(181, 30), (181, 40), WIDE, (260, 50)] {
            let (layout, river) = garden(width, height);
            let x = hive_x(&layout, &river).unwrap();
            assert!(
                x > layout.pine_x().unwrap() + PINE_WIDTH,
                "{width}x{height}"
            );
            assert!(x + WIDTH < puddle_x(width), "{width}x{height}");
            assert!(
                x + WIDTH < river.left_bank_below(layout.horizon_y - HEIGHT),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn test_no_room_between_the_pine_and_the_pond_means_no_hive() {
        let (layout, river) = garden(140, 30);
        assert!(layout.pine_x().is_some());
        assert_eq!(hive_x(&layout, &river), None);
    }

    #[test]
    fn test_no_pine_means_no_hive() {
        let (layout, river) = garden(120, 30);
        assert_eq!(layout.pine_x(), None);
        assert_eq!(hive_x(&layout, &river), None);
        let mut hive = Hive::new();
        hive.update(
            &layout,
            &river,
            &with_hive(),
            &WeatherConditions::default(),
            &summer(),
            &mut StdRng::seed_from_u64(1),
        );
        assert!(hive.spot.is_none());
        assert!(hive.bees.is_empty());
    }

    #[test]
    fn test_no_hive_before_its_arrival() {
        let hive = bees_after(&Unlocks::default(), WeatherConditions::default(), summer());
        assert!(hive.spot.is_none());
        assert!(hive.bees.is_empty());
    }

    #[test]
    fn test_bees_fly_around_the_hive_on_a_clear_summer_day() {
        let hive = bees_after(&with_hive(), WeatherConditions::default(), summer());
        let (x, y) = hive.spot.unwrap();
        assert!(BEE_COUNTS.contains(&hive.bees.len()));
        for (bee_x, bee_y) in hive.bee_positions() {
            assert!(bee_x.abs_diff(x + WIDTH / 2) <= ORBIT_WIDTH as u16 + 1);
            assert!(bee_y < y + 2 && bee_y + 4 > y);
        }
    }

    #[test]
    fn test_no_bees_at_night_in_rain_or_in_winter() {
        let night = WeatherConditions {
            is_day: false,
            ..WeatherConditions::default()
        };
        let rain = WeatherConditions {
            is_raining: true,
            ..WeatherConditions::default()
        };
        let snow = WeatherConditions {
            is_snowing: true,
            ..WeatherConditions::default()
        };
        for (conditions, holiday) in [
            (night, summer()),
            (rain, summer()),
            (snow, summer()),
            (WeatherConditions::default(), winter()),
        ] {
            let hive = bees_after(&with_hive(), conditions, holiday);
            assert!(hive.spot.is_some());
            assert!(hive.bees.is_empty());
        }
    }
}
