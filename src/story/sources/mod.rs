mod archives;
mod correspondents;
mod creepy;
mod gazettes;
mod postcards;
mod recipes;
mod village;

use super::clock::StoryClock;
use super::event::{Beat, StoryEvent};
use super::season::SeasonTwo;

pub use recipes::{Recipes, diet_letter_day};

pub trait StorySource {
    fn beats(&self, clock: &StoryClock, today: usize) -> Vec<Beat>;
}

pub fn registered(
    village_count: usize,
    season_two: SeasonTwo,
    recipes: Recipes,
) -> Vec<Box<dyn StorySource>> {
    let sources: Vec<Box<dyn StorySource>> = vec![
        Box::new(village::Village::new(village_count, season_two)),
        Box::new(correspondents::SAM.in_season(season_two)),
        Box::new(correspondents::NEIGHBOURS.in_season(season_two)),
        Box::new(correspondents::MARCEL.in_season(season_two)),
        Box::new(archives::Archives),
        Box::new(creepy::Creepy::new(season_two)),
        Box::new(gazettes::Gazettes),
        Box::new(recipes),
        Box::new(postcards::Postcards::new(season_two)),
    ];
    sources
        .into_iter()
        .map(|source| Box::new(Resting { source, season_two }) as Box<dyn StorySource>)
        .collect()
}

/// No mail on the Facteur's days off: it comes with him on his return.
struct Resting {
    source: Box<dyn StorySource>,
    season_two: SeasonTwo,
}

impl StorySource for Resting {
    fn beats(&self, clock: &StoryClock, today: usize) -> Vec<Beat> {
        let mut beats = self.source.beats(clock, today);
        for beat in &mut beats {
            if let StoryEvent::Mail(_) = beat.event {
                beat.day = self.season_two.delivery_day(beat.day);
            }
        }
        beats
    }
}
