use super::StorySource;
use crate::story::clock::StoryClock;
use crate::story::event::{Beat, Entry, Thing};
use crate::story::season::SeasonTwo;

const ARRIVALS: [(usize, Thing); 25] = [
    (3, Thing::Cat),
    (4, Thing::Bench),
    (6, Thing::CatBow),
    (8, Thing::Footprints),
    (9, Thing::Dog),
    (12, Thing::Owl),
    (13, Thing::Well),
    (15, Thing::Bone),
    (17, Thing::Key),
    (18, Thing::Duck),
    (21, Thing::Snail),
    (22, Thing::Treehouse),
    (24, Thing::OwlFriend),
    (26, Thing::BlueLantern),
    (27, Thing::Squirrel),
    (30, Thing::Frog),
    (31, Thing::Garland),
    (33, Thing::Kittens),
    (35, Thing::XMark),
    (40, Thing::Balloon),
    (42, Thing::Ducklings),
    (45, Thing::FoundObjects),
    (49, Thing::WeatherVane),
    (58, Thing::Bunting),
    (59, Thing::Chest),
];

pub struct Village {
    count: usize,
    season_two: SeasonTwo,
}

impl Village {
    pub fn new(count: usize, season_two: SeasonTwo) -> Self {
        Self { count, season_two }
    }

    fn day(&self, index: usize) -> usize {
        self.season_two.day(index + 1)
    }
}

impl StorySource for Village {
    fn beats(&self, _clock: &StoryClock, _today: usize) -> Vec<Beat> {
        let mail = (0..self.count).map(|index| Beat::mail(self.day(index), Entry::Main(index)));
        let arrivals = ARRIVALS
            .into_iter()
            .filter(|(number, _)| *number <= self.count)
            .map(|(number, thing)| Beat::arrival(self.day(number - 1), thing));
        mail.chain(arrivals).collect()
    }
}
