mod archives;
mod correspondents;
mod creepy;
mod gazettes;
mod postcards;
mod recipes;
mod village;

use super::clock::StoryClock;
use super::event::Beat;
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
    vec![
        Box::new(village::Village::new(village_count, season_two)),
        Box::new(correspondents::SAM.in_season(season_two)),
        Box::new(correspondents::NEIGHBOURS.in_season(season_two)),
        Box::new(correspondents::MARCEL.in_season(season_two)),
        Box::new(archives::Archives),
        Box::new(creepy::Creepy::new(season_two)),
        Box::new(gazettes::Gazettes),
        Box::new(recipes),
        Box::new(postcards::Postcards::new(season_two)),
    ]
}
