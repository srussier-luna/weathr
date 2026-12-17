//! Potager rules: Jours de plante, growth, rain, the player's actions and
//! the Badges they bring. Drawing lives in `scene::potager`.

mod bed;
mod tending;
mod vegetable;

pub use bed::{Bed, Plant, Stage};
pub use tending::{Action, Tending, Tools};
pub use vegetable::Vegetable;

use crate::holiday::{self, Holiday};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const BED_COUNT: usize = 9;
pub const COLUMNS: usize = 3;
pub const WATERING_CAN: &str = "arrosoir";
pub const TROWEL: &str = "transplantoir";
const DATE_FORMAT: &str = "%Y-%m-%d";

/// What the Potager allows, from #9's winter rest and the calendar season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    /// Sow, water and grow.
    Growing,
    /// No sowing; plants still grow and ripen.
    Autumn,
    /// Winter rest: no plant, no Jour de plante.
    Asleep,
}

impl Season {
    pub fn of(holiday: &Holiday) -> Self {
        if holiday.is_winter {
            Season::Asleep
        } else if holiday.season == holiday::Season::Autumn {
            Season::Autumn
        } else {
            Season::Growing
        }
    }
}

/// The saved Potager: its Carrés and what its Badges need.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Potager {
    #[serde(default)]
    pub beds: [Bed; BED_COUNT],
    #[serde(default)]
    last_plant_day: Option<String>,
    #[serde(default)]
    has_received_tools: bool,
    #[serde(default)]
    harvested: BTreeSet<Vegetable>,
    #[serde(default)]
    is_rain_watered: bool,
}

impl Potager {
    /// Counts `today` as a Jour de plante once. Days weathr stays closed
    /// never count, so a holiday away never wilts anything.
    pub fn begin_day(&mut self, today: NaiveDate, season: Season) -> bool {
        let today = today.format(DATE_FORMAT).to_string();
        if self.last_plant_day.as_ref() == Some(&today) {
            return false;
        }
        self.last_plant_day = Some(today);
        self.beds = match season {
            Season::Asleep => [Bed::Empty; BED_COUNT],
            Season::Growing | Season::Autumn => self.beds.map(Bed::next_day),
        };
        true
    }

    /// Real rain waters every plant of the current Jour de plante.
    pub fn rain(&mut self) -> bool {
        let mut has_watered = false;
        for bed in &mut self.beds {
            if let Bed::Planted(plant) = bed {
                has_watered |= plant.water();
            }
        }
        self.is_rain_watered |= has_watered;
        has_watered
    }

    /// True once: the Arrosoir and the Transplantoir reach the player when
    /// the Potager opens.
    pub fn receive_tools(&mut self) -> bool {
        !std::mem::replace(&mut self.has_received_tools, true)
    }

    pub fn badges(&self) -> Vec<&'static str> {
        let is_all_sown_by_player = self
            .beds
            .iter()
            .all(|bed| bed.plant().is_some_and(|plant| plant.is_sown_by_player));
        [
            (!self.harvested.is_empty(), "first_harvest"),
            (is_all_sown_by_player, "green_thumb"),
            (self.is_rain_watered, "thanks_rain"),
            (self.harvested.len() == Vegetable::ALL.len(), "full_potager"),
        ]
        .into_iter()
        .filter_map(|(is_earned, id)| is_earned.then_some(id))
        .collect()
    }
}

/// The Carré next to `bed` on the 3 × 3 grid, staying on the grid.
pub fn bed_after(bed: usize, column_step: isize, row_step: isize) -> usize {
    let last = COLUMNS - 1;
    let column = (bed % COLUMNS).saturating_add_signed(column_step).min(last);
    let row = (bed / COLUMNS).saturating_add_signed(row_step).min(last);
    row * COLUMNS + column
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 5, day).unwrap()
    }

    fn sown(vegetable: Vegetable) -> Bed {
        Bed::Planted(Plant::sown_by_player(vegetable))
    }

    fn holiday(month: u32, day: u32) -> Holiday {
        Holiday {
            is_winter: matches!(month, 12 | 1 | 2),
            season: holiday::Season::on(month, day),
            ..Holiday::default()
        }
    }

    #[test]
    fn test_a_day_counts_once_however_often_weathr_opens() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Radish);
        assert!(potager.begin_day(day(1), Season::Growing));
        assert!(!potager.begin_day(day(1), Season::Growing));
        assert_eq!(potager.beds[0].plant().unwrap().dry_days, 1);
    }

    #[test]
    fn test_a_week_away_counts_as_one_day() {
        let mut potager = Potager::default();
        potager.begin_day(day(1), Season::Growing);
        potager.beds[0] = sown(Vegetable::Radish);
        potager.begin_day(day(9), Season::Growing);
        let plant = potager.beds[0].plant().unwrap();
        assert_eq!(plant.dry_days, 1);
        assert_eq!(plant.stage(), Stage::Growing);
    }

    #[test]
    fn test_rain_waters_every_plant_once_and_is_remembered() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Radish);
        potager.beds[4] = sown(Vegetable::Tomato);
        assert!(potager.rain());
        assert!(!potager.rain());
        assert!(
            potager
                .beds
                .iter()
                .filter_map(Bed::plant)
                .all(|plant| plant.is_watered)
        );
        potager.begin_day(day(2), Season::Growing);
        assert_eq!(potager.beds[4].plant().unwrap().watered_days, 1);
        assert!(potager.badges().contains(&"thanks_rain"));
    }

    #[test]
    fn test_rain_on_an_empty_potager_brings_no_badge() {
        let mut potager = Potager::default();
        assert!(!potager.rain());
        assert!(potager.badges().is_empty());
    }

    #[test]
    fn test_winter_clears_the_beds_and_counts_nothing() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Radish);
        potager.begin_day(day(1), Season::Asleep);
        assert_eq!(potager.beds, [Bed::Empty; BED_COUNT]);
    }

    #[test]
    fn test_autumn_plants_keep_growing() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Radish);
        for date in 1..=5 {
            potager.rain();
            potager.begin_day(day(date), Season::Autumn);
        }
        assert_eq!(potager.beds[0].plant().unwrap().stage(), Stage::Ripe);
    }

    #[test]
    fn test_season_follows_winter_rest_then_calendar() {
        assert_eq!(Season::of(&holiday(1, 10)), Season::Asleep);
        assert_eq!(Season::of(&holiday(12, 5)), Season::Asleep);
        assert_eq!(Season::of(&holiday(4, 2)), Season::Growing);
        assert_eq!(Season::of(&holiday(7, 14)), Season::Growing);
        assert_eq!(Season::of(&holiday(10, 2)), Season::Autumn);
    }

    #[test]
    fn test_tools_are_received_once() {
        let mut potager = Potager::default();
        assert!(potager.receive_tools());
        assert!(!potager.receive_tools());
    }

    #[test]
    fn test_green_thumb_needs_nine_beds_sown_by_the_player() {
        let mut potager = Potager {
            beds: [sown(Vegetable::Pea); BED_COUNT],
            ..Potager::default()
        };
        assert!(potager.badges().contains(&"green_thumb"));
        if let Bed::Planted(plant) = &mut potager.beds[8] {
            plant.is_sown_by_player = false;
        }
        assert!(!potager.badges().contains(&"green_thumb"));
        potager.beds[8] = Bed::Empty;
        assert!(!potager.badges().contains(&"green_thumb"));
    }

    #[test]
    fn test_harvest_badges_need_one_then_every_vegetable() {
        let mut potager = Potager::default();
        potager.harvested.insert(Vegetable::Radish);
        assert_eq!(potager.badges(), ["first_harvest"]);
        potager.harvested.extend(Vegetable::ALL);
        assert_eq!(potager.badges(), ["first_harvest", "full_potager"]);
    }

    #[test]
    fn test_selection_moves_on_the_grid_and_stays_inside() {
        assert_eq!(bed_after(0, 1, 0), 1);
        assert_eq!(bed_after(0, 0, 1), 3);
        assert_eq!(bed_after(0, -1, -1), 0);
        assert_eq!(bed_after(2, 1, 0), 2);
        assert_eq!(bed_after(8, 0, 1), 8);
        assert_eq!(bed_after(4, -1, 1), 6);
    }

    #[test]
    fn test_old_saves_load_an_empty_potager() {
        let potager: Potager = serde_json::from_str("{}").unwrap();
        assert_eq!(potager, Potager::default());
    }

    #[test]
    fn test_potager_survives_a_save() {
        let mut potager = Potager::default();
        potager.beds[3] = sown(Vegetable::Bean);
        potager.begin_day(day(1), Season::Growing);
        let saved = serde_json::to_string(&potager).unwrap();
        assert_eq!(serde_json::from_str::<Potager>(&saved).unwrap(), potager);
    }
}
