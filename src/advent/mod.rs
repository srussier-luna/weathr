pub mod chocolates;
pub mod chocolutin;
pub mod note;
pub mod view;

use chocolates::{CHOCOLATES, Chocolate};
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeSet;

pub const DAYS: u32 = CHOCOLATES.len() as u32;

#[derive(Clone, Copy)]
pub enum Cell {
    Received(&'static Chocolate),
    Missed,
    Closed(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    InPerson(NaiveDate),
    Note(NaiveDate),
}

impl Delivery {
    pub fn title(self) -> String {
        match self {
            Delivery::InPerson(date) => chocolutin::visit_title(date),
            Delivery::Note(date) => note::title(date),
        }
    }
}

pub fn deliveries(year: i32, received: &BTreeSet<u32>, notes: &BTreeSet<u32>) -> Vec<Delivery> {
    received
        .iter()
        .rev()
        .filter_map(|&day| {
            let date = NaiveDate::from_ymd_opt(year, 12, day)?;
            Some(if notes.contains(&day) {
                Delivery::Note(date)
            } else {
                Delivery::InPerson(date)
            })
        })
        .collect()
}

pub fn is_advent(date: NaiveDate) -> bool {
    date.month() == 12 && date.day() <= DAYS
}

pub fn day_index(day: u32) -> Option<usize> {
    usize::try_from(day.checked_sub(1)?).ok()
}

pub fn chocolate(day: u32) -> Option<&'static Chocolate> {
    CHOCOLATES.get(day_index(day)?)
}

pub fn due_day(received: &BTreeSet<u32>, today: NaiveDate) -> Option<u32> {
    (is_advent(today) && !received.contains(&today.day())).then_some(today.day())
}

pub fn cell(day: u32, received: &BTreeSet<u32>, today: NaiveDate) -> Cell {
    match chocolate(day) {
        Some(chocolate) if received.contains(&day) => Cell::Received(chocolate),
        _ if today.month() == 12 && day < today.day() => Cell::Missed,
        _ => Cell::Closed(day),
    }
}

pub fn cells(received: &BTreeSet<u32>, today: NaiveDate) -> Vec<Cell> {
    (1..=DAYS).map(|day| cell(day, received, today)).collect()
}

pub fn missed_days(
    received: &BTreeSet<u32>,
    today: NaiveDate,
    start: Option<NaiveDate>,
) -> impl Iterator<Item = u32> {
    (1..=DAYS).filter(move |&day| {
        matches!(cell(day, received, today), Cell::Missed)
            && start.is_none_or(|start| {
                NaiveDate::from_ymd_opt(today.year(), 12, day).is_some_and(|date| date >= start)
            })
    })
}

pub fn is_complete(days: &BTreeSet<u32>) -> bool {
    (1..=DAYS).all(|day| days.contains(&day))
}

pub fn opening_day(today: NaiveDate) -> u32 {
    if today.month() == 12 {
        today.day().min(DAYS)
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn december(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn test_advent_runs_from_the_first_to_the_twenty_fourth_of_december() {
        assert!(!is_advent(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()));
        assert!(is_advent(december(1)));
        assert!(is_advent(december(24)));
        assert!(!is_advent(december(25)));
        assert!(!is_advent(december(31)));
        assert!(!is_advent(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()));
    }

    #[test]
    fn test_deliveries_list_received_days_newest_first_and_tell_the_notes() {
        let received = BTreeSet::from([1, 2, 5]);
        let deliveries = deliveries(2026, &received, &BTreeSet::from([2]));
        assert_eq!(
            deliveries,
            [
                Delivery::InPerson(december(5)),
                Delivery::Note(december(2)),
                Delivery::InPerson(december(1)),
            ]
        );
        assert_eq!(deliveries[0].title(), "Chocolutin, 5 décembre");
        assert_eq!(deliveries[1].title(), "Mot de Chocolutin du 2 décembre");
        assert_eq!(deliveries[2].title(), "Chocolutin, 1er décembre");
        assert!(super::deliveries(2026, &BTreeSet::new(), &BTreeSet::new()).is_empty());
    }

    #[test]
    fn test_chocolate_of_the_day_is_its_number() {
        assert_eq!(chocolate(1).map(|c| c.name), Some(CHOCOLATES[0].name));
        assert_eq!(chocolate(24).map(|c| c.name), Some(CHOCOLATES[23].name));
        assert!(chocolate(0).is_none());
        assert!(chocolate(25).is_none());
    }

    #[test]
    fn test_chocolate_is_due_once_a_day_during_advent() {
        let mut received = BTreeSet::new();
        assert_eq!(due_day(&received, december(1)), Some(1));
        received.insert(1);
        assert_eq!(due_day(&received, december(1)), None);
        assert_eq!(due_day(&received, december(2)), Some(2));
        assert_eq!(due_day(&received, december(26)), None);
        assert_eq!(
            due_day(&received, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()),
            None
        );
    }

    #[test]
    fn test_cells_show_received_chocolates_empty_past_days_and_closed_doors() {
        let received = BTreeSet::from([1, 3]);
        let cells = cells(&received, december(4));
        assert_eq!(cells.len(), 24);
        assert!(
            matches!(cells[0], Cell::Received(chocolate) if chocolate.name == CHOCOLATES[0].name)
        );
        assert!(matches!(cells[1], Cell::Missed));
        assert!(matches!(cells[2], Cell::Received(_)));
        assert!(matches!(cells[3], Cell::Closed(4)));
        assert!(matches!(cells[23], Cell::Closed(24)));
    }

    #[test]
    fn test_after_christmas_every_unreceived_day_is_empty() {
        let cells = cells(&BTreeSet::from([24]), december(31));
        assert!(matches!(cells[0], Cell::Missed));
        assert!(matches!(cells[23], Cell::Received(_)));
    }

    #[test]
    fn test_days_missed_between_two_visits_are_the_only_ones_left() {
        let received = BTreeSet::from([1, 3]);
        assert!(missed_days(&received, december(3), None).eq([2]));
        assert!(missed_days(&received, december(4), None).eq([2]));
    }

    #[test]
    fn test_game_started_on_the_fifth_misses_no_day_before_its_start() {
        assert_eq!(
            missed_days(&BTreeSet::new(), december(5), Some(december(5))).next(),
            None
        );
        assert!(missed_days(&BTreeSet::new(), december(8), Some(december(5))).eq([5, 6, 7]));
        assert_eq!(
            missed_days(&BTreeSet::new(), december(1), Some(december(1))).next(),
            None
        );
    }

    #[test]
    fn test_older_game_away_from_the_first_misses_every_day_since() {
        let november = NaiveDate::from_ymd_opt(2026, 11, 20);
        assert!(missed_days(&BTreeSet::new(), december(5), november).eq([1, 2, 3, 4]));
        assert!(missed_days(&BTreeSet::new(), december(5), None).eq([1, 2, 3, 4]));
    }

    #[test]
    fn test_after_christmas_unreceived_days_stay_missed_until_the_new_year() {
        let received: BTreeSet<u32> = (2..=23).collect();
        assert!(missed_days(&received, december(26), None).eq([1, 24]));
        assert!(missed_days(&received, december(31), None).eq([1, 24]));
        assert_eq!(
            missed_days(
                &BTreeSet::new(),
                NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
                None
            )
            .next(),
            None
        );
    }

    #[test]
    fn test_no_missed_day_before_december() {
        assert_eq!(
            missed_days(
                &BTreeSet::new(),
                NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                None
            )
            .next(),
            None
        );
    }

    #[test]
    fn test_advent_is_complete_only_with_all_twenty_four_days() {
        assert!(is_complete(&(1..=DAYS).collect()));
        assert!(!is_complete(&(1..DAYS).collect()));
        assert!(!is_complete(&(2..=DAYS).collect()));
        assert!(!is_complete(&BTreeSet::new()));
    }

    #[test]
    fn test_calendar_opens_on_today_or_the_last_door() {
        assert_eq!(opening_day(december(7)), 7);
        assert_eq!(opening_day(december(28)), 24);
        assert_eq!(
            opening_day(NaiveDate::from_ymd_opt(2026, 11, 28).unwrap()),
            1
        );
    }
}
