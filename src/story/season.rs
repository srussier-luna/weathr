use crate::progress::Progress;
use std::ops::Range;

/// Jour de jeu of the first season 2 Lettre when there is no rest before it
/// (`--day N`, tests): story day N is then Jour de jeu N.
pub const FIRST_DAY: usize = 61;
/// Jours de jeu the Facteur takes off between the seasons: no mail.
pub const REST_DAYS: usize = 2;

/// Where season 2 starts for one save: every season 2 day (61 to 120) shifts
/// by the same offset, so mail already delivered to an older save never moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeasonTwo {
    start: usize,
}

impl Default for SeasonTwo {
    fn default() -> Self {
        Self::starting_on(FIRST_DAY)
    }
}

impl SeasonTwo {
    pub const fn starting_on(start: usize) -> Self {
        Self { start }
    }

    pub fn saved(progress: &Progress) -> Self {
        progress
            .season_two_day
            .map_or_else(Self::default, Self::starting_on)
    }

    /// Fixes the start once: after the Facteur's rest, which begins on the
    /// next Jour de jeu at the earliest. Returns whether the save changed.
    pub fn settle(progress: &mut Progress, today: usize) -> bool {
        let is_new = progress.season_two_day.is_none();
        progress
            .season_two_day
            .get_or_insert((today + 1).max(FIRST_DAY) + REST_DAYS);
        is_new
    }

    /// Jour de jeu of Lettre 61.
    pub fn start(self) -> usize {
        self.start
    }

    /// The save's Jour de jeu for story day `day`: season 1 days stay put,
    /// season 2 days (61 to 120) shift to the save's start.
    pub fn day(self, day: usize) -> usize {
        match day.checked_sub(FIRST_DAY) {
            Some(offset) => self.start + offset,
            None => day,
        }
    }

    pub fn holds(self, day: usize) -> bool {
        day >= self.start
    }

    /// The Facteur's days off, right before the start; none when season 2
    /// starts on day 61.
    pub fn rest_days(self) -> Range<usize> {
        let first = if self.start >= FIRST_DAY + REST_DAYS {
            self.start - REST_DAYS
        } else {
            self.start
        };
        first..self.start
    }

    pub fn is_resting(self, day: usize) -> bool {
        self.rest_days().contains(&day)
    }

    /// Mail due on a day off waits for the Facteur's return.
    pub fn delivery_day(self, day: usize) -> usize {
        if self.is_resting(day) {
            self.start
        } else {
            day
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_new_save_starts_season_two_after_two_days_off() {
        let mut progress = Progress::default();
        assert!(SeasonTwo::settle(&mut progress, 1));
        let season = SeasonTwo::saved(&progress);
        assert_eq!(season.day(61), 63);
        assert_eq!(season.day(120), 122);
        assert_eq!(season.rest_days(), 61..63);
        assert!(!season.holds(62));
        assert!(season.holds(63));
    }

    #[test]
    fn test_a_save_past_day_60_rests_from_its_next_day() {
        let mut progress = Progress::default();
        SeasonTwo::settle(&mut progress, 60);
        assert_eq!(SeasonTwo::saved(&progress).day(61), 63);

        let mut late = Progress::default();
        SeasonTwo::settle(&mut late, 100);
        let season = SeasonTwo::saved(&late);
        assert_eq!(season.rest_days(), 101..103);
        assert_eq!(season.day(61), 103);
        assert_eq!(season.day(120), 162);
        assert_eq!(season.day(60), 60);
        assert!(!season.holds(102));
    }

    #[test]
    fn test_the_start_is_fixed_once() {
        let mut progress = Progress::default();
        SeasonTwo::settle(&mut progress, 100);
        assert!(!SeasonTwo::settle(&mut progress, 140));
        assert_eq!(progress.season_two_day, Some(103));
    }

    #[test]
    fn test_mail_of_a_day_off_waits_for_the_start() {
        let season = SeasonTwo::starting_on(103);
        assert_eq!(season.delivery_day(100), 100);
        assert_eq!(season.delivery_day(101), 103);
        assert_eq!(season.delivery_day(102), 103);
        assert_eq!(season.delivery_day(104), 104);
    }

    #[test]
    fn test_a_start_on_day_61_has_no_day_off() {
        let season = SeasonTwo::default();
        assert!(season.rest_days().is_empty());
        assert_eq!(season.delivery_day(59), 59);
        assert_eq!(season.day(61), 61);
    }
}
