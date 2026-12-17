use super::vegetable::Vegetable;
use serde::{Deserialize, Serialize};

pub const WATERED_DAYS_TO_RIPEN: u8 = 5;
pub const DRY_DAYS_TO_WILT: u8 = 3;
pub const DRY_DAYS_TO_DIE: u8 = 6;

/// One Carré of the Potager.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bed {
    #[default]
    Empty,
    Planted(Plant),
}

/// What grows in a Carré, counted in Jours de plante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plant {
    pub vegetable: Vegetable,
    pub is_sown_by_player: bool,
    /// Jours de plante it was watered, ripe at `WATERED_DAYS_TO_RIPEN`.
    pub watered_days: u8,
    /// Jours de plante in a row without water.
    pub dry_days: u8,
    /// Watered on the current Jour de plante.
    pub is_watered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Growing,
    Wilted,
    Ripe,
}

impl Plant {
    pub fn sown_by_player(vegetable: Vegetable) -> Self {
        Self {
            vegetable,
            is_sown_by_player: true,
            watered_days: 0,
            dry_days: 0,
            is_watered: false,
        }
    }

    pub fn stage(&self) -> Stage {
        if self.watered_days >= WATERED_DAYS_TO_RIPEN {
            Stage::Ripe
        } else if self.dry_days >= DRY_DAYS_TO_WILT {
            Stage::Wilted
        } else {
            Stage::Growing
        }
    }

    pub fn needs_water(&self) -> bool {
        self.stage() != Stage::Ripe && !self.is_watered
    }

    /// Also revives a wilted plant at once.
    pub fn water(&mut self) -> bool {
        if !self.needs_water() {
            return false;
        }
        self.is_watered = true;
        self.dry_days = 0;
        true
    }

    /// Closes a Jour de plante; `None` once the plant has died.
    fn next_day(self) -> Option<Self> {
        if self.stage() == Stage::Ripe {
            return Some(self);
        }
        let mut plant = self;
        if plant.is_watered {
            plant.watered_days += 1;
            plant.dry_days = 0;
        } else {
            plant.dry_days += 1;
        }
        plant.is_watered = false;
        (plant.dry_days < DRY_DAYS_TO_DIE).then_some(plant)
    }
}

impl Bed {
    pub fn plant(&self) -> Option<&Plant> {
        match self {
            Bed::Planted(plant) => Some(plant),
            Bed::Empty => None,
        }
    }

    pub(super) fn next_day(self) -> Bed {
        match self {
            Bed::Planted(plant) => plant.next_day().map_or(Bed::Empty, Bed::Planted),
            Bed::Empty => Bed::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(days: usize, watered: bool) -> Bed {
        let mut bed = Bed::Planted(Plant::sown_by_player(Vegetable::Radish));
        for _ in 0..days {
            if let Bed::Planted(plant) = &mut bed
                && watered
            {
                plant.water();
            }
            bed = bed.next_day();
        }
        bed
    }

    fn stage(bed: Bed) -> Option<Stage> {
        bed.plant().map(Plant::stage)
    }

    #[test]
    fn test_five_watered_days_ripen_the_plant() {
        assert_eq!(stage(after(4, true)), Some(Stage::Growing));
        assert_eq!(stage(after(5, true)), Some(Stage::Ripe));
        assert_eq!(stage(after(9, true)), Some(Stage::Ripe));
    }

    #[test]
    fn test_three_dry_days_wilt_and_three_more_kill() {
        assert_eq!(stage(after(2, false)), Some(Stage::Growing));
        assert_eq!(stage(after(3, false)), Some(Stage::Wilted));
        assert_eq!(stage(after(5, false)), Some(Stage::Wilted));
        assert_eq!(after(6, false), Bed::Empty);
    }

    #[test]
    fn test_a_wilted_plant_does_not_grow_and_watering_revives_it() {
        let Bed::Planted(mut plant) = after(4, false) else {
            panic!("the plant should still be alive");
        };
        assert_eq!(plant.watered_days, 0);
        assert!(plant.water());
        assert_eq!(plant.stage(), Stage::Growing);
        let Bed::Planted(plant) = Bed::Planted(plant).next_day() else {
            panic!("a watered plant lives on");
        };
        assert_eq!(plant.watered_days, 1);
        assert_eq!(plant.dry_days, 0);
    }

    #[test]
    fn test_watering_twice_the_same_day_or_a_ripe_plant_does_nothing() {
        let mut plant = Plant::sown_by_player(Vegetable::Radish);
        assert!(plant.water());
        assert!(!plant.water());
        let Bed::Planted(mut ripe) = after(5, true) else {
            panic!("a ripe plant stays");
        };
        assert!(!ripe.water());
    }

    #[test]
    fn test_a_ripe_plant_waits_without_wilting() {
        let Bed::Planted(ripe) = after(5, true) else {
            panic!("a ripe plant stays");
        };
        let mut bed = Bed::Planted(ripe);
        for _ in 0..10 {
            bed = bed.next_day();
        }
        assert_eq!(stage(bed), Some(Stage::Ripe));
    }
}
