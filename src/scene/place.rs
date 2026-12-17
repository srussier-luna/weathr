use crate::animation::lore::Unlocks;
use crate::scene::honey_fair::FairDay;

/// Where the player looks. Adding a place = one variant, its name, when it is
/// available, whether it shows the sky, and its scene in `App::render_place`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Garden,
    Potager,
    HoneyFair,
    #[cfg(test)]
    Meadow,
    #[cfg(test)]
    Cellar,
}

/// What a place may read to know whether the player can go there
/// (Potager after its Apparition, Fête du miel on its Jours de jeu).
/// Only the test places read `day`.
#[allow(dead_code)]
pub struct PlaceContext<'a> {
    pub day: usize,
    pub fair_day: Option<FairDay>,
    pub unlocks: &'a Unlocks,
}

impl Place {
    const ALL: &'static [Place] = &[
        Place::Garden,
        Place::Potager,
        Place::HoneyFair,
        #[cfg(test)]
        Place::Meadow,
        #[cfg(test)]
        Place::Cellar,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Place::Garden => "Jardin",
            Place::Potager => "Potager",
            Place::HoneyFair => "Fête du miel",
            #[cfg(test)]
            Place::Meadow => "Pré",
            #[cfg(test)]
            Place::Cellar => "Cave",
        }
    }

    pub fn shows_sky(self) -> bool {
        match self {
            Place::Garden => true,
            Place::Potager => false,
            Place::HoneyFair => true,
            #[cfg(test)]
            Place::Meadow => true,
            #[cfg(test)]
            Place::Cellar => false,
        }
    }

    pub fn is_garden(self) -> bool {
        self == Place::Garden
    }

    fn is_available(self, context: &PlaceContext) -> bool {
        match self {
            Place::Garden => true,
            Place::Potager => context.unlocks.potager,
            Place::HoneyFair => context.fair_day.is_some(),
            #[cfg(test)]
            Place::Meadow => context.day >= test_days::MEADOW,
            #[cfg(test)]
            Place::Cellar => context.day >= test_days::CELLAR,
        }
    }
}

#[cfg(test)]
pub mod test_days {
    pub const MEADOW: usize = 2;
    pub const CELLAR: usize = 3;
}

pub fn available(context: &PlaceContext) -> Vec<Place> {
    Place::ALL
        .iter()
        .copied()
        .filter(|place| place.is_available(context))
        .collect()
}

/// The Lieux menu only makes sense once there is somewhere else to go.
pub fn has_menu(available: &[Place]) -> bool {
    available.len() > 1
}

pub fn menu_selection_after(selected: usize, step: isize, available: &[Place]) -> usize {
    selected
        .saturating_add_signed(step)
        .min(available.len().saturating_sub(1))
}

/// Selection when the menu opens: the place the player is in.
pub fn menu_opening(current: Place, available: &[Place]) -> usize {
    available
        .iter()
        .position(|place| *place == current)
        .unwrap_or(0)
}

/// Where weathr opens: the Fête du miel on its Jours de jeu, else the garden.
pub fn opening(available: &[Place]) -> Place {
    if available.contains(&Place::HoneyFair) {
        Place::HoneyFair
    } else {
        Place::Garden
    }
}

/// A place that is no longer available sends the player back to the garden.
pub fn settled(current: Place, available: &[Place]) -> Place {
    if available.contains(&current) {
        current
    } else {
        Place::Garden
    }
}

pub fn menu_lines(available: &[Place], current: Place, selected: usize) -> Vec<String> {
    available
        .iter()
        .enumerate()
        .map(|(index, place)| {
            let marker = if index == selected { ">" } else { " " };
            let here = if *place == current { "  (ici)" } else { "" };
            format!("{marker} {}{here}", place.name())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_day(day: usize) -> Vec<Place> {
        available(&PlaceContext {
            day,
            fair_day: None,
            unlocks: &Unlocks::default(),
        })
    }

    #[test]
    fn test_only_the_garden_means_no_menu() {
        let places = on_day(1);
        assert_eq!(places, [Place::Garden]);
        assert!(!has_menu(&places));
    }

    #[test]
    fn test_available_places_open_the_menu_garden_first() {
        let places = on_day(test_days::CELLAR);
        assert_eq!(places, [Place::Garden, Place::Meadow, Place::Cellar]);
        assert!(has_menu(&places));
    }

    #[test]
    fn test_menu_marks_the_current_place_and_the_selection() {
        let places = on_day(test_days::MEADOW);
        let selected = menu_opening(Place::Garden, &places);
        assert_eq!(
            menu_lines(&places, Place::Garden, selected),
            ["> Jardin  (ici)", "  Pré"]
        );
        let selected = menu_selection_after(selected, 1, &places);
        assert_eq!(places[selected], Place::Meadow);
        assert_eq!(
            menu_lines(&places, Place::Garden, selected),
            ["  Jardin  (ici)", "> Pré"]
        );
    }

    #[test]
    fn test_menu_selection_stays_inside_the_list() {
        let places = on_day(test_days::MEADOW);
        assert_eq!(menu_selection_after(1, 1, &places), 1);
        assert_eq!(menu_selection_after(0, -1, &places), 0);
    }

    #[test]
    fn test_menu_opens_on_the_current_place() {
        let places = on_day(test_days::CELLAR);
        assert_eq!(menu_opening(Place::Cellar, &places), 2);
    }

    #[test]
    fn test_unavailable_place_sends_back_to_the_garden() {
        assert_eq!(
            settled(Place::Cellar, &on_day(test_days::MEADOW)),
            Place::Garden
        );
        assert_eq!(
            settled(Place::Meadow, &on_day(test_days::MEADOW)),
            Place::Meadow
        );
    }

    #[test]
    fn test_potager_opens_with_its_arrival_without_sky() {
        let before = Unlocks::default();
        let after = Unlocks {
            potager: true,
            ..Unlocks::default()
        };
        let places = |unlocks| {
            available(&PlaceContext {
                day: 1,
                fair_day: None,
                unlocks,
            })
        };
        assert_eq!(places(&before), [Place::Garden]);
        assert_eq!(places(&after), [Place::Garden, Place::Potager]);
        assert_eq!(settled(Place::Potager, &places(&before)), Place::Garden);
        assert!(!Place::Potager.shows_sky());
    }

    #[test]
    fn test_sky_follows_the_place() {
        assert!(Place::Garden.shows_sky());
        assert!(Place::Meadow.shows_sky());
        assert!(!Place::Cellar.shows_sky());
    }

    fn on_fair_day(fair_day: Option<FairDay>) -> Vec<Place> {
        available(&PlaceContext {
            day: 1,
            fair_day,
            unlocks: &Unlocks::default(),
        })
    }

    #[test]
    fn test_honey_fair_joins_the_menu_on_its_days_only() {
        assert_eq!(on_fair_day(None), [Place::Garden]);
        for day in [FairDay::First, FairDay::Second] {
            let places = on_fair_day(Some(day));
            assert_eq!(places, [Place::Garden, Place::HoneyFair]);
            assert!(has_menu(&places));
            assert_eq!(
                menu_lines(&places, Place::HoneyFair, 1),
                ["  Jardin", "> Fête du miel  (ici)"]
            );
        }
    }

    #[test]
    fn test_weathr_opens_on_the_honey_fair_on_its_days() {
        assert_eq!(opening(&on_fair_day(None)), Place::Garden);
        assert_eq!(
            opening(&on_fair_day(Some(FairDay::First))),
            Place::HoneyFair
        );
        assert_eq!(
            opening(&on_fair_day(Some(FairDay::Second))),
            Place::HoneyFair
        );
    }

    #[test]
    fn test_honey_fair_ends_back_in_the_garden() {
        assert_eq!(settled(Place::HoneyFair, &on_fair_day(None)), Place::Garden);
        assert!(Place::HoneyFair.shows_sky());
    }
}
