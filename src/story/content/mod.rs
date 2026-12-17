pub mod arcanes;
pub mod chronicles;
mod diet_letter;
mod gazette;
pub mod letters;
pub mod neighbours_note;
mod night_postscript;
mod pocket_arcanes;
mod postcard;
mod previous_letters;
pub mod recipes;
pub mod santa_note;
pub mod season_two;
pub mod second_trail;
pub mod secret_trail;
pub mod tabs;
mod village;
mod written;

use super::clock::StoryClock;
use super::event::Entry;
use crate::overlay::{Frame, Line, View};
use crate::progress::Progress;
use arcanes::Arcane;
use chronicles::{
    ARCHIVES, MARCEL_LETTERS, MARCEL_SENDER, NEIGHBOURS_LETTERS, NEIGHBOURS_SENDER, SAM_LETTERS,
    SAM_SENDER,
};
use chrono::{Datelike, NaiveDate};
use diet_letter::DietLetter;
use gazette::Gazette;
use letters::{CREEPY_LETTERS, CREEPY_SENDER, Letter};
use night_postscript::NightPostscript;
use postcard::Postcard;
use recipes::{Diet, RECIPES, ROSE_SENDER};
use std::collections::BTreeSet;
use village::VillageLetter;
use written::Written;

pub use diet_letter::diet_checklist;
pub use night_postscript::is_night_hour;
pub use postcard::{Card, postcard_lines, postcard_title};

const LETTER_FOOTER: &str = "[c] suivante  [<] [>] parcourir  [l] sommaire  [Echap] fermer";
const INPUT_FOOTER: &str = "Tape ta réponse puis [Entrée]  [Echap] annuler";
pub const REREAD_LETTER_FOOTER: &str = "[<] [>] parcourir  [l] sommaire  [Echap] fermer";
pub const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
pub const WEEKDAYS: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];

pub fn day_and_month(date: NaiveDate) -> String {
    let day = match date.day() {
        1 => "1er".to_string(),
        day => day.to_string(),
    };
    format!("{day} {}", MONTHS[date.month0() as usize])
}

/// Content never fetches anything itself: everything a Lettre may read is passed in here.
pub struct ReadContext<'a> {
    pub letters: &'a [Letter],
    pub progress: &'a Progress,
    pub clock: &'a StoryClock,
    pub reading_hour: u32,
    pub reading_day: usize,
    pub is_secret_unlocked: bool,
    pub riddle_input: Option<&'a str>,
    pub diet_draft: &'a BTreeSet<Diet>,
    pub from_courrier: bool,
}

impl ReadContext<'_> {
    fn footer(&self, from_garden: &'static str, from_courrier: &'static str) -> &'static str {
        if self.from_courrier {
            from_courrier
        } else {
            from_garden
        }
    }
}

pub trait MailContent {
    fn compose(&self, ctx: &ReadContext) -> View;
}

pub fn text(content: impl Into<String>) -> Line {
    Line::Text(content.into())
}

fn typed_answer(input: &str) -> Line {
    text(format!("Ta réponse : {input}_"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Series {
    Letter,
    Postcard,
    Archive,
    Recipe,
}

fn series(entry: Entry) -> Option<Series> {
    Some(match entry {
        Entry::Main(_)
        | Entry::Sam(_)
        | Entry::Neighbours(_)
        | Entry::Marcel(_)
        | Entry::Creepy(_)
        | Entry::DietLetter => Series::Letter,
        Entry::Postcard(_) | Entry::RoutePostcard(_) => Series::Postcard,
        Entry::Archive(_) => Series::Archive,
        Entry::Recipe(_) | Entry::DietRecipe(_) => Series::Recipe,
        Entry::Gazette(_) | Entry::Arcane(_) => return None,
    })
}

fn counter(delivered: &[(usize, Entry)], index: usize, kind: Series) -> String {
    let same_kind = |(_, other): &&(usize, Entry)| series(*other) == Some(kind);
    let number = delivered[..=index].iter().filter(same_kind).count();
    let total = delivered.iter().filter(same_kind).count();
    format!("{number}/{total}")
}

pub fn entry_view(delivered: &[(usize, Entry)], index: usize, ctx: &ReadContext) -> Option<View> {
    let &(day, entry) = delivered.get(index)?;
    let title_counter = series(entry)
        .map(|kind| counter(delivered, index, kind))
        .unwrap_or_default();
    Some(content_for(day, entry, title_counter).compose(ctx))
}

pub fn arcane_view(number: usize, ctx: &ReadContext) -> View {
    Arcane::new(number).compose(ctx)
}

/// A correspondent's Lettre `index`, counted across both seasons.
fn in_seasons(
    first: &'static [&'static str],
    second: &'static [&'static str],
    index: usize,
) -> &'static str {
    first
        .get(index)
        .copied()
        .unwrap_or_else(|| second[index - first.len()])
}

fn content_for(day: usize, entry: Entry, counter: String) -> Box<dyn MailContent> {
    match entry {
        Entry::Main(main) => Box::new(NightPostscript::new(VillageLetter::new(main, day, counter))),
        Entry::Creepy(index) => Box::new(Written::new(
            format!("Lettre {counter} (glissée sous la porte)"),
            in_seasons(&CREEPY_LETTERS, &season_two::CREEPY_LETTERS, index),
            CREEPY_SENDER,
            Frame::Wet,
        )),
        Entry::Sam(index) => Box::new(Written::new(
            format!("Lettre {counter}"),
            in_seasons(&SAM_LETTERS, &season_two::SAM_LETTERS, index),
            SAM_SENDER,
            Frame::Parchment,
        )),
        Entry::Neighbours(index) => Box::new(Written::new(
            format!("Lettre {counter}"),
            in_seasons(&NEIGHBOURS_LETTERS, &season_two::NEIGHBOURS_LETTERS, index),
            NEIGHBOURS_SENDER,
            Frame::Parchment,
        )),
        Entry::Marcel(index) => Box::new(Written::new(
            format!("Lettre {counter}"),
            in_seasons(&MARCEL_LETTERS, &season_two::MARCEL_LETTERS, index),
            MARCEL_SENDER,
            Frame::Parchment,
        )),
        Entry::Postcard(index) => Box::new(Postcard::new(Card::City(index), counter)),
        Entry::RoutePostcard(stop) => Box::new(Postcard::new(Card::Route(stop), counter)),
        Entry::Archive(index) => {
            let (source, body) = ARCHIVES[index];
            Box::new(Written::new(
                format!("Archives de la mairie {counter} : {source}"),
                body,
                "Copie transmise par Odile",
                Frame::Folder,
            ))
        }
        Entry::Gazette(week) => Box::new(Gazette::new(week, day)),
        Entry::Recipe(month) => {
            let recipe = &RECIPES[month];
            Box::new(Written::new(
                format!("Recette du mois {counter} : {}", recipe.name),
                recipe.body,
                ROSE_SENDER,
                Frame::Recipe,
            ))
        }
        Entry::DietLetter => Box::new(DietLetter::new(counter)),
        Entry::DietRecipe(index) => {
            let recipe = &RECIPES[index];
            Box::new(Written::new(
                format!("Recette {counter}\u{202F}: {}", recipe.name),
                recipe.body,
                ROSE_SENDER,
                Frame::Recipe,
            ))
        }
        Entry::Arcane(number) => Box::new(Arcane::new(number)),
    }
}

fn postcard_label(card: Card) -> String {
    format!("Carte postale : {}", card.city().name)
}

pub fn label(day: usize, entry: Entry, ctx: &ReadContext) -> String {
    match entry {
        Entry::Main(main) => ctx.letters[main].sender.clone(),
        Entry::Sam(_) => SAM_SENDER.to_string(),
        Entry::Neighbours(_) => NEIGHBOURS_SENDER.to_string(),
        Entry::Marcel(_) => MARCEL_SENDER.to_string(),
        Entry::Archive(index) => format!("Archives : {}", ARCHIVES[index].0),
        Entry::Gazette(_) => gazette::title(ctx.clock, day),
        Entry::Recipe(month) => format!("Recette du mois : {}", RECIPES[month].name),
        Entry::DietRecipe(index) => format!("Recette\u{202F}: {}", RECIPES[index].name),
        Entry::DietLetter => ROSE_SENDER.to_string(),
        Entry::Postcard(index) => postcard_label(Card::City(index)),
        Entry::RoutePostcard(stop) => postcard_label(Card::Route(stop)),
        Entry::Creepy(_) => CREEPY_SENDER.to_string(),
        Entry::Arcane(number) => arcanes::title(number),
    }
}

#[cfg(test)]
pub(crate) mod save_golden {
    use super::ReadContext;
    use super::letters::{self, Letter};
    use super::recipes::Diet;
    use crate::overlay::{Line, View};
    use crate::progress::Progress;
    use crate::story::season::SeasonTwo;
    use crate::story::sources::{self, Recipes};
    use crate::story::{StoryClock, Timeline};
    use chrono::NaiveDate;
    use std::collections::BTreeSet;

    const SAVE: &str = r#"{
  "started_on": "2026-09-01",
  "letters_read": 37,
  "answers": { "bow": 2, "well": 1 },
  "riddles_solved": [1],
  "postcard_weather": { "0": "Il fait beau à Lisbonne." },
  "gazette_weather": { "0": "Ta semaine : soleil et 21 °C.", "3": "Ta semaine : pluie." }
}"#;
    const FIXTURE: &str = include_str!("../testdata/save_37_golden.txt");
    const FIRST_ENTRY: &str = "== entry 0 night false\n";
    static NO_DIET: BTreeSet<Diet> = BTreeSet::new();

    pub struct SavedGame {
        pub letters: Vec<Letter>,
        pub progress: Progress,
        pub clock: StoryClock,
        pub timeline: Timeline,
        pub available: usize,
        pub today: usize,
    }

    impl SavedGame {
        pub fn load() -> Self {
            let letters = letters::defaults();
            let mut progress: Progress = serde_json::from_str(SAVE).unwrap();
            let clock = StoryClock::new(progress.start_date().unwrap(), 0);
            let today = clock.day_on(
                NaiveDate::from_ymd_opt(2026, 10, 26)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
            );
            progress
                .diet_letter_day
                .get_or_insert(sources::diet_letter_day(today));
            SeasonTwo::settle(&mut progress, today);
            let recipes = Recipes::from_progress(&progress);
            let timeline = Timeline::new(
                &sources::registered(letters.len(), SeasonTwo::saved(&progress), recipes),
                &clock,
                today,
            );
            let available = timeline.delivered_by(today);
            Self {
                letters,
                progress,
                clock,
                timeline,
                available,
                today,
            }
        }

        pub fn context(&self, reading_hour: u32) -> ReadContext<'_> {
            ReadContext {
                letters: &self.letters,
                progress: &self.progress,
                clock: &self.clock,
                reading_hour,
                reading_day: self.today,
                is_secret_unlocked: self.progress.arcanes_unlocked_date().is_some(),
                riddle_input: None,
                diet_draft: &NO_DIET,
                from_courrier: false,
            }
        }
    }

    pub fn courrier_fixture() -> &'static str {
        &FIXTURE[..FIXTURE.find(FIRST_ENTRY).unwrap()]
    }

    pub fn entries_fixture() -> &'static str {
        &FIXTURE[FIXTURE.find(FIRST_ENTRY).unwrap()..]
    }

    pub fn render(view: &View) -> String {
        let mut out = format!("title: {}\n", view.title);
        for line in &view.lines {
            match line {
                Line::Text(text) => out.push_str(&format!("text: {text}\n")),
                Line::Preformatted(text) => out.push_str(&format!("pre: {text}\n")),
                Line::Centered(text) => out.push_str(&format!("centered: {text}\n")),
                Line::Rule => out.push_str("rule\n"),
                Line::Blank => out.push_str("blank\n"),
            }
        }
        out.push_str(&format!("footer: {}\n", view.footer));
        out.push_str(&format!("frame: {:?}\n", view.frame));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::arcanes::SAMPLE_NUMBER;
    use super::save_golden::{SavedGame, entries_fixture, render};
    use super::{arcane_view, entry_view, label};
    use crate::overlay::Frame;
    use crate::story::Entry;

    fn titles(entries: &[Entry]) -> Vec<String> {
        let save = SavedGame::load();
        let context = save.context(12);
        let delivered: Vec<(usize, Entry)> = entries.iter().map(|entry| (1, *entry)).collect();
        (0..delivered.len())
            .map(|index| entry_view(&delivered, index, &context).unwrap().title)
            .collect()
    }

    #[test]
    fn test_save_opens_each_entry_as_before_refactor() {
        let save = SavedGame::load();
        let mut out = String::new();
        for (is_night, reading_hour) in [(false, 12), (true, 23)] {
            let context = save.context(reading_hour);
            let delivered = save.timeline.first_mail(save.available);
            for index in 0..delivered.len() {
                out.push_str(&format!("== entry {index} night {is_night}\n"));
                out.push_str(&render(&entry_view(delivered, index, &context).unwrap()));
            }
        }
        assert_eq!(out, entries_fixture());
    }

    #[test]
    fn test_entries_opened_from_the_courrier_drop_the_mail_key() {
        let save = SavedGame::load();
        let mut context = save.context(12);
        context.from_courrier = true;
        let delivered = save.timeline.first_mail(save.available);
        let footers: Vec<String> = (0..delivered.len())
            .map(|index| entry_view(delivered, index, &context).unwrap().footer)
            .collect();

        assert!(footers.iter().all(|footer| !footer.contains("[c]")));
        for expected in [
            "[<] [>] parcourir  [l] sommaire  [Echap] fermer",
            "[1] [2] répondre  [<] [>]  [Echap] fermer",
            "[e] répondre à l'énigme  [<] [>]  [Echap]",
        ] {
            assert!(footers.iter().any(|footer| footer == expected));
        }
    }

    #[test]
    fn test_gazette_does_not_bump_the_lettre_counter() {
        let titles = titles(&[
            Entry::Main(0),
            Entry::Main(1),
            Entry::Main(2),
            Entry::Main(3),
            Entry::Gazette(0),
            Entry::Main(4),
            Entry::Main(5),
            Entry::Main(6),
        ]);
        assert_eq!(titles[3], "Lettre 4/7");
        assert!(titles[4].starts_with("Gazette du lundi "));
        assert!(!titles[4].contains('/'));
        assert_eq!(titles[5], "Lettre 5/7");
    }

    #[test]
    fn test_correspondents_continue_the_lettre_series() {
        let titles = titles(&[
            Entry::Main(0),
            Entry::Sam(0),
            Entry::Neighbours(0),
            Entry::Marcel(0),
            Entry::Creepy(0),
            Entry::Main(1),
        ]);
        assert_eq!(
            titles,
            [
                "Lettre 1/6",
                "Lettre 2/6",
                "Lettre 3/6",
                "Lettre 4/6",
                "Lettre 5/6 (glissée sous la porte)",
                "Lettre 6/6",
            ]
        );
    }

    #[test]
    fn test_letter_slipped_under_the_door_comes_on_wet_paper() {
        let save = SavedGame::load();
        let context = save.context(12);
        let delivered = [
            (1, Entry::Main(0)),
            (1, Entry::Sam(0)),
            (1, Entry::Neighbours(0)),
            (1, Entry::Marcel(0)),
            (1, Entry::Creepy(0)),
        ];
        let frames: Vec<Frame> = (0..delivered.len())
            .map(|index| entry_view(&delivered, index, &context).unwrap().frame)
            .collect();
        assert_eq!(
            frames,
            [
                Frame::Parchment,
                Frame::Parchment,
                Frame::Parchment,
                Frame::Parchment,
                Frame::Wet,
            ]
        );
    }

    #[test]
    fn test_postcards_archives_and_recipes_count_on_their_own() {
        let titles = titles(&[
            Entry::Main(0),
            Entry::Archive(0),
            Entry::Postcard(0),
            Entry::Gazette(0),
            Entry::Recipe(0),
            Entry::Archive(1),
            Entry::Postcard(1),
            Entry::Archive(2),
            Entry::Recipe(1),
            Entry::Postcard(2),
        ]);
        assert_eq!(titles[0], "Lettre 1/1");
        assert!(titles[1].starts_with("Archives de la mairie 1/3 : "));
        assert!(titles[2].starts_with("Carte postale 1/3 : "));
        assert!(titles[4].starts_with("Recette du mois 1/2 : "));
        assert!(titles[7].starts_with("Archives de la mairie 3/3 : "));
        assert!(titles[9].starts_with("Carte postale 3/3 : "));
    }

    #[test]
    fn test_arcanes_keep_their_own_number_out_of_the_lettre_counter() {
        let titles = titles(&[Entry::Main(0), Entry::Arcane(SAMPLE_NUMBER), Entry::Main(1)]);
        assert_eq!(titles, ["Lettre 1/2", "Arcane n° 0", "Lettre 2/2"]);
    }

    #[test]
    fn test_sample_arcane_comes_in_the_starry_night_frame() {
        let save = SavedGame::load();
        let context = save.context(21);
        let view = arcane_view(SAMPLE_NUMBER, &context);
        assert_eq!(view.title, "Arcane n° 0");
        assert_eq!(view.frame, Frame::StarryNight);
        assert_eq!(
            label(0, Entry::Arcane(3), &context),
            "Arcane n° 3 · L'Impératrice"
        );
    }

    #[test]
    fn test_rose_letter_and_reserve_recipes_join_their_series() {
        let titles = titles(&[
            Entry::Main(0),
            Entry::Recipe(0),
            Entry::DietLetter,
            Entry::DietRecipe(2),
        ]);
        assert_eq!(
            titles,
            [
                "Lettre 1/2",
                "Recette du mois 1/2 : Galette des rois",
                "Lettre 2/2",
                "Recette 2/2\u{202F}: Pain perdu",
            ]
        );
    }
}
