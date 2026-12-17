pub mod goat;
pub mod hen;
mod roamer;

use crate::animation::garden::{self, GardenLayout};
use crate::animation::lore::{Choices, Unlocks};
use crate::render::TerminalRenderer;
use crate::scene::decorations::FENCE_WIDTH;
use crate::scene::potager::{self, BED_COUNT, BORDER_MARGIN, COLUMNS, lit};
use crate::scene::river::River;
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use goat::Goat;
use hen::Hen;
use rand::prelude::*;
use std::io;
use std::ops::RangeInclusive;

const GAP: u16 = 1;
const MIN_X: u16 = 1;
const MIN_YARD_WIDTH: u16 = 16;
const UNSEEN_SPAN: u16 = 20;
const FENCE_HEIGHT: u16 = 2;
const ANIMAL_HEIGHT: u16 = 3;
const PINE_TRUNK: u16 = 4;
const ROPE_LENGTH: u16 = 12;
const ROPE: char = '-';
const COOP: [&str; 3] = [" _____ ", "/_____\\", "|[   ]|"];
const COOP_WIDTH: u16 = COOP[1].len() as u16;
const SHED: [&str; 3] = [" ____ ", "/____\\", "|    |"];
const SHED_WIDTH: u16 = SHED[1].len() as u16;
const _: () = assert!(COOP_WIDTH + SHED_WIDTH == FENCE_WIDTH);
const SHELTER_HEIGHT: u16 = COOP.len() as u16;
const HENS_INSIDE: &str = "ooo";
const GOAT_INSIDE: &str = ")oo(";
const COOP_FROM_ABOVE: [&str; 3] = [".-----.", "|=====|", "'-----'"];
const SHED_FROM_ABOVE: [&str; 3] = [".----.", "|////|", "'----'"];
const COOP_FROM_ABOVE_WIDTH: u16 = COOP_FROM_ABOVE[0].len() as u16;
const SHED_FROM_ABOVE_WIDTH: u16 = SHED_FROM_ABOVE[0].len() as u16;
const FROM_ABOVE_HEIGHT: u16 = COOP_FROM_ABOVE.len() as u16;
const BAR_ROWS: u16 = 3;

const TIN: Color = Color::Rgb {
    r: 165,
    g: 168,
    b: 178,
};
const WOOD: Color = Color::Rgb {
    r: 170,
    g: 120,
    b: 70,
};
const RED_PAINT: Color = Color::Rgb {
    r: 200,
    g: 55,
    b: 45,
};
const GREEN_PAINT: Color = Color::Rgb {
    r: 130,
    g: 200,
    b: 80,
};
const ROPE_COLOR: Color = Color::Rgb {
    r: 190,
    g: 160,
    b: 110,
};

fn coop_paint(choices: &Choices) -> Color {
    if choices.red_coop {
        RED_PAINT
    } else if choices.green_coop {
        GREEN_PAINT
    } else {
        WOOD
    }
}

/// Garden ground right of the fence, up to the river: the poulailler and the
/// goat's shelter stand behind the fence, the hens and the goat in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Yard {
    fence_x: u16,
    start: u16,
    end: u16,
    horizon_y: u16,
    tether: Option<u16>,
}

fn shelter_y(horizon_y: u16) -> u16 {
    horizon_y.saturating_sub(FENCE_HEIGHT + SHELTER_HEIGHT)
}

/// No room between the fence and the river → no yard: nothing is drawn.
fn yard(layout: &GardenLayout, river: &River) -> Option<Yard> {
    let start = layout.fence_end() + GAP;
    let end = river
        .left_bank_below(shelter_y(layout.horizon_y))
        .saturating_sub(GAP);
    (end >= start + MIN_YARD_WIDTH).then(|| Yard {
        fence_x: layout.fence_x(),
        start,
        end,
        horizon_y: layout.horizon_y,
        tether: layout.pine_x().map(|x| x + PINE_TRUNK),
    })
}

impl Yard {
    fn hen_range(&self) -> RangeInclusive<u16> {
        self.start..=self.end - hen::WIDTH
    }

    /// Tied: within a rope of the pine. Free: the whole garden. Unanswered:
    /// right of the fence.
    fn goat_range(&self, choices: &Choices) -> RangeInclusive<u16> {
        let last = self.end - goat::WIDTH;
        match self.tether {
            Some(tether) if choices.goat_tied => {
                let first = tether.saturating_sub(ROPE_LENGTH).max(self.start);
                let tied_last = (tether + ROPE_LENGTH).saturating_sub(goat::WIDTH);
                first..=tied_last.min(last).max(first)
            }
            _ if choices.goat_free => MIN_X..=last,
            _ => self.start..=last,
        }
    }

    fn animal_y(&self) -> u16 {
        self.horizon_y + 1 - ANIMAL_HEIGHT
    }
}

fn span(range: &RangeInclusive<u16>) -> u16 {
    range.end() - range.start()
}

fn at(range: &RangeInclusive<u16>, spot: f32) -> u16 {
    range.start() + (f32::from(span(range)) * spot).round() as u16
}

/// The Potager seen from above: shelters and goat on the grass left of the
/// Carrés, hens in the paths between their rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pen {
    coop: (u16, u16),
    shed: (u16, u16),
    goat_row: u16,
    goat_range: (u16, u16),
    paths: [(u16, u16, u16); 2],
}

fn pen(width: u16, height: u16) -> Option<Pen> {
    let frames = potager::bed_frames(width, height);
    let right = frames[BED_COUNT - COLUMNS]
        .x
        .checked_sub(BORDER_MARGIN + GAP)?;
    let widest = COOP_FROM_ABOVE_WIDTH.max(goat::FROM_ABOVE_WIDTH);
    if right < MIN_X + widest {
        return None;
    }
    let coop = (right - COOP_FROM_ABOVE_WIDTH, frames[0].y);
    let shed = (
        right - SHED_FROM_ABOVE_WIDTH,
        coop.1 + FROM_ABOVE_HEIGHT + GAP,
    );
    let goat_row = shed.1 + FROM_ABOVE_HEIGHT + GAP;
    if goat_row >= height.saturating_sub(BAR_ROWS) {
        return None;
    }
    let path = |row: usize| {
        let next = row + 1;
        (
            frames[row * COLUMNS].bottom(),
            frames[next * COLUMNS].x,
            frames[next * COLUMNS + COLUMNS - 1].right() - hen::FROM_ABOVE_WIDTH,
        )
    };
    Some(Pen {
        coop,
        shed,
        goat_row,
        goat_range: (MIN_X, right - goat::FROM_ABOVE_WIDTH),
        paths: [path(0), path(1)],
    })
}

/// The hens and the goat: in the garden right of the fence and in the
/// Potager at once, in their shelters at night, in rain and thunderstorm.
pub struct Farmyard {
    unlocks: Unlocks,
    yard: Option<Yard>,
    hens: Vec<Hen>,
    goat: Option<Goat>,
    is_sheltered: bool,
}

impl Farmyard {
    pub fn new() -> Self {
        Self {
            unlocks: Unlocks::default(),
            yard: None,
            hens: Vec::new(),
            goat: None,
            is_sheltered: false,
        }
    }

    pub fn update(
        &mut self,
        layout: &GardenLayout,
        river: &River,
        unlocks: &Unlocks,
        conditions: &WeatherConditions,
        rng: &mut impl Rng,
    ) {
        self.unlocks = *unlocks;
        self.yard = yard(layout, river);
        self.is_sheltered = conditions.is_shelter_time();

        let hen_count = if unlocks.hens {
            hen::COUNT + usize::from(unlocks.choices.rooster)
        } else {
            0
        };
        self.hens.truncate(hen_count);
        while self.hens.len() < hen_count {
            let hen = Hen::new(self.hens.len(), rng);
            self.hens.push(hen);
        }
        if !unlocks.goat {
            self.goat = None;
        } else if self.goat.is_none() {
            self.goat = Some(Goat::new(rng));
        }

        if self.is_sheltered {
            return;
        }
        let (hen_span, goat_span) = self.yard.map_or((UNSEEN_SPAN, UNSEEN_SPAN), |yard| {
            (
                span(&yard.hen_range()),
                span(&yard.goat_range(&unlocks.choices)),
            )
        });
        for hen in &mut self.hens {
            hen.update(hen_span, rng);
        }
        if let Some(goat) = &mut self.goat {
            goat.update(goat_span, rng);
        }
    }

    fn hens_in_garden(&self) -> Vec<(u16, u16)> {
        let Some(yard) = self.yard.filter(|_| !self.is_sheltered) else {
            return Vec::new();
        };
        let range = yard.hen_range();
        self.hens
            .iter()
            .map(|hen| (at(&range, hen.spot()), yard.animal_y()))
            .collect()
    }

    fn goat_in_garden(&self) -> Option<(u16, u16)> {
        let yard = self.yard.filter(|_| !self.is_sheltered)?;
        let goat = self.goat.as_ref()?;
        let range = yard.goat_range(&self.unlocks.choices);
        Some((at(&range, goat.spot()), yard.animal_y()))
    }

    fn coop_in_garden(&self) -> Option<(u16, u16)> {
        let yard = self.yard.filter(|_| self.unlocks.hens)?;
        Some((yard.fence_x, shelter_y(yard.horizon_y)))
    }

    fn shed_in_garden(&self) -> Option<(u16, u16)> {
        let yard = self.yard.filter(|_| self.unlocks.goat)?;
        Some((yard.fence_x + COOP_WIDTH, shelter_y(yard.horizon_y)))
    }

    /// Poulailler and goat shelter, drawn before the Trophées so the Cadran
    /// solaire stays in front of them.
    pub fn render_shelters(&self, renderer: &mut TerminalRenderer, is_day: bool) -> io::Result<()> {
        if let Some((x, y)) = self.coop_in_garden() {
            let paint = coop_paint(&self.unlocks.choices);
            garden::draw_solid(renderer, x, y, &COOP[..2], lit(TIN, is_day))?;
            garden::draw_solid(renderer, x, y + 2, &COOP[2..], lit(paint, is_day))?;
            if self.is_sheltered {
                garden::draw(
                    renderer,
                    x + 2,
                    y + 2,
                    &[HENS_INSIDE],
                    lit(hen::INSIDE, is_day),
                )?;
            }
        }
        if let Some((x, y)) = self.shed_in_garden() {
            garden::draw_solid(renderer, x, y, &SHED, lit(WOOD, is_day))?;
            if self.is_sheltered {
                garden::draw(
                    renderer,
                    x + 1,
                    y + 2,
                    &[GOAT_INSIDE],
                    lit(goat::COAT, is_day),
                )?;
            }
        }
        Ok(())
    }

    pub fn render(&self, renderer: &mut TerminalRenderer, is_day: bool) -> io::Result<()> {
        if let (Some((x, y)), Some(goat)) = (self.goat_in_garden(), &self.goat) {
            let neck = x + goat.neck();
            if let Some(tether) = self.yard.and_then(|yard| yard.tether) {
                if self.unlocks.choices.goat_tied {
                    for column in neck.min(tether) + 1..neck.max(tether) {
                        renderer.render_char(column, y + 1, ROPE, lit(ROPE_COLOR, is_day))?;
                    }
                }
            }
            garden::draw(renderer, x, y, &goat.sprite(), lit(goat::COAT, is_day))?;
            if let Some((ch, color)) = goat::collar(&self.unlocks.choices) {
                renderer.render_char(neck, y + 1, ch, lit(color, is_day))?;
            }
        }
        for (hen, (x, y)) in self.hens.iter().zip(self.hens_in_garden()) {
            garden::draw(renderer, x, y, &hen.sprite(), lit(hen.color(), is_day))?;
        }
        Ok(())
    }

    fn hens_from_above(&self, pen: &Pen) -> Vec<(u16, u16)> {
        if self.is_sheltered {
            return Vec::new();
        }
        self.hens
            .iter()
            .enumerate()
            .map(|(index, hen)| {
                let (y, first, last) = pen.paths[index % pen.paths.len()];
                (at(&(first..=last), hen.spot()), y)
            })
            .collect()
    }

    fn goat_from_above(&self, pen: &Pen) -> Option<(u16, u16)> {
        let goat = self.goat.as_ref().filter(|_| !self.is_sheltered)?;
        let (first, last) = pen.goat_range;
        Some((at(&(first..=last), goat.spot()), pen.goat_row))
    }

    /// The same hens and goat in the Potager, seen from above.
    pub fn render_from_above(
        &self,
        renderer: &mut TerminalRenderer,
        is_day: bool,
    ) -> io::Result<()> {
        let (width, height) = renderer.get_size();
        let Some(pen) = pen(width, height) else {
            return Ok(());
        };
        if self.unlocks.hens {
            let (x, y) = pen.coop;
            let paint = lit(coop_paint(&self.unlocks.choices), is_day);
            garden::draw_solid(renderer, x, y, &COOP_FROM_ABOVE, paint)?;
            garden::draw(renderer, x + 1, y + 1, &["====="], lit(TIN, is_day))?;
        }
        if self.unlocks.goat {
            let (x, y) = pen.shed;
            garden::draw_solid(renderer, x, y, &SHED_FROM_ABOVE, lit(WOOD, is_day))?;
        }
        if let (Some((x, y)), Some(goat)) = (self.goat_from_above(&pen), &self.goat) {
            let (sprite, neck) = goat.seen_from_above();
            garden::draw(renderer, x, y, &[sprite], lit(goat::COAT, is_day))?;
            if let Some((ch, color)) = goat::collar(&self.unlocks.choices) {
                renderer.render_char(x + neck, y, ch, lit(color, is_day))?;
            }
        }
        for (hen, (x, y)) in self.hens.iter().zip(self.hens_from_above(&pen)) {
            garden::draw(
                renderer,
                x,
                y,
                &[hen.seen_from_above()],
                lit(hen.color(), is_day),
            )?;
        }
        Ok(())
    }
}

impl Default for Farmyard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::potager::BedFrame;
    use crate::scene::tree::Growth;
    use std::collections::BTreeMap;

    const WIDE: (u16, u16) = (200, 40);
    const NARROW: [(u16, u16); 3] = [(80, 24), (120, 30), (140, 30)];
    const POTAGER_SIZES: [(u16, u16); 4] = [(70, 20), (100, 30), (160, 40), (300, 70)];

    fn garden(width: u16, height: u16) -> (GardenLayout, River) {
        let layout = GardenLayout::new(width, height, Growth::Full);
        let river = River::new(width, layout.horizon_y);
        (layout, river)
    }

    fn arrived() -> Unlocks {
        Unlocks {
            hens: true,
            goat: true,
            ..Unlocks::default()
        }
    }

    fn answered(answers: &[(&str, u8)]) -> Unlocks {
        let answers: BTreeMap<String, u8> = answers
            .iter()
            .map(|(id, option)| (id.to_string(), *option))
            .collect();
        Unlocks {
            choices: Choices::from_answers(&answers),
            ..arrived()
        }
    }

    fn clear_day() -> WeatherConditions {
        WeatherConditions::default()
    }

    fn farmyard_after(
        (width, height): (u16, u16),
        unlocks: &Unlocks,
        conditions: &WeatherConditions,
        frames: usize,
    ) -> (Farmyard, GardenLayout) {
        let (layout, river) = garden(width, height);
        let mut farmyard = Farmyard::new();
        let mut rng = StdRng::seed_from_u64(10);
        for _ in 0..frames {
            farmyard.update(&layout, &river, unlocks, conditions, &mut rng);
        }
        (farmyard, layout)
    }

    fn sheltering() -> [WeatherConditions; 3] {
        [
            WeatherConditions {
                is_day: false,
                ..clear_day()
            },
            WeatherConditions {
                is_raining: true,
                ..clear_day()
            },
            WeatherConditions {
                is_thunderstorm: true,
                ..clear_day()
            },
        ]
    }

    fn overlaps(x: u16, width: u16, y: u16, frame: BedFrame) -> bool {
        (frame.y..frame.bottom()).contains(&y) && x < frame.right() && frame.x < x + width
    }

    #[test]
    fn test_nothing_before_the_arrivals() {
        let (farmyard, _) = farmyard_after(WIDE, &Unlocks::default(), &clear_day(), 10);
        assert!(farmyard.hens_in_garden().is_empty());
        assert_eq!(farmyard.goat_in_garden(), None);
        assert_eq!(farmyard.coop_in_garden(), None);
        assert_eq!(farmyard.shed_in_garden(), None);
        let pen = pen(WIDE.0, WIDE.1).unwrap();
        assert!(farmyard.hens_from_above(&pen).is_empty());
        assert_eq!(farmyard.goat_from_above(&pen), None);
    }

    #[test]
    fn test_hens_arrive_without_the_goat() {
        let hens_only = Unlocks {
            hens: true,
            ..Unlocks::default()
        };
        let (farmyard, _) = farmyard_after(WIDE, &hens_only, &clear_day(), 10);
        assert_eq!(farmyard.hens_in_garden().len(), hen::COUNT);
        assert!(farmyard.coop_in_garden().is_some());
        assert_eq!(farmyard.goat_in_garden(), None);
        assert_eq!(farmyard.shed_in_garden(), None);
    }

    #[test]
    fn test_clear_day_hens_and_goat_right_of_the_fence_shelters_behind_it() {
        for size in [(160, 40), (181, 40), WIDE, (260, 50)] {
            let (farmyard, layout) = farmyard_after(size, &arrived(), &clear_day(), 3_000);
            let fence_end = layout.fence_end();
            let hens = farmyard.hens_in_garden();
            assert_eq!(hens.len(), hen::COUNT, "{size:?}");
            assert!(hens.iter().all(|(x, _)| *x > fence_end), "{size:?}");
            let (goat_x, _) = farmyard.goat_in_garden().unwrap();
            assert!(goat_x > fence_end, "{size:?}");

            let (coop_x, coop_y) = farmyard.coop_in_garden().unwrap();
            let (shed_x, shed_y) = farmyard.shed_in_garden().unwrap();
            assert_eq!(coop_x, layout.fence_x(), "{size:?}");
            assert_eq!(shed_x + SHED_WIDTH, fence_end, "{size:?}");
            let fence_top = layout.horizon_y - FENCE_HEIGHT;
            assert_eq!(coop_y + SHELTER_HEIGHT, fence_top, "{size:?}");
            assert_eq!(shed_y, coop_y);
        }
    }

    #[test]
    fn test_hens_and_goat_stay_clear_of_the_river() {
        for width in 150..300 {
            let (layout, river) = garden(width, 40);
            let Some(yard) = yard(&layout, &river) else {
                continue;
            };
            let bank = river.left_bank_below(shelter_y(layout.horizon_y));
            assert!(yard.hen_range().end() + hen::WIDTH < bank, "{width}");
            for choices in [
                Choices::default(),
                answered(&[("goat_rope", 1)]).choices,
                answered(&[("goat_rope", 2)]).choices,
            ] {
                assert!(
                    yard.goat_range(&choices).end() + goat::WIDTH < bank,
                    "{width}"
                );
            }
        }
    }

    #[test]
    fn test_narrow_terminal_draws_nothing() {
        for size in NARROW {
            let (farmyard, _) = farmyard_after(size, &arrived(), &clear_day(), 10);
            assert!(farmyard.yard.is_none(), "{size:?}");
            assert!(farmyard.hens_in_garden().is_empty(), "{size:?}");
            assert_eq!(farmyard.goat_in_garden(), None, "{size:?}");
            assert_eq!(farmyard.coop_in_garden(), None, "{size:?}");
            assert_eq!(farmyard.shed_in_garden(), None, "{size:?}");
        }
        assert_eq!(pen(20, 12), None);
    }

    #[test]
    fn test_potager_shows_the_same_hens_and_goat_between_the_beds() {
        for (width, height) in POTAGER_SIZES {
            let (farmyard, _) = farmyard_after(WIDE, &arrived(), &clear_day(), 3_000);
            let pen = pen(width, height).unwrap();
            let frames = potager::bed_frames(width, height);
            let hens = farmyard.hens_from_above(&pen);
            assert_eq!(hens.len(), farmyard.hens_in_garden().len());
            for (x, y) in hens {
                assert!(
                    frames
                        .iter()
                        .all(|frame| !overlaps(x, hen::FROM_ABOVE_WIDTH, y, *frame)),
                    "{width}x{height}"
                );
            }
            let (goat_x, goat_y) = farmyard.goat_from_above(&pen).unwrap();
            assert!(goat_y < height - BAR_ROWS, "{width}x{height}");
            let border = frames[BED_COUNT - COLUMNS].x - BORDER_MARGIN;
            assert!(goat_x + goat::FROM_ABOVE_WIDTH < border, "{width}x{height}");
            assert!(
                pen.coop.0 + COOP_FROM_ABOVE_WIDTH < border,
                "{width}x{height}"
            );
            assert!(
                pen.shed.1 > pen.coop.1 + FROM_ABOVE_HEIGHT,
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn test_night_rain_and_thunderstorm_send_them_inside_in_both_scenes() {
        let pen = pen(100, 30).unwrap();
        for conditions in sheltering() {
            let (farmyard, _) = farmyard_after(WIDE, &arrived(), &conditions, 10);
            assert!(farmyard.hens_in_garden().is_empty());
            assert_eq!(farmyard.goat_in_garden(), None);
            assert!(farmyard.coop_in_garden().is_some());
            assert!(farmyard.shed_in_garden().is_some());
            assert!(farmyard.hens_from_above(&pen).is_empty());
            assert_eq!(farmyard.goat_from_above(&pen), None);
        }
    }

    #[test]
    fn test_snow_by_day_keeps_them_outside() {
        let snow = WeatherConditions {
            is_snowing: true,
            ..clear_day()
        };
        let (farmyard, _) = farmyard_after(WIDE, &arrived(), &snow, 10);
        assert_eq!(farmyard.hens_in_garden().len(), hen::COUNT);
        assert!(farmyard.goat_in_garden().is_some());
        let pen = pen(100, 30).unwrap();
        assert_eq!(farmyard.hens_from_above(&pen).len(), hen::COUNT);
        assert!(farmyard.goat_from_above(&pen).is_some());
    }

    #[test]
    fn test_coop_colour_follows_its_answer_and_defaults_to_wood() {
        assert_eq!(coop_paint(&Choices::default()), WOOD);
        assert_eq!(coop_paint(&answered(&[("coop", 1)]).choices), RED_PAINT);
        assert_eq!(coop_paint(&answered(&[("coop", 2)]).choices), GREEN_PAINT);
    }

    #[test]
    fn test_rooster_joins_the_hens_only_when_wanted() {
        for (answers, birds) in [
            (&[][..], hen::COUNT),
            (&[("rooster", 1)][..], hen::COUNT + 1),
            (&[("rooster", 2)][..], hen::COUNT),
        ] {
            let (farmyard, _) = farmyard_after(WIDE, &answered(answers), &clear_day(), 10);
            assert_eq!(farmyard.hens_in_garden().len(), birds, "{answers:?}");
            let pen = pen(100, 30).unwrap();
            assert_eq!(farmyard.hens_from_above(&pen).len(), birds, "{answers:?}");
        }
    }

    #[test]
    fn test_tied_goat_stays_within_its_rope_of_the_pine() {
        let tied = answered(&[("goat_rope", 1)]);
        let (farmyard, layout) = farmyard_after(WIDE, &tied, &clear_day(), 0);
        let mut farmyard = farmyard;
        let river = River::new(WIDE.0, layout.horizon_y);
        let tether = layout.pine_x().unwrap() + PINE_TRUNK;
        let mut rng = StdRng::seed_from_u64(4);
        for _ in 0..20_000 {
            farmyard.update(&layout, &river, &tied, &clear_day(), &mut rng);
            let (x, _) = farmyard.goat_in_garden().unwrap();
            assert!(x + goat::WIDTH <= tether + ROPE_LENGTH, "{x}");
            assert!(x + ROPE_LENGTH >= tether, "{x}");
        }
    }

    #[test]
    fn test_free_goat_roams_the_whole_garden_default_stays_right_of_the_fence() {
        let (layout, river) = garden(WIDE.0, WIDE.1);
        let yard = yard(&layout, &river).unwrap();
        let free = answered(&[("goat_rope", 2)]).choices;
        assert_eq!(*yard.goat_range(&free).start(), MIN_X);
        assert_eq!(*yard.goat_range(&Choices::default()).start(), yard.start);
        assert!(yard.start > layout.fence_end());
    }
}
