use super::StorySource;
use crate::story::clock::StoryClock;
use crate::story::content::chronicles::{MARCEL_LETTERS, NEIGHBOURS_LETTERS, SAM_LETTERS};
use crate::story::content::season_two;
use crate::story::event::{Beat, Entry};
use crate::story::season::{FIRST_DAY, SeasonTwo};

const SAM_DAYS: [usize; SAM_LETTERS.len() + season_two::SAM_LETTERS.len()] =
    [8, 14, 20, 26, 33, 65, 78, 92, 101, 114];
const NEIGHBOURS_DAYS: [usize; NEIGHBOURS_LETTERS.len() + season_two::NEIGHBOURS_LETTERS.len()] =
    [11, 18, 25, 36, 47, 64, 74, 85, 98, 111];
const MARCEL_DAYS: [usize; MARCEL_LETTERS.len() + season_two::MARCEL_LETTERS.len()] =
    [12, 21, 30, 44, 56, 66, 77, 88, 99, 112];

pub const SAM: Correspondent = Correspondent::new(&SAM_DAYS, Entry::Sam);
pub const NEIGHBOURS: Correspondent = Correspondent::new(&NEIGHBOURS_DAYS, Entry::Neighbours);
pub const MARCEL: Correspondent = Correspondent::new(&MARCEL_DAYS, Entry::Marcel);

/// `days` are story days: season 2 ones shift with the save's start.
pub struct Correspondent {
    days: &'static [usize],
    entry: fn(usize) -> Entry,
    season_two: SeasonTwo,
}

impl Correspondent {
    const fn new(days: &'static [usize], entry: fn(usize) -> Entry) -> Self {
        Self {
            days,
            entry,
            season_two: SeasonTwo::starting_on(FIRST_DAY),
        }
    }

    pub fn in_season(self, season_two: SeasonTwo) -> Self {
        Self { season_two, ..self }
    }
}

impl StorySource for Correspondent {
    fn beats(&self, _clock: &StoryClock, _today: usize) -> Vec<Beat> {
        self.days
            .iter()
            .enumerate()
            .map(|(index, day)| Beat::mail(self.season_two.day(*day), (self.entry)(index)))
            .collect()
    }
}
