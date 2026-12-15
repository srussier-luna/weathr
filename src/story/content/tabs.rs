use super::{Series, series};
use crate::story::Entry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Letters,
    Postcards,
    Archives,
    Recipes,
    Gazettes,
    Advent,
    Arcanes,
}

const TABS: [Tab; 7] = [
    Tab::Letters,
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
            Tab::Letters => "Lettres",
            Tab::Postcards => "Cartes postales",
            Tab::Archives => "Archives",
            Tab::Recipes => "Recettes",
            Tab::Gazettes => "Gazettes",
            Tab::Advent => "Avent",
            Tab::Arcanes => "Arcanes",
        }
    }

    fn holds(self, entry: Entry) -> bool {
        if let Entry::Arcane(_) = entry {
            return self == Tab::Arcanes;
        }
        let tab = match series(entry) {
            Some(Series::Letter) => Tab::Letters,
            Some(Series::Postcard) => Tab::Postcards,
            Some(Series::Archive) => Tab::Archives,
            Some(Series::Recipe) => Tab::Recipes,
            None => Tab::Gazettes,
        };
        tab == self
    }
}

pub fn visible_tabs(read: &[(usize, Entry)], advent_count: usize) -> Vec<Tab> {
    TABS.into_iter()
        .filter(|&tab| match tab {
            Tab::Advent => advent_count > 0,
            _ => read.iter().any(|&(_, entry)| tab.holds(entry)),
        })
        .collect()
}

pub fn entries_in(read: &[(usize, Entry)], tab: Tab) -> Vec<usize> {
    read.iter()
        .enumerate()
        .filter(|&(_, &(_, entry))| tab.holds(entry))
        .map(|(index, _)| index)
        .collect()
}

pub fn count_in(read: &[(usize, Entry)], advent_count: usize, tab: Tab) -> usize {
    match tab {
        Tab::Advent => advent_count,
        _ => entries_in(read, tab).len(),
    }
}

pub fn entry_beside(
    read: &[(usize, Entry)],
    tab: Tab,
    selected: usize,
    step: isize,
) -> Option<(usize, usize)> {
    let beside = selected.checked_add_signed(step)?;
    entries_in(read, tab)
        .get(beside)
        .map(|&index| (beside, index))
}

pub fn opening_tab(read: &[(usize, Entry)], advent_count: usize) -> Tab {
    visible_tabs(read, advent_count)
        .first()
        .copied()
        .unwrap_or(Tab::Letters)
}

pub fn switch_tab(read: &[(usize, Entry)], advent_count: usize, tab: Tab, step: isize) -> Tab {
    let visible = visible_tabs(read, advent_count);
    match visible.iter().position(|&shown| shown == tab) {
        Some(position) => visible[position.saturating_add_signed(step).min(visible.len() - 1)],
        None => opening_tab(read, advent_count),
    }
}

pub fn has_neighbours(read: &[(usize, Entry)], advent_count: usize, tab: Tab) -> (bool, bool) {
    let visible = visible_tabs(read, advent_count);
    match visible.iter().position(|&shown| shown == tab) {
        Some(position) => (position > 0, position + 1 < visible.len()),
        None => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

        assert_eq!(entries_in(&read, Tab::Letters), vec![0, 2, 4]);
        assert_eq!(entries_in(&read, Tab::Recipes), vec![1, 5]);
        assert_eq!(entries_in(&read, Tab::Gazettes), vec![3]);
        assert!(entries_in(&read, Tab::Postcards).is_empty());
    }

    #[test]
    fn test_arcanes_get_their_own_tab() {
        let read = [
            (1, Entry::Main(0)),
            (2, Entry::Arcane(1)),
            (3, Entry::Gazette(0)),
        ];

        assert_eq!(entries_in(&read, Tab::Arcanes), vec![1]);
        assert_eq!(entries_in(&read, Tab::Gazettes), vec![2]);
        assert_eq!(
            visible_tabs(&read, 1),
            vec![Tab::Letters, Tab::Gazettes, Tab::Advent, Tab::Arcanes]
        );
    }

    #[test]
    fn test_tabs_without_a_read_entry_are_hidden() {
        assert_eq!(
            visible_tabs(&read(), 0),
            vec![Tab::Letters, Tab::Recipes, Tab::Gazettes]
        );
        assert!(visible_tabs(&[], 0).is_empty());
    }

    #[test]
    fn test_courrier_opens_on_letters_or_the_first_shown_tab() {
        assert_eq!(opening_tab(&read(), 0), Tab::Letters);
        assert_eq!(opening_tab(&[(3, Entry::Gazette(0))], 0), Tab::Gazettes);
        assert_eq!(opening_tab(&[], 0), Tab::Letters);
    }

    #[test]
    fn test_tab_switch_skips_hidden_tabs_and_clamps() {
        let read = read();

        assert_eq!(switch_tab(&read, 0, Tab::Letters, 1), Tab::Recipes);
        assert_eq!(switch_tab(&read, 0, Tab::Recipes, 1), Tab::Gazettes);
        assert_eq!(switch_tab(&read, 0, Tab::Gazettes, 1), Tab::Gazettes);
        assert_eq!(switch_tab(&read, 0, Tab::Recipes, -1), Tab::Letters);
        assert_eq!(switch_tab(&read, 0, Tab::Letters, -1), Tab::Letters);
        assert_eq!(switch_tab(&[], 0, Tab::Letters, 1), Tab::Letters);
    }

    #[test]
    fn test_selection_in_a_tab_maps_to_its_global_index() {
        let read = read();

        assert_eq!(entries_in(&read, Tab::Recipes).get(1), Some(&5));
        assert_eq!(entries_in(&read, Tab::Letters).get(1), Some(&2));
        assert_eq!(entries_in(&read, Tab::Letters).get(3), None);
    }

    #[test]
    fn test_entry_beside_stays_in_its_tab_across_days() {
        let read = read();

        assert_eq!(entry_beside(&read, Tab::Letters, 1, 1), Some((2, 4)));
        assert_eq!(entry_beside(&read, Tab::Letters, 1, -1), Some((0, 0)));
        assert_eq!(entry_beside(&read, Tab::Recipes, 0, 1), Some((1, 5)));
        assert_eq!(entry_beside(&read, Tab::Recipes, 1, -1), Some((0, 1)));
    }

    #[test]
    fn test_entry_beside_stops_at_both_ends_of_the_tab() {
        let read = read();

        assert_eq!(entry_beside(&read, Tab::Letters, 0, -1), None);
        assert_eq!(entry_beside(&read, Tab::Letters, 2, 1), None);
        assert_eq!(entry_beside(&read, Tab::Gazettes, 0, -1), None);
        assert_eq!(entry_beside(&read, Tab::Gazettes, 0, 1), None);
    }

    #[test]
    fn test_neighbours_follow_the_shown_tabs() {
        let read = read();

        assert_eq!(has_neighbours(&read, 0, Tab::Letters), (false, true));
        assert_eq!(has_neighbours(&read, 0, Tab::Recipes), (true, true));
        assert_eq!(has_neighbours(&read, 0, Tab::Gazettes), (true, false));
        assert_eq!(has_neighbours(&read, 0, Tab::Postcards), (false, false));
        assert_eq!(has_neighbours(&[], 0, Tab::Letters), (false, false));
    }

    #[test]
    fn test_advent_tab_shows_last_once_a_day_is_received() {
        assert!(!visible_tabs(&read(), 0).contains(&Tab::Advent));
        assert_eq!(
            visible_tabs(&read(), 1),
            vec![Tab::Letters, Tab::Recipes, Tab::Gazettes, Tab::Advent]
        );
        assert_eq!(Tab::Advent.label(), "Avent");
    }

    #[test]
    fn test_tab_switch_reaches_the_advent_tab() {
        let read = read();

        assert_eq!(switch_tab(&read, 1, Tab::Gazettes, 1), Tab::Advent);
        assert_eq!(switch_tab(&read, 1, Tab::Advent, 1), Tab::Advent);
        assert_eq!(switch_tab(&read, 1, Tab::Advent, -1), Tab::Gazettes);
        assert_eq!(has_neighbours(&read, 1, Tab::Gazettes), (true, true));
        assert_eq!(has_neighbours(&read, 1, Tab::Advent), (true, false));
    }

    #[test]
    fn test_advent_tab_holds_no_timeline_entry() {
        assert!(entries_in(&read(), Tab::Advent).is_empty());
        assert_eq!(entries_in(&read(), Tab::Letters), vec![0, 2, 4]);
    }

    #[test]
    fn test_advent_tab_counts_its_days_and_timeline_tabs_their_entries() {
        let read = read();

        assert_eq!(count_in(&read, 1, Tab::Advent), 1);
        assert_eq!(count_in(&read, 0, Tab::Advent), 0);
        assert_eq!(count_in(&read, 1, Tab::Letters), 3);
        assert_eq!(count_in(&read, 1, Tab::Postcards), 0);
    }
}
