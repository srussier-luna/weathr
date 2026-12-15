use super::content::arcanes::ARCANES;
use super::content::chronicles::is_right_answer;
use super::content::second_trail::{KNOCKING_RIDDLE, opens_on};
use crate::progress::Progress;
use chrono::{NaiveDate, NaiveDateTime, Timelike};

const MIDNIGHT_HOUR: u32 = 0;
const KEEP_THE_CARD: u8 = 1;

/// The card without a number, back after season 1: it falls in the garden and knocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnockingCard {
    Hidden,
    InGrass,
    Picked,
}

impl KnockingCard {
    pub fn saved(progress: &Progress) -> Self {
        match (
            progress.knocking_card_appeared,
            progress.knocking_card_picked,
        ) {
            (_, true) => Self::Picked,
            (true, false) => Self::InGrass,
            (false, false) => Self::Hidden,
        }
    }

    pub fn write_to(self, progress: &mut Progress) {
        progress.knocking_card_appeared = self != Self::Hidden;
        progress.knocking_card_picked = self == Self::Picked;
    }

    pub fn appear(&mut self, now: NaiveDateTime, progress: &Progress) -> bool {
        let is_trail_open = progress
            .arcanes_finished_date()
            .is_some_and(|finished_on| now.date() >= opens_on(finished_on))
            && !progress.is_second_secret_unlocked();
        let is_due = *self == Self::Hidden && is_trail_open && now.hour() == MIDNIGHT_HOUR;
        if is_due {
            *self = Self::InGrass;
        }
        is_due
    }

    pub fn pick_up(&mut self) -> bool {
        let is_in_grass = *self == Self::InGrass;
        if is_in_grass {
            *self = Self::Picked;
        }
        is_in_grass
    }

    pub fn is_riddle_open(self, progress: &Progress) -> bool {
        self == Self::Picked && !progress.is_second_secret_unlocked()
    }

    pub fn answer(self, attempt: &str, progress: &mut Progress, today: NaiveDate) -> bool {
        let is_solved = self.is_riddle_open(progress) && is_right_answer(&KNOCKING_RIDDLE, attempt);
        if is_solved {
            progress.set_second_secret_unlocked_date(Some(today));
        }
        is_solved
    }
}

/// Whether the card was kept on the last Arcane of season 1, rather than put back in the grass.
pub fn was_kept(progress: &Progress) -> bool {
    progress
        .arcane_answers()
        .get(ARCANES.len() - 1)
        .is_none_or(|answer| *answer == KEEP_THE_CARD)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn at(day: u32, hour: u32, minute: u32) -> NaiveDateTime {
        date(day).and_hms_opt(hour, minute, 0).unwrap()
    }

    fn finished_on(day: u32) -> Progress {
        let mut progress = Progress::default();
        progress.set_arcanes_finished_date(Some(date(day)));
        progress
    }

    #[test]
    fn test_card_never_falls_before_season_one_ends() {
        let progress = Progress::default();
        assert!(!KnockingCard::Hidden.appear(at(20, 0, 30), &progress));
    }

    #[test]
    fn test_card_falls_a_week_after_season_one_between_midnight_and_one() {
        let progress = finished_on(1);
        assert!(!KnockingCard::Hidden.appear(at(7, 0, 30), &progress));
        assert!(KnockingCard::Hidden.appear(at(8, 0, 0), &progress));
        assert!(KnockingCard::Hidden.appear(at(8, 0, 59), &progress));
        assert!(!KnockingCard::Hidden.appear(at(8, 1, 0), &progress));
        assert!(!KnockingCard::Hidden.appear(at(8, 23, 59), &progress));
        assert!(KnockingCard::Hidden.appear(at(20, 0, 10), &progress));
    }

    #[test]
    fn test_card_falls_once_and_stays_until_picked() {
        let progress = finished_on(1);
        let mut card = KnockingCard::Hidden;
        assert!(card.appear(at(9, 0, 30), &progress));
        assert!(!card.appear(at(10, 0, 30), &progress));
        assert!(card.pick_up());
        assert!(!card.pick_up());
        assert_eq!(card, KnockingCard::Picked);
        assert!(!KnockingCard::Hidden.pick_up());
    }

    #[test]
    fn test_card_survives_a_restart() {
        let mut progress = finished_on(1);
        let mut card = KnockingCard::Hidden;
        card.appear(at(9, 0, 30), &progress);
        card.write_to(&mut progress);
        let saved = serde_json::to_string(&progress).unwrap();
        let loaded: Progress = serde_json::from_str(&saved).unwrap();
        assert_eq!(KnockingCard::saved(&loaded), KnockingCard::InGrass);
    }

    #[test]
    fn test_riddle_accepts_a_pocket_whatever_the_case() {
        for attempt in ["poche", "la poche", "Une Poche", "  LES POCHES ! "] {
            let mut progress = finished_on(1);
            assert!(
                KnockingCard::Picked.answer(attempt, &mut progress, date(9)),
                "{attempt}"
            );
            assert_eq!(progress.second_secret_unlocked_date(), Some(date(9)));
        }
    }

    #[test]
    fn test_wrong_answer_or_unpicked_card_unlocks_nothing() {
        let mut progress = finished_on(1);
        for attempt in ["", "la carte", "le mat", "sac"] {
            assert!(!KnockingCard::Picked.answer(attempt, &mut progress, date(9)));
        }
        for card in [KnockingCard::Hidden, KnockingCard::InGrass] {
            assert!(!card.answer("poche", &mut progress, date(9)));
        }
        assert!(!progress.is_second_secret_unlocked());
    }

    #[test]
    fn test_riddle_closes_once_solved() {
        let mut progress = finished_on(1);
        assert!(KnockingCard::Picked.answer("poche", &mut progress, date(9)));
        assert!(!KnockingCard::Picked.is_riddle_open(&progress));
        assert!(!KnockingCard::Picked.answer("poche", &mut progress, date(10)));
        assert_eq!(progress.second_secret_unlocked_date(), Some(date(9)));
        assert!(!KnockingCard::Hidden.appear(at(20, 0, 30), &progress));
    }

    #[test]
    fn test_last_choice_of_season_one_tells_if_the_card_was_kept() {
        let mut progress = Progress::default();
        let mut answers = vec![1; ARCANES.len()];
        progress.set_arcane_answers(&answers);
        assert!(was_kept(&progress));
        answers[ARCANES.len() - 1] = 2;
        progress.set_arcane_answers(&answers);
        assert!(!was_kept(&progress));
    }
}
