use super::StorySource;
use crate::story::clock::StoryClock;
use crate::story::content::season_two::ROUTE;
use crate::story::event::{Beat, Entry};
use crate::story::season::{FIRST_DAY, SeasonTwo};

const POSTCARD_FIRST_DAY: usize = 40;
const POSTCARD_INTERVAL_DAYS: usize = 7;

/// Season 1 cards follow `CITIES` every 7 days until the Facteur's rest; season 2
/// cards follow the route from day 61, none after it.
pub struct Postcards {
    season_two: SeasonTwo,
}

impl Postcards {
    pub fn new(season_two: SeasonTwo) -> Self {
        Self { season_two }
    }
}

fn route_day(stop: usize) -> usize {
    FIRST_DAY + stop * POSTCARD_INTERVAL_DAYS
}

impl StorySource for Postcards {
    fn beats(&self, _clock: &StoryClock, today: usize) -> Vec<Beat> {
        let season_one = (0..)
            .map(|index| POSTCARD_FIRST_DAY + index * POSTCARD_INTERVAL_DAYS)
            .take_while(|day| *day <= today && *day < self.season_two.rest_days().start)
            .enumerate()
            .map(|(index, day)| Beat::mail(day, Entry::Postcard(index)));
        let route = (0..ROUTE.len())
            .map(|stop| (self.season_two.day(route_day(stop)), stop))
            .take_while(|(day, _)| *day <= today)
            .map(|(day, stop)| Beat::mail(day, Entry::RoutePostcard(stop)));
        season_one.chain(route).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn postcards(season_two: SeasonTwo, today: usize) -> Vec<(usize, Entry)> {
        let clock = StoryClock::new(NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), 0);
        Postcards::new(season_two)
            .beats(&clock, today)
            .into_iter()
            .filter_map(|beat| match beat.event {
                crate::story::event::StoryEvent::Mail(entry) => Some((beat.day, entry)),
                crate::story::event::StoryEvent::Arrival(_) => None,
            })
            .collect()
    }

    #[test]
    fn test_season_two_cards_follow_the_route_and_stop_before_day_114() {
        let cards = postcards(SeasonTwo::default(), 200);
        let route: Vec<(usize, Entry)> = cards
            .iter()
            .copied()
            .filter(|(_, entry)| matches!(entry, Entry::RoutePostcard(_)))
            .collect();

        assert_eq!(route.len(), ROUTE.len());
        assert_eq!(route.first(), Some(&(61, Entry::RoutePostcard(0))));
        assert_eq!(route.last(), Some(&(110, Entry::RoutePostcard(7))));
        assert!(cards.iter().all(|(day, _)| !(114..).contains(day)));
        assert_eq!(
            cards
                .iter()
                .filter(|(_, entry)| matches!(entry, Entry::Postcard(_)))
                .count(),
            3
        );
    }

    #[test]
    fn test_route_includes_georgia_and_kazakhstan() {
        let countries: Vec<&str> = ROUTE.iter().map(|city| city.country).collect();
        assert!(countries.contains(&"Géorgie"));
        assert!(countries.contains(&"Kazakhstan"));
    }

    #[test]
    fn test_a_late_season_two_keeps_season_one_cards_and_shifts_the_route() {
        let late = SeasonTwo::starting_on(101);
        let cards = postcards(late, 300);

        let before = postcards(late, 100);
        assert_eq!(&cards[..before.len()], before.as_slice());
        assert!(
            before
                .iter()
                .all(|(_, entry)| matches!(entry, Entry::Postcard(_)))
        );
        assert_eq!(before.last(), Some(&(96, Entry::Postcard(8))));
        let route: Vec<usize> = cards
            .iter()
            .filter(|(_, entry)| matches!(entry, Entry::RoutePostcard(_)))
            .map(|(day, _)| *day)
            .collect();
        assert_eq!(route, [101, 108, 115, 122, 129, 136, 143, 150]);
        assert!(cards.iter().all(|(day, _)| *day < late.day(114)));
    }
}
