use super::{Series, series};
use crate::story::Entry;
use crate::story::season::SeasonTwo;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Season {
    One,
    Two,
}

impl Season {
    const ALL: [Season; 2] = [Season::One, Season::Two];

    pub fn of(day: usize, season_two: SeasonTwo) -> Season {
        if season_two.holds(day) {
            Season::Two
        } else {
            Season::One
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Season::One => "Saison 1",
            Season::Two => "Saison 2",
        }
    }

    pub fn from_key(key: char) -> Option<Season> {
        match key {
            '1' => Some(Season::One),
            '2' => Some(Season::Two),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Letters(Season),
    Postcards,
    Archives,
    Recipes,
    Gazettes,
    Advent,
    Arcanes,
}

const TABS: [Tab; 7] = [
    Tab::Letters(Season::One),
    Tab::Postcards,
    Tab::Archives,
    Tab::Recipes,
    Tab::Gazettes,
    Tab::Advent,
    Tab::Arcanes,
];

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Tab::Letters(_) => "Lettres",
            Tab::Postcards => "Cartes postales",
            Tab::Archives => "Archives",
            Tab::Recipes => "Recettes",
            Tab::Gazettes => "Gazettes",
            Tab::Advent => "Avent",
            Tab::Arcanes => "Arcanes",
        }
    }

    fn holds(self, (day, entry): (usize, Entry), season_two: SeasonTwo) -> bool {
        if let Entry::Arcane(_) = entry {
            return self == Tab::Arcanes;
        }
        let tab = match series(entry) {
            Some(Series::Letter) => Tab::Letters(Season::of(day, season_two)),
            Some(Series::Postcard) => Tab::Postcards,
            Some(Series::Archive) => Tab::Archives,
            Some(Series::Recipe) => Tab::Recipes,
            None => Tab::Gazettes,
        };
        tab == self
    }
}

/// Same place in the first row of tabs: every season of Lettres shares one.
pub fn same_slot(a: Tab, b: Tab) -> bool {
    matches!((a, b), (Tab::Letters(_), Tab::Letters(_))) || a == b
}

/// Seasons with a read Lettre, oldest first: the second row of the Lettres tab.
pub fn letter_seasons(read: &[(usize, Entry)], season_two: SeasonTwo) -> Vec<Season> {
    Season::ALL
        .into_iter()
        .filter(|&season| {
            read.iter()
                .any(|&item| Tab::Letters(season).holds(item, season_two))
        })
        .collect()
}

/// The first row of tabs; the Lettres slot opens on the latest season.
pub fn visible_tabs(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    advent_count: usize,
) -> Vec<Tab> {
    TABS.into_iter()
        .filter_map(|tab| match tab {
            Tab::Advent => (advent_count > 0).then_some(tab),
            Tab::Letters(_) => letter_seasons(read, season_two)
                .last()
                .map(|&season| Tab::Letters(season)),
            _ => read
                .iter()
                .any(|&item| tab.holds(item, season_two))
                .then_some(tab),
        })
        .collect()
}

/// The Lettres tab of another season, when that season has read Lettres.
pub fn season_tab(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    tab: Tab,
    season: Season,
) -> Option<Tab> {
    (matches!(tab, Tab::Letters(_)) && letter_seasons(read, season_two).contains(&season))
        .then_some(Tab::Letters(season))
}

pub fn entries_in(read: &[(usize, Entry)], season_two: SeasonTwo, tab: Tab) -> Vec<usize> {
    read.iter()
        .enumerate()
        .filter(|&(_, &item)| tab.holds(item, season_two))
        .map(|(index, _)| index)
        .collect()
}

pub fn count_in(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    advent_count: usize,
    tab: Tab,
) -> usize {
    match tab {
        Tab::Advent => advent_count,
        _ => entries_in(read, season_two, tab).len(),
    }
}

pub fn entry_beside(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    tab: Tab,
    selected: usize,
    step: isize,
) -> Option<(usize, usize)> {
    let beside = selected.checked_add_signed(step)?;
    entries_in(read, season_two, tab)
        .get(beside)
        .map(|&index| (beside, index))
}

pub fn opening_tab(read: &[(usize, Entry)], season_two: SeasonTwo, advent_count: usize) -> Tab {
    visible_tabs(read, season_two, advent_count)
        .first()
        .copied()
        .unwrap_or(Tab::Letters(Season::One))
}

pub fn switch_tab(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    advent_count: usize,
    tab: Tab,
    step: isize,
) -> Tab {
    let visible = visible_tabs(read, season_two, advent_count);
    match visible.iter().position(|&shown| same_slot(shown, tab)) {
        Some(position) => {
            let target = visible[position.saturating_add_signed(step).min(visible.len() - 1)];
            if same_slot(target, tab) { tab } else { target }
        }
        None => opening_tab(read, season_two, advent_count),
    }
}

pub fn has_neighbours(
    read: &[(usize, Entry)],
    season_two: SeasonTwo,
    advent_count: usize,
    tab: Tab,
) -> (bool, bool) {
    let visible = visible_tabs(read, season_two, advent_count);
    match visible.iter().position(|&shown| same_slot(shown, tab)) {
        Some(position) => (position > 0, position + 1 < visible.len()),
        None => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::season::FIRST_DAY;

    const SEASON_TWO: SeasonTwo = SeasonTwo::starting_on(FIRST_DAY);

    fn read() -> Vec<(usize, Entry)> {
        vec![
            (1, Entry::Main(0)),
            (2, Entry::Recipe(0)),
            (2, Entry::Sam(0)),
            (3, Entry::Gazette(0)),
            (4, Entry::DietLetter),
            (5, Entry::Recipe(1)),
        ]
    }

    #[test]
    fn test_entries_group_per_tab() {
        let read = read();

        assert_eq!(
            entries_in(&read, SEASON_TWO, Tab::Letters(Season::One)),
            vec![0, 2, 4]
        );
        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Recipes), vec![1, 5]);
        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Gazettes), vec![3]);
        assert!(entries_in(&read, SEASON_TWO, Tab::Postcards).is_empty());
    }

    #[test]
    fn test_arcanes_get_their_own_tab() {
        let read = [
            (1, Entry::Main(0)),
            (2, Entry::Arcane(1)),
            (3, Entry::Gazette(0)),
        ];

        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Arcanes), vec![1]);
        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Gazettes), vec![2]);
        assert_eq!(
            visible_tabs(&read, SEASON_TWO, 1),
            vec![
                Tab::Letters(Season::One),
                Tab::Gazettes,
                Tab::Advent,
                Tab::Arcanes
            ]
        );
    }

    #[test]
    fn test_tabs_without_a_read_entry_are_hidden() {
        assert_eq!(
            visible_tabs(&read(), SEASON_TWO, 0),
            vec![Tab::Letters(Season::One), Tab::Recipes, Tab::Gazettes]
        );
        assert!(visible_tabs(&[], SEASON_TWO, 0).is_empty());
    }

    #[test]
    fn test_courrier_opens_on_letters_or_the_first_shown_tab() {
        assert_eq!(
            opening_tab(&read(), SEASON_TWO, 0),
            Tab::Letters(Season::One)
        );
        assert_eq!(
            opening_tab(&[(3, Entry::Gazette(0))], SEASON_TWO, 0),
            Tab::Gazettes
        );
        assert_eq!(opening_tab(&[], SEASON_TWO, 0), Tab::Letters(Season::One));
    }

    #[test]
    fn test_tab_switch_skips_hidden_tabs_and_clamps() {
        let read = read();

        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Letters(Season::One), 1),
            Tab::Recipes
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Recipes, 1),
            Tab::Gazettes
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Gazettes, 1),
            Tab::Gazettes
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Recipes, -1),
            Tab::Letters(Season::One)
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Letters(Season::One), -1),
            Tab::Letters(Season::One)
        );
        assert_eq!(
            switch_tab(&[], SEASON_TWO, 0, Tab::Letters(Season::One), 1),
            Tab::Letters(Season::One)
        );
    }

    #[test]
    fn test_selection_in_a_tab_maps_to_its_global_index() {
        let read = read();

        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Recipes).get(1), Some(&5));
        assert_eq!(
            entries_in(&read, SEASON_TWO, Tab::Letters(Season::One)).get(1),
            Some(&2)
        );
        assert_eq!(
            entries_in(&read, SEASON_TWO, Tab::Letters(Season::One)).get(3),
            None
        );
    }

    #[test]
    fn test_entry_beside_stays_in_its_tab_across_days() {
        let read = read();

        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Letters(Season::One), 1, 1),
            Some((2, 4))
        );
        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Letters(Season::One), 1, -1),
            Some((0, 0))
        );
        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Recipes, 0, 1),
            Some((1, 5))
        );
        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Recipes, 1, -1),
            Some((0, 1))
        );
    }

    #[test]
    fn test_entry_beside_stops_at_both_ends_of_the_tab() {
        let read = read();

        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Letters(Season::One), 0, -1),
            None
        );
        assert_eq!(
            entry_beside(&read, SEASON_TWO, Tab::Letters(Season::One), 2, 1),
            None
        );
        assert_eq!(entry_beside(&read, SEASON_TWO, Tab::Gazettes, 0, -1), None);
        assert_eq!(entry_beside(&read, SEASON_TWO, Tab::Gazettes, 0, 1), None);
    }

    #[test]
    fn test_neighbours_follow_the_shown_tabs() {
        let read = read();

        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 0, Tab::Letters(Season::One)),
            (false, true)
        );
        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 0, Tab::Recipes),
            (true, true)
        );
        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 0, Tab::Gazettes),
            (true, false)
        );
        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 0, Tab::Postcards),
            (false, false)
        );
        assert_eq!(
            has_neighbours(&[], SEASON_TWO, 0, Tab::Letters(Season::One)),
            (false, false)
        );
    }

    #[test]
    fn test_advent_tab_shows_last_once_a_day_is_received() {
        assert!(!visible_tabs(&read(), SEASON_TWO, 0).contains(&Tab::Advent));
        assert_eq!(
            visible_tabs(&read(), SEASON_TWO, 1),
            vec![
                Tab::Letters(Season::One),
                Tab::Recipes,
                Tab::Gazettes,
                Tab::Advent
            ]
        );
        assert_eq!(Tab::Advent.label(), "Avent");
    }

    #[test]
    fn test_tab_switch_reaches_the_advent_tab() {
        let read = read();

        assert_eq!(
            switch_tab(&read, SEASON_TWO, 1, Tab::Gazettes, 1),
            Tab::Advent
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 1, Tab::Advent, 1),
            Tab::Advent
        );
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 1, Tab::Advent, -1),
            Tab::Gazettes
        );
        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 1, Tab::Gazettes),
            (true, true)
        );
        assert_eq!(
            has_neighbours(&read, SEASON_TWO, 1, Tab::Advent),
            (true, false)
        );
    }

    #[test]
    fn test_advent_tab_holds_no_timeline_entry() {
        assert!(entries_in(&read(), SEASON_TWO, Tab::Advent).is_empty());
        assert_eq!(
            entries_in(&read(), SEASON_TWO, Tab::Letters(Season::One)),
            vec![0, 2, 4]
        );
    }

    #[test]
    fn test_advent_tab_counts_its_days_and_timeline_tabs_their_entries() {
        let read = read();

        assert_eq!(count_in(&read, SEASON_TWO, 1, Tab::Advent), 1);
        assert_eq!(count_in(&read, SEASON_TWO, 0, Tab::Advent), 0);
        assert_eq!(count_in(&read, SEASON_TWO, 1, Tab::Letters(Season::One)), 3);
        assert_eq!(count_in(&read, SEASON_TWO, 1, Tab::Postcards), 0);
    }

    fn two_seasons() -> Vec<(usize, Entry)> {
        vec![
            (1, Entry::Main(0)),
            (2, Entry::Gazette(0)),
            (60, Entry::Main(59)),
            (61, Entry::Main(60)),
            (62, Entry::Sam(3)),
        ]
    }

    #[test]
    fn test_season_follows_the_day() {
        assert_eq!(Season::of(1, SEASON_TWO), Season::One);
        assert_eq!(Season::of(60, SEASON_TWO), Season::One);
        assert_eq!(Season::of(61, SEASON_TWO), Season::Two);
    }

    #[test]
    fn test_season_split_follows_the_save_start() {
        let late = SeasonTwo::starting_on(101);
        let read = vec![
            (60, Entry::Main(59)),
            (61, Entry::Creepy(14)),
            (101, Entry::Main(60)),
        ];

        assert_eq!(Season::of(100, late), Season::One);
        assert_eq!(Season::of(101, late), Season::Two);
        assert_eq!(
            entries_in(&read, late, Tab::Letters(Season::One)),
            vec![0, 1]
        );
        assert_eq!(entries_in(&read, late, Tab::Letters(Season::Two)), vec![2]);
    }

    #[test]
    fn test_one_season_shows_no_second_row() {
        assert_eq!(letter_seasons(&read(), SEASON_TWO), vec![Season::One]);
    }

    #[test]
    fn test_lettres_split_per_season_and_open_on_the_latest() {
        let read = two_seasons();

        assert_eq!(
            letter_seasons(&read, SEASON_TWO),
            vec![Season::One, Season::Two]
        );
        assert_eq!(
            visible_tabs(&read, SEASON_TWO, 0),
            vec![Tab::Letters(Season::Two), Tab::Gazettes]
        );
        assert_eq!(opening_tab(&read, SEASON_TWO, 0), Tab::Letters(Season::Two));
        assert_eq!(
            entries_in(&read, SEASON_TWO, Tab::Letters(Season::One)),
            vec![0, 2]
        );
        assert_eq!(
            entries_in(&read, SEASON_TWO, Tab::Letters(Season::Two)),
            vec![3, 4]
        );
        assert_eq!(entries_in(&read, SEASON_TWO, Tab::Gazettes), vec![1]);
    }

    #[test]
    fn test_season_keys_switch_only_inside_lettres() {
        let read = two_seasons();
        let second = Tab::Letters(Season::Two);

        assert_eq!(
            season_tab(&read, SEASON_TWO, second, Season::One),
            Some(Tab::Letters(Season::One))
        );
        assert_eq!(
            season_tab(&read, SEASON_TWO, Tab::Gazettes, Season::One),
            None
        );
        assert_eq!(
            season_tab(
                &super::tests::read(),
                SEASON_TWO,
                Tab::Letters(Season::One),
                Season::Two
            ),
            None
        );
    }

    #[test]
    fn test_first_row_moves_from_any_season_of_lettres() {
        let read = two_seasons();
        let first = Tab::Letters(Season::One);

        assert_eq!(switch_tab(&read, SEASON_TWO, 0, first, 1), Tab::Gazettes);
        assert_eq!(switch_tab(&read, SEASON_TWO, 0, first, -1), first);
        assert_eq!(
            switch_tab(&read, SEASON_TWO, 0, Tab::Gazettes, -1),
            Tab::Letters(Season::Two)
        );
        assert_eq!(has_neighbours(&read, SEASON_TWO, 0, first), (false, true));
    }
}
