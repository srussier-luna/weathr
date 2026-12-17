use crate::progress::Progress;

/// Jour de jeu of the first season 2 Lettre for a save that never ran
/// season 1 past day 60.
pub const FIRST_DAY: usize = 61;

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

    /// Fixes the start once: the next Jour de jeu at the earliest. Returns
    /// whether the save changed.
    pub fn settle(progress: &mut Progress, today: usize) -> bool {
        let is_new = progress.season_two_day.is_none();
        progress
            .season_two_day
            .get_or_insert((today + 1).max(FIRST_DAY));
        is_new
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_new_save_starts_season_two_on_day_61() {
        let mut progress = Progress::default();
        assert!(SeasonTwo::settle(&mut progress, 1));
        let season = SeasonTwo::saved(&progress);
        assert_eq!(season.day(61), 61);
        assert_eq!(season.day(120), 120);
        assert!(!season.holds(60));
        assert!(season.holds(61));
    }

    #[test]
    fn test_a_save_past_day_60_starts_season_two_on_its_next_day() {
        let mut progress = Progress::default();
        SeasonTwo::settle(&mut progress, 60);
        assert_eq!(SeasonTwo::saved(&progress).day(61), 61);

        let mut late = Progress::default();
        SeasonTwo::settle(&mut late, 100);
        let season = SeasonTwo::saved(&late);
        assert_eq!(season.day(61), 101);
        assert_eq!(season.day(120), 160);
        assert_eq!(season.day(60), 60);
        assert!(!season.holds(100));
    }

    #[test]
    fn test_the_start_is_fixed_once() {
        let mut progress = Progress::default();
        SeasonTwo::settle(&mut progress, 100);
        assert!(!SeasonTwo::settle(&mut progress, 140));
        assert_eq!(progress.season_two_day, Some(101));
    }
}
