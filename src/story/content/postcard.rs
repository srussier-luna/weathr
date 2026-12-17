use super::chronicles::{CITIES, City};
use super::season_two::ROUTE;
use super::{LETTER_FOOTER, MailContent, REREAD_LETTER_FOOTER, ReadContext, text};
use crate::overlay::{Frame, Line, View};
use crate::progress::Progress;
use crate::story::Entry;

/// A Carte postale from Sam: season 1 cycles through `CITIES`, season 2
/// follows its own `ROUTE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Card {
    City(usize),
    Route(usize),
}

impl Card {
    pub fn of(entry: Entry) -> Option<Card> {
        match entry {
            Entry::Postcard(index) => Some(Card::City(index)),
            Entry::RoutePostcard(stop) => Some(Card::Route(stop)),
            _ => None,
        }
    }

    pub fn city(self) -> &'static City {
        match self {
            Card::City(index) => &CITIES[index % CITIES.len()],
            Card::Route(stop) => &ROUTE[stop],
        }
    }

    pub fn weather(self, progress: &Progress) -> Option<&String> {
        match self {
            Card::City(index) => progress.postcard_weather.get(&index),
            Card::Route(stop) => progress.route_weather.get(&stop),
        }
    }

    /// Keeps the weather of the card's place, frozen at delivery.
    pub fn keep_weather(self, progress: &mut Progress, weather: String) {
        match self {
            Card::City(index) => progress.postcard_weather.insert(index, weather),
            Card::Route(stop) => progress.route_weather.insert(stop, weather),
        };
    }
}

pub struct Postcard {
    card: Card,
    counter: String,
}

impl Postcard {
    pub fn new(card: Card, counter: String) -> Self {
        Self { card, counter }
    }
}

impl MailContent for Postcard {
    fn compose(&self, ctx: &ReadContext) -> View {
        View {
            title: format!(
                "Carte postale {} : {}",
                self.counter,
                postcard_title(self.card)
            ),
            lines: postcard_lines(self.card, ctx.progress),
            footer: ctx.footer(LETTER_FOOTER, REREAD_LETTER_FOOTER).to_string(),
            frame: Frame::Postcard,
        }
    }
}

pub fn postcard_lines(card: Card, progress: &Progress) -> Vec<Line> {
    let weather = card
        .weather(progress)
        .map_or("La météo s'est perdue en route.", String::as_str);
    card.city()
        .note
        .lines()
        .chain([weather])
        .map(text)
        .chain([Line::Blank, text("— Sam")])
        .collect()
}

pub fn postcard_title(card: Card) -> String {
    let city = card.city();
    format!("{}, {}", city.name, city.country)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|line| match line {
                Line::Text(text) => text.clone(),
                Line::Blank => String::new(),
                _ => panic!("unexpected line"),
            })
            .collect()
    }

    #[test]
    fn test_route_card_shows_every_line_then_its_own_weather() {
        let mut progress = Progress::default();
        progress.postcard_weather.insert(0, "Ailleurs.".to_string());
        Card::Route(0).keep_weather(&mut progress, "Il neige à Mestia.".to_string());

        let lines = texts(&postcard_lines(Card::Route(0), &progress));

        let note: Vec<&str> = ROUTE[0].note.lines().collect();
        assert!((4..=6).contains(&note.len()));
        assert_eq!(&lines[..note.len()], note.as_slice());
        assert_eq!(lines[note.len()..], ["Il neige à Mestia.", "", "— Sam"]);
        assert_eq!(postcard_title(Card::Route(0)), "Mestia, Géorgie");
    }

    #[test]
    fn test_every_card_has_four_to_six_lines() {
        for city in CITIES.iter().chain(&ROUTE) {
            assert!(
                (4..=6).contains(&city.note.lines().count()),
                "{}",
                city.name
            );
        }
    }

    #[test]
    fn test_season_one_card_shows_every_line_then_its_weather() {
        let mut progress = Progress::default();
        progress.route_weather.insert(0, "Ailleurs.".to_string());

        let lines = texts(&postcard_lines(Card::City(0), &progress));

        let note: Vec<&str> = CITIES[0].note.lines().collect();
        assert_eq!(&lines[..note.len()], note.as_slice());
        assert_eq!(
            lines[note.len()..],
            ["La météo s'est perdue en route.", "", "— Sam"]
        );
    }
}
