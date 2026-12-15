use super::chronicles::Riddle;
use super::{INPUT_FOOTER, text, typed_answer};
use crate::overlay::{Frame, Line, View};
use crate::progress::Progress;
use crate::story::StoryClock;
use crate::story::arcane::NextPassage;
use chrono::{Days, NaiveDate};

const DAYS_AFTER_SEASON_ONE: u64 = 7;
const POSTSCRIPT_EVERY: usize = 3;
const KNOCKING_CARD_TITLE: &str = "L'Arcane qui frappe";
const KNOCKING_CARD_KEPT: &str = "La carte sans numéro a glissé de ta poche. Elle est tombée face contre l'herbe, et elle toque, trois petits coups, de l'intérieur. Quand tu la retournes, le voyageur ne marche plus vers la falaise\u{202F}: il s'est retourné, et il te regarde. Au dos, sous l'ancienne écriture, il y en a une nouvelle, minuscule\u{202F}:";
const KNOCKING_CARD_PUT_BACK: &str = "La carte sans numéro n'est plus là où tu l'as laissée. Elle a traversé le jardin jusqu'à ton seuil, et elle toque, trois petits coups, de l'intérieur. Quand tu la retournes, le voyageur ne marche plus vers la falaise\u{202F}: il s'est retourné, et il te regarde. Au dos, sous l'ancienne écriture, il y en a une nouvelle, minuscule\u{202F}:";
pub const KNOCKING_RIDDLE: Riddle = Riddle {
    question: "«\u{202F}On y glisse la main sans jamais la serrer. On y cache des clés, des miettes, parfois un trésor oublié. Je suis cousue sur toi. Qui suis-je\u{202F}?\u{202F}»",
    answers: &["poche", "la poche", "une poche", "les poches"],
};
const KNOCKING_RIDDLE_FOOTER: &str = "[e] répondre à l'énigme  [Echap] fermer";
const KNOCKING_CARD_FOOTER: &str = "[Echap] fermer";
const KNOCKING_CARD_WORLD: &str = "La carte frappe une dernière fois, puis elle se tait. Tu la portes à ton oreille\u{202F}: des cloches minuscules, un marché, du vent dans des arbres de la taille d'une allumette. Il y a un monde, là-dedans. Et il t'a entendu.";
const KNOCKING_CARD_WRONG: &str = "La carte toque encore, plus doucement. Ce n'est pas ça.";

const POCKET_RUMORS: [&str; 6] = [
    "La couturière a recousu une poche ce matin. Elle jure que quelque chose, dedans, lui a dit merci.",
    "Au marché, un bocal vide s'est embué tout seul. De l'intérieur.",
    "Une porte haute comme un doigt est apparue au pied du lavoir. Elle était fermée à clé.",
    "Le cartographe dit que sa carte du village a une rue de trop, toute petite, qu'il n'a jamais dessinée.",
    "La nuit, certains entendent des cloches minuscules, comme un village qui sonnerait dans une boîte d'allumettes.",
    "On a vu un vieil homme au manteau plein de poches. Il marchait très lentement, comme s'il portait un pays.",
];

const POSTMAN_POSTSCRIPTS: [&str; 6] = [
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: Ta carte a toqué, ce soir. Je n'ai pas ouvert\u{202F}: ce n'est pas à moi.",
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: Elle est plus lourde qu'avant, ta carte. Je me demande ce que ça peut porter, une carte.",
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: J'ai connu un magicien qui gardait des choses dans ses poches. Beaucoup de choses. Trop.",
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: Si tu l'entends frapper, ne réponds pas tout de suite. Compte d'abord les coups.",
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: Le Mat n'a pas de numéro. Ça ne veut pas dire qu'il est vide.",
    "P.-S. glissé par l'Arcano-Facteur\u{202F}: Une nuit, elle va tomber de ta poche. Laisse-la faire, elle sait où elle va.",
];

/// The second trail opens a week after the last Arcane of season 1 got its answer.
pub fn opens_on(season_one_finished_on: NaiveDate) -> NaiveDate {
    season_one_finished_on
        .checked_add_days(Days::new(DAYS_AFTER_SEASON_ONE))
        .unwrap_or(NaiveDate::MAX)
}

/// Story day the second trail opened on, while it is open (the second secret still locked).
pub fn start_day(progress: &Progress, clock: &StoryClock) -> Option<usize> {
    let finished_on = progress.arcanes_finished_date()?;
    (!progress.is_second_secret_unlocked()).then(|| clock.day_of(opens_on(finished_on)))
}

/// The Gazette's second rumor while the second trail is open, from its first day on.
pub fn pocket_rumor(
    reading_day: usize,
    week: usize,
    start_day: Option<usize>,
) -> Option<&'static str> {
    start_day
        .filter(|start_day| reading_day >= *start_day)
        .map(|_| POCKET_RUMORS[week % POCKET_RUMORS.len()])
}

/// One village Lettre out of three carries a word from the Arcano-Facteur during the trail.
pub fn postman_postscript(letter_day: usize, start_day: Option<usize>) -> Option<&'static str> {
    let since_start = letter_day.checked_sub(start_day?)?;
    (since_start % POSTSCRIPT_EVERY == 0)
        .then(|| POSTMAN_POSTSCRIPTS[since_start / POSTSCRIPT_EVERY % POSTMAN_POSTSCRIPTS.len()])
}

pub fn knocking_card_view(
    was_kept: bool,
    riddle_input: Option<&str>,
    next_passage: Option<NextPassage>,
    is_wrong: bool,
) -> View {
    let opening = if was_kept {
        KNOCKING_CARD_KEPT
    } else {
        KNOCKING_CARD_PUT_BACK
    };
    let mut lines = vec![text(opening), Line::Blank, text(KNOCKING_RIDDLE.question)];
    let footer = if let Some(passage) = next_passage {
        lines.extend([
            Line::Blank,
            text(KNOCKING_CARD_WORLD),
            text(super::secret_trail::evening_line(passage)),
        ]);
        KNOCKING_CARD_FOOTER
    } else if let Some(input) = riddle_input {
        lines.extend([Line::Blank, typed_answer(input)]);
        lines.extend(is_wrong.then(|| text(KNOCKING_CARD_WRONG)));
        INPUT_FOOTER
    } else {
        KNOCKING_RIDDLE_FOOTER
    };
    View {
        title: KNOCKING_CARD_TITLE.to_string(),
        lines,
        footer: footer.to_string(),
        frame: Frame::StarryNight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(view: &View) -> Vec<&str> {
        view.lines
            .iter()
            .filter_map(|line| match line {
                Line::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn test_trail_opens_a_week_after_season_one() {
        let finished = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        assert_eq!(
            opens_on(finished),
            NaiveDate::from_ymd_opt(2027, 1, 4).unwrap()
        );
    }

    #[test]
    fn test_pocket_rumor_only_once_the_trail_is_open() {
        assert_eq!(pocket_rumor(90, 12, None), None);
        assert_eq!(pocket_rumor(89, 12, Some(90)), None);
        assert_eq!(pocket_rumor(90, 12, Some(90)), Some(POCKET_RUMORS[0]));
        assert_eq!(pocket_rumor(97, 13, Some(90)), Some(POCKET_RUMORS[1]));
    }

    #[test]
    fn test_pocket_rumors_cycle_week_after_week() {
        let rumors: Vec<_> = (0..12)
            .filter_map(|week| pocket_rumor(100, week, Some(90)))
            .collect();
        assert_eq!(rumors[..6], POCKET_RUMORS);
        assert_eq!(rumors[6..], POCKET_RUMORS);
    }

    #[test]
    fn test_one_letter_out_of_three_carries_a_postscript() {
        let carrying: Vec<usize> = (80..=100)
            .filter(|day| postman_postscript(*day, Some(90)).is_some())
            .collect();
        assert_eq!(carrying, [90, 93, 96, 99]);
        assert!((80..=100).all(|day| postman_postscript(day, None).is_none()));
    }

    #[test]
    fn test_postscripts_cycle_through_the_list() {
        let postscripts: Vec<_> = (90..90 + 3 * 7)
            .filter_map(|day| postman_postscript(day, Some(90)))
            .collect();
        assert_eq!(postscripts[..6], POSTMAN_POSTSCRIPTS);
        assert_eq!(postscripts[6], POSTMAN_POSTSCRIPTS[0]);
    }

    #[test]
    fn test_card_opens_on_its_riddle_and_remembers_the_last_choice() {
        let kept = knocking_card_view(true, None, None, false);
        assert_eq!(kept.title, "L'Arcane qui frappe");
        assert_eq!(kept.frame, Frame::StarryNight);
        assert!(texts(&kept)[0].starts_with("La carte sans numéro a glissé de ta poche."));
        assert!(texts(&kept)[1].ends_with("Je suis cousue sur toi. Qui suis-je\u{202F}?\u{202F}»"));
        assert_eq!(kept.footer, KNOCKING_RIDDLE_FOOTER);

        let put_back = knocking_card_view(false, None, None, false);
        assert!(
            texts(&put_back)[0]
                .starts_with("La carte sans numéro n'est plus là où tu l'as laissée.")
        );
        assert_eq!(texts(&put_back)[1], texts(&kept)[1]);
    }

    #[test]
    fn test_wrong_answer_keeps_the_card_knocking() {
        let view = knocking_card_view(true, Some(""), None, true);
        assert_eq!(
            texts(&view)[2..],
            [
                "Ta réponse : _",
                "La carte toque encore, plus doucement. Ce n'est pas ça."
            ]
        );
        assert_eq!(view.footer, INPUT_FOOTER);
        assert!(
            !texts(&knocking_card_view(true, Some("p"), None, false))
                .contains(&KNOCKING_CARD_WRONG)
        );
    }

    #[test]
    fn test_right_answer_reveals_the_world_inside_and_the_evening_hour() {
        let view = knocking_card_view(false, None, Some(NextPassage::Tonight), false);
        assert_eq!(
            texts(&view)[2..],
            [
                KNOCKING_CARD_WORLD,
                "Ce soir, à partir de 17 h, lève les yeux au-dessus de ta boîte aux lettres.",
            ]
        );
        assert!(texts(&view)[2].contains("Il y a un monde, là-dedans."));
        assert_eq!(view.footer, KNOCKING_CARD_FOOTER);
    }
}
