use super::StorySource;
use crate::story::clock::StoryClock;
use crate::story::event::{Beat, Entry, Thing};
use crate::story::season::SeasonTwo;

const ARRIVALS: [(usize, Thing); 31] = [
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
    (66, Thing::Potager),
    (72, Thing::Hens),
    (79, Thing::Hive),
    (82, Thing::Goat),
    (97, Thing::PotagerFence),
    (110, Thing::Scarecrow),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::content::season_two::{CHOICES, LETTERS};
    use crate::story::season::FIRST_DAY;

    fn arrival_day(thing: Thing) -> usize {
        ARRIVALS
            .into_iter()
            .find(|(_, arrived)| *arrived == thing)
            .map(|(day, _)| day)
            .unwrap()
    }

    fn choice(id: &str) -> &'static crate::story::content::letters::Choice {
        CHOICES.iter().find(|choice| choice.id == id).unwrap()
    }

    #[test]
    fn test_potager_variants_arrive_with_the_letter_that_tells_them() {
        assert_eq!(
            arrival_day(Thing::PotagerFence),
            choice("fence").echo_letter
        );
        assert_eq!(
            arrival_day(Thing::Scarecrow),
            choice("scarecrow").echo_letter
        );
        assert_eq!(arrival_day(Thing::Hive), choice("hive").echo_letter);
        assert!(arrival_day(Thing::Potager) <= choice("seeds").letter);
    }

    fn first_letter_of(sender: &str) -> usize {
        let index = LETTERS
            .iter()
            .position(|(written_by, _)| *written_by == sender)
            .unwrap();
        FIRST_DAY + index
    }

    #[test]
    fn test_hens_and_goat_arrive_with_their_first_letter() {
        assert_eq!(
            arrival_day(Thing::Hens),
            first_letter_of("Cocotte, la poule")
        );
        assert_eq!(
            arrival_day(Thing::Goat),
            first_letter_of("Capucine, la chèvre")
        );
        for id in ["coop", "rooster"] {
            assert!(arrival_day(Thing::Hens) <= choice(id).echo_letter, "{id}");
        }
        for id in ["goat_bell", "goat_rope"] {
            assert!(arrival_day(Thing::Goat) <= choice(id).echo_letter, "{id}");
        }
    }
}
