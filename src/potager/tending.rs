use super::bed::{Bed, Plant, Stage};
use super::vegetable::Vegetable;
use super::{BED_COUNT, Potager, Season};

/// Which tools the player holds: no tool, no action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    /// Arrosoir.
    pub can_water: bool,
    /// Transplantoir.
    pub can_sow: bool,
}

/// What `Entrée` does on the selected Carré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Sow,
    Water,
    Harvest,
}

/// What « s'occuper du Potager » did; the caller moves the items.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tending {
    pub watered: usize,
    pub harvested: Vec<Vegetable>,
    pub sown: Vec<Vegetable>,
}

impl Potager {
    pub fn action(
        &self,
        bed: usize,
        season: Season,
        tools: Tools,
        has_seeds: bool,
    ) -> Option<Action> {
        match self.beds[bed] {
            Bed::Empty => {
                (season == Season::Growing && tools.can_sow && has_seeds).then_some(Action::Sow)
            }
            Bed::Planted(plant) if plant.stage() == Stage::Ripe => Some(Action::Harvest),
            Bed::Planted(plant) => {
                (tools.can_water && plant.needs_water()).then_some(Action::Water)
            }
        }
    }

    /// The caller takes one seed from the Inventaire when this succeeds.
    pub fn sow(&mut self, bed: usize, vegetable: Vegetable, season: Season, tools: Tools) -> bool {
        if self.action(bed, season, tools, true) != Some(Action::Sow) {
            return false;
        }
        self.beds[bed] = Bed::Planted(Plant::sown_by_player(vegetable));
        true
    }

    pub fn water(&mut self, bed: usize, tools: Tools) -> bool {
        match &mut self.beds[bed] {
            Bed::Planted(plant) if tools.can_water => plant.water(),
            _ => false,
        }
    }

    /// Frees a ripe Carré; the caller puts the vegetable in the Inventaire.
    pub fn harvest(&mut self, bed: usize) -> Option<Vegetable> {
        let plant = self.beds[bed].plant().copied()?;
        if plant.stage() != Stage::Ripe {
            return None;
        }
        self.beds[bed] = Bed::Empty;
        self.harvested.insert(plant.vegetable);
        Some(plant.vegetable)
    }

    /// Waters every plant, harvests every ripe one, then sows the free
    /// Carrés with `seeds` (held counts), the most-held seed first.
    pub fn tend(&mut self, season: Season, tools: Tools, seeds: &[(Vegetable, u32)]) -> Tending {
        let mut tending = Tending::default();
        for bed in 0..BED_COUNT {
            if self.water(bed, tools) {
                tending.watered += 1;
            }
        }
        tending.harvested = (0..BED_COUNT).filter_map(|bed| self.harvest(bed)).collect();

        let mut seeds = seeds.to_vec();
        seeds.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        let mut pouch = seeds
            .into_iter()
            .flat_map(|(vegetable, count)| std::iter::repeat_n(vegetable, count as usize));
        for bed in 0..BED_COUNT {
            if self.action(bed, season, tools, true) != Some(Action::Sow) {
                continue;
            }
            let Some(vegetable) = pouch.next() else {
                break;
            };
            self.sow(bed, vegetable, season, tools);
            tending.sown.push(vegetable);
        }
        tending
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::potager::bed::WATERED_DAYS_TO_RIPEN;

    const ALL_TOOLS: Tools = Tools {
        can_water: true,
        can_sow: true,
    };

    fn ripe(vegetable: Vegetable) -> Bed {
        Bed::Planted(Plant {
            watered_days: WATERED_DAYS_TO_RIPEN,
            ..Plant::sown_by_player(vegetable)
        })
    }

    fn sown(vegetable: Vegetable) -> Bed {
        Bed::Planted(Plant::sown_by_player(vegetable))
    }

    #[test]
    fn test_enter_sows_waters_or_harvests_by_bed() {
        let mut potager = Potager::default();
        potager.beds[1] = sown(Vegetable::Radish);
        potager.beds[2] = ripe(Vegetable::Radish);
        let action = |potager: &Potager, bed| potager.action(bed, Season::Growing, ALL_TOOLS, true);
        assert_eq!(action(&potager, 0), Some(Action::Sow));
        assert_eq!(action(&potager, 1), Some(Action::Water));
        assert_eq!(action(&potager, 2), Some(Action::Harvest));
        potager.water(1, ALL_TOOLS);
        assert_eq!(action(&potager, 1), None);
    }

    #[test]
    fn test_no_tool_no_action() {
        let mut potager = Potager::default();
        potager.beds[1] = sown(Vegetable::Radish);
        let no_tools = Tools::default();
        assert_eq!(potager.action(0, Season::Growing, no_tools, true), None);
        assert_eq!(potager.action(1, Season::Growing, no_tools, true), None);
        assert!(!potager.sow(0, Vegetable::Radish, Season::Growing, no_tools));
        assert!(!potager.water(1, no_tools));
        assert_eq!(potager.action(0, Season::Growing, ALL_TOOLS, false), None);
    }

    #[test]
    fn test_autumn_and_winter_forbid_sowing_but_autumn_harvests() {
        let mut potager = Potager::default();
        potager.beds[1] = ripe(Vegetable::Tomato);
        assert_eq!(potager.action(0, Season::Autumn, ALL_TOOLS, true), None);
        assert_eq!(potager.action(0, Season::Asleep, ALL_TOOLS, true), None);
        assert!(!potager.sow(0, Vegetable::Radish, Season::Autumn, ALL_TOOLS));
        assert_eq!(
            potager.action(1, Season::Autumn, ALL_TOOLS, true),
            Some(Action::Harvest)
        );
    }

    #[test]
    fn test_harvest_frees_the_bed_and_only_takes_ripe_plants() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Radish);
        potager.beds[1] = ripe(Vegetable::Radish);
        assert_eq!(potager.harvest(0), None);
        assert_eq!(potager.harvest(1), Some(Vegetable::Radish));
        assert_eq!(potager.beds[1], Bed::Empty);
        assert_eq!(potager.badges(), ["first_harvest"]);
    }

    #[test]
    fn test_tending_waters_then_harvests_then_sows_most_held_seed_first() {
        let mut potager = Potager {
            beds: [sown(Vegetable::Pea); BED_COUNT],
            ..Potager::default()
        };
        potager.beds[0] = ripe(Vegetable::Tomato);
        potager.beds[1] = Bed::Empty;
        potager.beds[2] = Bed::Empty;
        potager.beds[3] = Bed::Empty;
        let seeds = [(Vegetable::Radish, 1), (Vegetable::Bean, 3)];

        let tending = potager.tend(Season::Growing, ALL_TOOLS, &seeds);

        assert_eq!(tending.watered, 5);
        assert_eq!(tending.harvested, [Vegetable::Tomato]);
        assert_eq!(
            tending.sown,
            [
                Vegetable::Bean,
                Vegetable::Bean,
                Vegetable::Bean,
                Vegetable::Radish
            ]
        );
        assert_eq!(potager.beds[0], sown(Vegetable::Bean));
        assert_eq!(potager.beds[3], sown(Vegetable::Radish));
        assert!(potager.beds[4].plant().unwrap().is_watered);
        assert!(!potager.beds[0].plant().unwrap().is_watered);
    }

    #[test]
    fn test_tending_without_arrosoir_skips_watering() {
        let mut potager = Potager::default();
        potager.beds[0] = sown(Vegetable::Pea);
        let tools = Tools {
            can_water: false,
            can_sow: true,
        };
        let tending = potager.tend(Season::Growing, tools, &[(Vegetable::Radish, 1)]);
        assert_eq!(tending.watered, 0);
        assert!(!potager.beds[0].plant().unwrap().is_watered);
        assert_eq!(tending.sown, [Vegetable::Radish]);
    }

    #[test]
    fn test_tending_without_transplantoir_or_in_autumn_sows_nothing() {
        let seeds = [(Vegetable::Radish, 4)];
        let tools = Tools {
            can_water: true,
            can_sow: false,
        };
        let mut potager = Potager::default();
        assert!(potager.tend(Season::Growing, tools, &seeds).sown.is_empty());
        assert!(
            potager
                .tend(Season::Autumn, ALL_TOOLS, &seeds)
                .sown
                .is_empty()
        );
        assert_eq!(potager, Potager::default());
    }
}
