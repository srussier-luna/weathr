use crate::animation::cloud_bank::CloudBank;
use crate::animation::garden::{self, GardenLayout};
use crate::render::TerminalRenderer;
use crate::scene::tree::Tree;
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use rand::prelude::*;
use std::collections::BTreeMap;
use std::io;

const BENCH: [&str; 2] = ["_____", "|   |"];
const WELL: [&str; 4] = [" _______", "/vvvvvvv\\", " |  o  |", "(_______)"];
const _: () = assert!(WELL[1].len() == garden::WELL_WIDTH as usize);
const ZOOM_HINT: &str = "‹ dézoom";
const ZOOM_HINT_LIFT: u16 = 4;
const TREEHOUSE: [&str; 4] = [
    "   _/------\\_   ",
    " /____________\\ ",
    "|  []  ||  []  |",
    "|______||______|",
];
const TREEHOUSE_WIDTH: u16 = 16;
const TREEHOUSE_FLAGPOLE_X: u16 = 7;
const TREEHOUSE_MIN_CANOPY_WIDTH: u16 = 18;
const CHEST: [&str; 3] = [" _______", "/_______\\", "[___$___]"];
const _: () = assert!(CHEST[1].len() == garden::CHEST_WIDTH as usize);
const KEY: &str = "o-m";
const _: () = assert!(KEY.len() == garden::KEY_WIDTH as usize);
const BALLOON: [&str; 4] = [" ,-. ", "(   )", " \\ / ", "  #  "];
const BALLOON_SPEED: f32 = 0.06;
const LANTERN_WINDOW: (u16, u16) = (8, 8);
const FOOTPRINT_STEP: usize = 3;
const LIGHTS: [Color; 4] = [Color::Red, Color::Yellow, Color::Cyan, Color::Magenta];
const YELLOW_LIGHTS: [Color; 2] = [Color::Yellow, Color::DarkYellow];
const WOOD: Color = Color::Rgb {
    r: 150,
    g: 100,
    b: 60,
};
const MUD: Color = Color::Rgb {
    r: 120,
    g: 90,
    b: 60,
};
const ENVELOPE: Color = Color::Rgb {
    r: 220,
    g: 60,
    b: 60,
};

#[derive(Clone, Copy, Default)]
pub struct Choices {
    pub bow_blue: bool,
    pub well_green: bool,
    pub postman_bell: bool,
    pub owl_silent: bool,
    pub avoids_puddles: bool,
    pub treehouse_blue: bool,
    pub nuts: bool,
    pub frog_croak: bool,
    pub lampions: bool,
    pub white_kittens: bool,
    pub three_ducklings: bool,
    pub bench_green: bool,
    pub flag_skull: bool,
    pub flag_bee: bool,
    pub garland_yellow: bool,
    pub vane_rooster: bool,
    pub vane_bee: bool,
}

impl Choices {
    pub fn from_answers(answers: &BTreeMap<String, u8>) -> Self {
        let chose = |id: &str, option: u8| answers.get(id) == Some(&option);
        Self {
            bow_blue: chose("bow", 2),
            well_green: chose("well", 2),
            postman_bell: chose("bell", 1),
            owl_silent: chose("owl", 2),
            avoids_puddles: chose("puddles", 2),
            treehouse_blue: chose("treehouse", 2),
            nuts: chose("nuts", 1),
            frog_croak: chose("song", 1),
            lampions: chose("party", 2),
            white_kittens: chose("kittens", 2),
            three_ducklings: chose("ducklings", 1),
            bench_green: chose("bench", 1),
            flag_skull: chose("flag", 1),
            flag_bee: chose("flag", 2),
            garland_yellow: chose("garland", 1),
            vane_rooster: chose("vane", 1),
            vane_bee: chose("vane", 2),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Unlocks {
    pub cat: bool,
    pub dog: bool,
    pub owl: bool,
    pub duck: bool,
    pub snail: bool,
    pub squirrel: bool,
    pub frog: bool,
    pub bench: bool,
    pub cat_bow: bool,
    pub footprints: bool,
    pub well: bool,
    pub bone: bool,
    pub key: bool,
    pub treehouse: bool,
    pub owl_friend: bool,
    pub blue_lantern: bool,
    pub garland: bool,
    pub kittens: bool,
    pub x_mark: bool,
    pub balloon: bool,
    pub ducklings: bool,
    pub weather_vane: bool,
    pub bunting: bool,
    pub chest: bool,
    pub wet_footprints: bool,
    pub silhouette: bool,
    pub whispering_well: bool,
    pub staring: bool,
    pub found_objects: bool,
    pub bottles: bool,
    pub choices: Choices,
}

impl Unlocks {
    pub fn with_every_habitant(self) -> Self {
        self.with_habitants(true)
    }

    pub fn without_habitants(self) -> Self {
        self.with_habitants(false)
    }

    fn with_habitants(self, are_home: bool) -> Self {
        Self {
            cat: are_home,
            dog: are_home,
            owl: are_home,
            duck: are_home,
            snail: are_home,
            squirrel: are_home,
            frog: are_home,
            ..self
        }
    }
}

pub struct Lore {
    unlocks: Unlocks,
    balloon_x: Option<f32>,
    balloon_wait: u32,
    wind: f32,
    frame: u32,
}

impl Lore {
    pub fn new() -> Self {
        Self {
            unlocks: Unlocks::default(),
            balloon_x: None,
            balloon_wait: 600,
            wind: 0.0,
            frame: 0,
        }
    }

    pub fn unlocks(&self) -> Unlocks {
        self.unlocks
    }

    pub fn set_unlocks(&mut self, unlocks: Unlocks) {
        self.unlocks = unlocks;
    }

    pub fn set_wind(&mut self, direction_deg: f32) {
        self.wind = -direction_deg.to_radians().sin();
    }

    fn has_balloon_weather(conditions: &WeatherConditions) -> bool {
        conditions.is_day
            && !conditions.is_raining
            && !conditions.is_thunderstorm
            && !conditions.is_snowing
    }

    pub fn update(
        &mut self,
        layout: &GardenLayout,
        conditions: &WeatherConditions,
        rng: &mut impl Rng,
    ) {
        self.frame = self.frame.wrapping_add(1);
        if !self.unlocks.balloon || !Self::has_balloon_weather(conditions) {
            self.balloon_x = None;
            return;
        }

        match self.balloon_x {
            Some(x) if x > layout.width as f32 => {
                self.balloon_x = None;
                self.balloon_wait = rng.random_range(1800..3600);
            }
            Some(x) => self.balloon_x = Some(x + BALLOON_SPEED),
            None if self.balloon_wait > 0 => self.balloon_wait -= 1,
            None => self.balloon_x = Some(-6.0),
        }
    }

    pub fn render_scenery(
        &self,
        renderer: &mut TerminalRenderer,
        layout: &GardenLayout,
        conditions: &WeatherConditions,
    ) -> io::Result<()> {
        let unlocks = &self.unlocks;
        let ground_y = layout.horizon_y;
        let house = &layout.house;

        if unlocks.bench {
            let x = (layout.house_x + house.door_x()).saturating_sub(15);
            let paint = bench_paint(&unlocks.choices);
            garden::draw_solid(renderer, x, ground_y - 2, &BENCH[..1], paint)?;
            garden::draw(renderer, x, ground_y - 1, &BENCH[1..], paint)?;
        }

        if unlocks.well
            && let Some(x) = layout.well_x()
        {
            let roof = if unlocks.choices.well_green {
                Color::DarkGreen
            } else {
                Color::DarkRed
            };
            garden::draw_solid(renderer, x, ground_y - 4, &WELL[..2], roof)?;
            garden::draw_solid(renderer, x, ground_y - 2, &WELL[2..3], WOOD)?;
            garden::draw_solid(renderer, x, ground_y - 1, &WELL[3..], Color::Grey)?;
        }

        match layout.chest_x() {
            Some(x) if unlocks.chest => {
                garden::draw_solid(renderer, x, ground_y - 3, &CHEST, WOOD)?;
                renderer.render_char(x + 4, ground_y - 1, '$', Color::Yellow)?;
            }
            Some(x) if unlocks.x_mark => renderer.render_char(x + 4, ground_y, 'X', Color::Red)?,
            _ => {}
        }

        let well_hidden = unlocks.well && layout.well_x().is_none();
        let chest_hidden = unlocks.chest && layout.chest_x().is_none();
        if well_hidden || chest_hidden {
            let y = layout.plan.tree.map_or(ground_y / 2, |tree| {
                tree.top_y.saturating_sub(ZOOM_HINT_LIFT)
            });
            garden::draw_solid(renderer, 0, y, &[ZOOM_HINT], Color::DarkGrey)?;
        }

        if unlocks.footprints {
            let start = layout
                .plan
                .tree
                .map_or(1, |tree| tree.trunk_x() + tree.trunk_width() + 4);
            let end = layout.house_x + house.door_x();
            for x in (start..end).step_by(FOOTPRINT_STEP) {
                renderer.render_char(x, ground_y, ':', MUD)?;
            }
        }

        if unlocks.key
            && let Some(x) = layout.key_x()
        {
            garden::draw(renderer, x, ground_y, &[KEY], Color::Yellow)?;
        }

        if unlocks.choices.nuts
            && let Some(mailbox_x) = layout.plan.mailbox_x
        {
            garden::draw(renderer, mailbox_x + 5, ground_y, &["oo"], WOOD)?;
        }

        if let Some(tree) = layout.plan.tree {
            if unlocks.treehouse
                && let Some((x, y)) = treehouse_spot(&tree)
            {
                let paint = if unlocks.choices.treehouse_blue {
                    Color::Rgb {
                        r: 60,
                        g: 100,
                        b: 200,
                    }
                } else {
                    Color::Rgb {
                        r: 190,
                        g: 60,
                        b: 50,
                    }
                };
                garden::draw_solid(renderer, x, y, &TREEHOUSE, paint)?;
                if let Some((cloth, color)) = treehouse_flag(&unlocks.choices) {
                    let pole_x = x + TREEHOUSE_FLAGPOLE_X;
                    renderer.render_char(pole_x, y.saturating_sub(1), '|', WOOD)?;
                    renderer.render_char(pole_x, y.saturating_sub(2), '|', WOOD)?;
                    renderer.render_char(pole_x + 1, y.saturating_sub(2), cloth, color)?;
                }
                let ladder_x = tree.trunk_x() + tree.trunk_width();
                for ladder_y in tree.canopy_bottom_y()..ground_y {
                    renderer.render_char(ladder_x, ladder_y, 'H', WOOD)?;
                }
            }
        }

        if unlocks.bone {
            let x = layout.house_x + house.porch_x() + 1;
            garden::draw(renderer, x, ground_y - 1, &["o==o"], Color::White)?;
        }

        if unlocks.weather_vane {
            let (peak_x, peak_y) = house.peak();
            let x = layout.house_x + peak_x;
            let y = layout.house_y + peak_y;
            let (arrow, color) = vane_sprite(&unlocks.choices, self.wind >= 0.0);
            garden::draw(renderer, x - 1, y.saturating_sub(2), &[arrow], color)?;
            renderer.render_char(x, y.saturating_sub(1), '|', Color::Grey)?;
        }

        let rail_y = layout.house_y + house.porch_rail_row();
        let porch_start = layout.house_x + house.porch_x();
        let porch_end = porch_start + house.porch_width();

        if unlocks.bunting {
            let decoration = if unlocks.choices.lampions { 'o' } else { 'v' };
            for (i, x) in (porch_start..porch_end).step_by(2).enumerate() {
                renderer.render_char(x, rail_y - 2, decoration, LIGHTS[i % LIGHTS.len()])?;
            }
        }

        if !conditions.is_day {
            if unlocks.garland {
                let shift = (self.frame / 15) as usize;
                for (i, x) in (porch_start..porch_end).step_by(3).enumerate() {
                    let color = garland_light(&unlocks.choices, i + shift);
                    renderer.render_char(x, rail_y - 1, 'o', color)?;
                }
            }

            if unlocks.blue_lantern {
                let color = if (self.frame / 20) % 2 == 0 {
                    Color::Blue
                } else {
                    Color::Cyan
                };
                let x = layout.house_x + LANTERN_WINDOW.0;
                let y = layout.house_y + LANTERN_WINDOW.1;
                garden::draw(renderer, x, y, &["[]"], color)?;
            }
        }
        Ok(())
    }

    pub fn render_balloon(&self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        let Some(x) = self.balloon_x else {
            return Ok(());
        };
        let x = x.round() as i32;
        let y = CloudBank::bottom();
        garden::draw_clipped(renderer, x, y, &BALLOON[..3], ENVELOPE)?;
        garden::draw_clipped(renderer, x, y + 3, &BALLOON[3..], WOOD)
    }
}

impl Default for Lore {
    fn default() -> Self {
        Self::new()
    }
}

fn bench_paint(choices: &Choices) -> Color {
    if choices.bench_green {
        Color::DarkGreen
    } else {
        WOOD
    }
}

fn treehouse_flag(choices: &Choices) -> Option<(char, Color)> {
    if choices.flag_skull {
        Some(('X', Color::White))
    } else if choices.flag_bee {
        Some(('8', Color::Yellow))
    } else {
        None
    }
}

fn garland_light(choices: &Choices, step: usize) -> Color {
    if choices.garland_yellow {
        YELLOW_LIGHTS[step % YELLOW_LIGHTS.len()]
    } else {
        LIGHTS[step % LIGHTS.len()]
    }
}

fn vane_sprite(choices: &Choices, points_right: bool) -> (&'static str, Color) {
    match (choices.vane_rooster, choices.vane_bee, points_right) {
        (true, _, true) => ("(o>", Color::Red),
        (true, _, false) => ("<o)", Color::Red),
        (_, true, true) => ("=8>", Color::Yellow),
        (_, true, false) => ("<8=", Color::Yellow),
        (_, _, true) => ("-->", Color::Grey),
        (_, _, false) => ("<--", Color::Grey),
    }
}

fn treehouse_spot(tree: &Tree) -> Option<(u16, u16)> {
    if tree.width < TREEHOUSE_MIN_CANOPY_WIDTH {
        return None;
    }
    let x = tree.x + (tree.width - TREEHOUSE_WIDTH) / 2;
    let rows = TREEHOUSE.len() as u16;
    (0..=tree.canopy_height.checked_sub(rows)?)
        .find(|&top| {
            (top..top + rows).all(|row| {
                let (start, end) = tree.canopy_span(row);
                start <= x && x + TREEHOUSE_WIDTH <= end
            })
        })
        .map(|row| (x, tree.top_y + row))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(width: u16, canopy_height: u16) -> Tree {
        Tree {
            x: 10,
            top_y: 5,
            width,
            canopy_height,
            trunk_height: 3,
        }
    }

    fn choices(answers: &[(&str, u8)]) -> Choices {
        Choices::from_answers(
            &answers
                .iter()
                .map(|&(id, option)| (id.to_string(), option))
                .collect(),
        )
    }

    #[test]
    fn test_season_two_answers_map_to_choices() {
        assert!(choices(&[("bench", 1)]).bench_green);
        assert!(!choices(&[("bench", 2)]).bench_green);
        assert!(choices(&[("flag", 1)]).flag_skull);
        assert!(choices(&[("flag", 2)]).flag_bee);
        assert!(choices(&[("garland", 1)]).garland_yellow);
        assert!(!choices(&[("garland", 2)]).garland_yellow);
        assert!(choices(&[("vane", 1)]).vane_rooster);
        assert!(choices(&[("vane", 2)]).vane_bee);
    }

    #[test]
    fn test_season_two_answers_give_two_looks() {
        let [one, two] = [1, 2].map(|option| {
            choices(&[
                ("bench", option),
                ("flag", option),
                ("garland", option),
                ("vane", option),
            ])
        });
        assert_ne!(bench_paint(&one), bench_paint(&two));
        assert_ne!(treehouse_flag(&one), treehouse_flag(&two));
        assert!(treehouse_flag(&one).is_some() && treehouse_flag(&two).is_some());
        assert_ne!(
            (0..LIGHTS.len())
                .map(|step| garland_light(&one, step))
                .collect::<Vec<_>>(),
            (0..LIGHTS.len())
                .map(|step| garland_light(&two, step))
                .collect::<Vec<_>>()
        );
        for points_right in [true, false] {
            assert_ne!(
                vane_sprite(&one, points_right),
                vane_sprite(&two, points_right)
            );
        }
    }

    #[test]
    fn test_unanswered_season_two_keeps_season_one_look() {
        let unanswered = Choices::default();
        assert_eq!(bench_paint(&unanswered), WOOD);
        assert_eq!(treehouse_flag(&unanswered), None);
        for (step, &light) in LIGHTS.iter().enumerate() {
            assert_eq!(garland_light(&unanswered, step), light);
        }
        assert_eq!(vane_sprite(&unanswered, true), ("-->", Color::Grey));
        assert_eq!(vane_sprite(&unanswered, false), ("<--", Color::Grey));
    }

    #[test]
    fn test_season_two_answers_leave_season_one_choices_alone() {
        let season_one = [
            ("bow", 2),
            ("well", 2),
            ("bell", 1),
            ("owl", 2),
            ("puddles", 2),
            ("treehouse", 2),
            ("nuts", 1),
            ("song", 1),
            ("party", 2),
            ("kittens", 2),
            ("ducklings", 1),
        ];
        for season_two in [1, 2] {
            let mut answers = season_one.to_vec();
            answers.extend(["bench", "flag", "garland", "vane"].map(|id| (id, season_two)));
            let both = choices(&answers);
            assert!(
                both.bow_blue
                    && both.well_green
                    && both.postman_bell
                    && both.owl_silent
                    && both.avoids_puddles
                    && both.treehouse_blue
                    && both.nuts
                    && both.frog_croak
                    && both.lampions
                    && both.white_kittens
                    && both.three_ducklings
            );
        }
        let season_one_only = choices(&season_one);
        assert!(!season_one_only.bench_green && treehouse_flag(&season_one_only).is_none());
        assert!(!season_one_only.garland_yellow);
        assert!(!season_one_only.vane_rooster && !season_one_only.vane_bee);
    }

    #[test]
    fn test_treehouse_hidden_in_narrow_canopy() {
        assert_eq!(treehouse_spot(&tree(17, 7)), None);
    }

    #[test]
    fn test_treehouse_centred_inside_wide_canopy() {
        let tree = tree(24, 12);
        let (x, y) = treehouse_spot(&tree).unwrap();
        assert_eq!(x, tree.x + 4);
        assert!(x + TREEHOUSE_WIDTH <= tree.x + tree.width);
        assert!(y + TREEHOUSE.len() as u16 <= tree.canopy_bottom_y());
        for row in y - tree.top_y..y - tree.top_y + TREEHOUSE.len() as u16 {
            let (start, end) = tree.canopy_span(row);
            assert!(start <= x && x + TREEHOUSE_WIDTH <= end, "row {row}");
        }
    }

    #[test]
    fn test_treehouse_fits_every_wide_canopy() {
        let wide_trees: Vec<Tree> = (0..=40)
            .filter_map(|horizon_y| Tree::fit(100, horizon_y))
            .filter(|tree| tree.width >= TREEHOUSE_MIN_CANOPY_WIDTH)
            .collect();
        assert!(!wide_trees.is_empty());
        for tree in wide_trees {
            assert!(
                treehouse_spot(&tree).is_some(),
                "canopy {}",
                tree.canopy_height
            );
        }
    }

    #[test]
    fn test_treehouse_rows_all_sixteen_wide() {
        assert!(
            TREEHOUSE
                .iter()
                .all(|row| row.len() == TREEHOUSE_WIDTH as usize)
        );
    }
}
