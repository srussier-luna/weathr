use super::StorySource;
use crate::story::clock::StoryClock;
use crate::story::content::letters::{CREEPY_LETTER_COUNT, CREEPY_LETTERS};
use crate::story::event::{Beat, Entry, Thing};
use crate::story::season::SeasonTwo;

const CREEPY_FIRST_DAY: usize = 5;
const CREEPY_INTERVAL_DAYS: usize = 4;

const ARRIVALS: [(usize, Thing); 4] = [
    (3, Thing::WetFootprints),
    (5, Thing::Silhouette),
    (8, Thing::WhisperingWell),
    (11, Thing::Staring),
];

pub struct Creepy {
    season_two: SeasonTwo,
}

impl Creepy {
    pub fn new(season_two: SeasonTwo) -> Self {
        Self { season_two }
    }

    /// Season 1 Lettres keep their day, the last one included (day 61).
    fn day(&self, index: usize) -> usize {
        let day = CREEPY_FIRST_DAY + index * CREEPY_INTERVAL_DAYS;
        if index < CREEPY_LETTERS.len() {
            day
        } else {
            self.season_two.day(day)
        }
    }
}

impl StorySource for Creepy {
    fn beats(&self, _clock: &StoryClock, _today: usize) -> Vec<Beat> {
        let mail =
            (0..CREEPY_LETTER_COUNT).map(|index| Beat::mail(self.day(index), Entry::Creepy(index)));
        let arrivals = ARRIVALS
            .into_iter()
            .map(|(number, thing)| Beat::arrival(self.day(number - 1), thing));
        mail.chain(arrivals).collect()
    }
}
