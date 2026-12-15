use super::clock::StoryClock;
use super::content::arcanes::{ARCANES, FIRST_NUMBER, POCKET_FIRST_NUMBER, SAMPLE_NUMBER};
use super::event::Entry;
use super::postman_note::MailStep;
use crate::progress::Progress;
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

/// From this time on, every evening, opening weathr brings the Arcano-Facteur if an Arcane is
/// due. He stays by the violet mailbox until it is read or until midnight: an evening without
/// opening weathr is an evening without Arcane.
pub const PASSAGE: NaiveTime = match NaiveTime::from_hms_opt(17, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextPassage {
    /// Before tonight's passage time.
    Tonight,
    /// Past it, and nothing came yet today: the next opening brings it.
    Now,
    /// Today's Arcane already came.
    Tomorrow,
}

fn passage_at(date: NaiveDate) -> NaiveDateTime {
    date.and_time(PASSAGE)
}

fn is_past_passage(now: NaiveDateTime) -> bool {
    now.time() >= PASSAGE
}

pub fn reopened(courrier: &[(usize, Entry)], selected: usize) -> Option<MailStep> {
    Some(match courrier.get(selected)? {
        (_, Entry::Arcane(number)) => MailStep::Arcane(*number),
        _ => MailStep::Letter(
            courrier[..selected]
                .iter()
                .filter(|(_, entry)| !matches!(entry, Entry::Arcane(_)))
                .count(),
        ),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcanePost {
    unlocked_on: Option<NaiveDate>,
    received_on: Vec<NaiveDate>,
    read: usize,
    passed_on: Option<NaiveDate>,
    answers: Vec<u8>,
    finished_on: Option<NaiveDate>,
    pocket_unlocked_on: Option<NaiveDate>,
    first_number: usize,
    count: usize,
    pocket_count: usize,
    in_memory: bool,
}

impl ArcanePost {
    pub fn saved(progress: &Progress) -> Self {
        Self {
            unlocked_on: progress.arcanes_unlocked_date(),
            received_on: progress.arcanes_received_dates(),
            read: progress.arcanes_read,
            passed_on: progress.arcanes_passed_date(),
            answers: progress.arcane_answers().to_vec(),
            finished_on: progress.arcanes_finished_date(),
            pocket_unlocked_on: progress.second_secret_unlocked_date(),
            first_number: FIRST_NUMBER,
            count: ARCANES.len(),
            pocket_count: POCKET_FIRST_NUMBER - FIRST_NUMBER,
            in_memory: false,
        }
    }

    pub fn sample(today: NaiveDate) -> Self {
        Self {
            unlocked_on: Some(today),
            received_on: Vec::new(),
            read: 0,
            passed_on: None,
            answers: Vec::new(),
            finished_on: None,
            pocket_unlocked_on: None,
            first_number: SAMPLE_NUMBER,
            count: 1,
            pocket_count: 0,
            in_memory: true,
        }
    }

    pub fn write_to(&self, progress: &mut Progress) -> bool {
        if self.in_memory {
            return false;
        }
        progress.set_arcanes_unlocked_date(self.unlocked_on);
        progress.set_arcanes_received_dates(&self.received_on);
        progress.arcanes_read = self.read;
        progress.set_arcanes_passed_date(self.passed_on);
        progress.set_arcane_answers(&self.answers);
        progress.set_arcanes_finished_date(self.finished_on);
        true
    }

    pub fn is_unlocked(&self) -> bool {
        self.unlocked_on.is_some()
    }

    pub fn next_passage(&self, now: NaiveDateTime) -> Option<NextPassage> {
        self.is_unlocked()
            .then_some(if self.passed_on == Some(now.date()) {
                NextPassage::Tomorrow
            } else if is_past_passage(now) {
                NextPassage::Now
            } else {
                NextPassage::Tonight
            })
    }

    pub fn unlock(&mut self, now: NaiveDateTime) -> bool {
        let today = now.date();
        let is_locked = self.unlocked_on.is_none();
        if is_locked {
            self.unlocked_on = Some(today);
        }
        is_locked
    }

    /// Opens the second season once its secret is solved. Its own date is saved by the second
    /// trail; its first Arcane comes at the next passage, tonight if no Arcane came today.
    pub fn unlock_pocket(&mut self, today: NaiveDate) -> bool {
        let is_locked = self.pocket_unlocked_on.is_none();
        if is_locked {
            self.pocket_unlocked_on = Some(today);
        }
        is_locked
    }

    /// How many Arcanes can have arrived by that date: the first season, then the second once
    /// unlocked.
    fn count_on(&self, date: NaiveDate) -> usize {
        let pocket = self
            .pocket_unlocked_on
            .is_some_and(|unlocked_on| unlocked_on <= date);
        self.count + if pocket { self.pocket_count } else { 0 }
    }

    fn is_unlocked_on(&self, date: NaiveDate) -> bool {
        self.unlocked_on
            .is_some_and(|unlocked_on| unlocked_on <= date)
    }

    fn delivers_on(&self, date: NaiveDate) -> bool {
        self.is_unlocked_on(date)
            && self.passed_on != Some(date)
            && self.waiting().is_none()
            && self.answers.len() >= self.received_on.len()
            && self.received_on.len() < self.count_on(date)
    }

    /// The Arcano-Facteur stays by the violet mailbox the evening he brought an Arcane, from the
    /// passage time to midnight, while it waits to be read.
    pub fn is_postman_here(&self, now: NaiveDateTime) -> bool {
        is_past_passage(now)
            && self.received_on.last() == Some(&now.date())
            && self.waiting().is_some()
    }

    pub fn waiting(&self) -> Option<usize> {
        (self.read < self.received_on.len()).then_some(self.first_number + self.read)
    }

    pub fn mark_read(&mut self, number: usize) -> bool {
        let is_waiting = self.waiting() == Some(number);
        if is_waiting {
            self.read += 1;
        }
        is_waiting
    }

    pub fn answer(&mut self, number: usize, option: u8) -> bool {
        let is_open = self.answers.len() < self.received_on.len()
            && number == self.first_number + self.answers.len()
            && (1..=2).contains(&option);
        if is_open {
            self.answers.push(option);
        }
        is_open
    }

    /// Notes the day the last Arcane got its answer: the second trail counts from it.
    pub fn finish(&mut self, today: NaiveDate) -> bool {
        let is_finishing =
            self.finished_on.is_none() && self.count > 0 && self.answers.len() >= self.count;
        if is_finishing {
            self.finished_on = Some(today);
        }
        is_finishing
    }

    pub fn courrier(&self, letters: &[(usize, Entry)], clock: &StoryClock) -> Vec<(usize, Entry)> {
        let mut courrier = letters.to_vec();
        courrier.extend(
            self.received_on
                .iter()
                .take(self.read)
                .zip(self.first_number..)
                .map(|(date, number)| {
                    let day = clock.day_of(clock.mail_date(passage_at(*date)));
                    (day, Entry::Arcane(number))
                }),
        );
        courrier.sort_by_key(|(day, _)| *day);
        courrier
    }

    /// From the passage time on, the first opening of the evening brings the next Arcane, at
    /// most one a day. `passed_on` keeps the day of the last one.
    pub fn pass(&mut self, now: NaiveDateTime) -> bool {
        let today = now.date();
        let is_due = is_past_passage(now) && self.delivers_on(today);
        if is_due {
            self.received_on.push(today);
            self.passed_on = Some(today);
        }
        is_due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRIDAY: u32 = 20;
    const SATURDAY: u32 = 21;
    const SUNDAY: u32 = 22;
    const MONDAY: u32 = 23;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
    }

    fn at(day: u32, hour: u32) -> NaiveDateTime {
        date(day).and_hms_opt(hour, 0, 0).unwrap()
    }

    fn unlocked(count: usize) -> ArcanePost {
        ArcanePost {
            unlocked_on: Some(date(1)),
            received_on: Vec::new(),
            read: 0,
            passed_on: None,
            answers: Vec::new(),
            finished_on: None,
            pocket_unlocked_on: None,
            first_number: FIRST_NUMBER,
            count,
            pocket_count: 0,
            in_memory: false,
        }
    }

    fn open(post: &mut ArcanePost, day: u32, hour: u32) {
        post.pass(at(day, hour));
    }

    fn read_and_answer(post: &mut ArcanePost, number: usize) {
        assert!(post.mark_read(number));
        assert!(post.answer(number, 1));
    }

    fn locked(count: usize) -> ArcanePost {
        ArcanePost {
            unlocked_on: None,
            ..unlocked(count)
        }
    }

    #[test]
    fn test_unlock_before_the_passage_brings_an_arcane_that_evening() {
        let mut post = locked(3);
        assert!(post.unlock(at(FRIDAY, 0)));
        open(&mut post, FRIDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY)]);
    }

    #[test]
    fn test_first_arcane_waits_for_the_evening_passage() {
        assert_eq!(date(FRIDAY).format("%A").to_string(), "Friday");
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 16);
        assert!(post.received_on.is_empty());
        open(&mut post, FRIDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY)]);
    }

    #[test]
    fn test_unread_arcane_holds_back_the_next_one() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 21);
        open(&mut post, SUNDAY, 22);
        assert_eq!(post.received_on, [date(FRIDAY)]);
        assert_eq!(post.waiting(), Some(1));
        assert!(!post.mark_read(2));
    }

    #[test]
    fn test_unanswered_arcane_holds_back_the_next_one() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 21);
        assert!(post.mark_read(1));
        open(&mut post, SATURDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY)]);
        assert!(post.answer(1, 2));
        open(&mut post, SUNDAY, 16);
        assert_eq!(post.received_on.len(), 1);
        open(&mut post, SUNDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY), date(SUNDAY)]);
        assert_eq!(post.answers, [2]);
    }

    #[test]
    fn test_answer_only_for_the_received_unanswered_arcane() {
        let mut post = unlocked(3);
        assert!(!post.answer(1, 1));
        open(&mut post, FRIDAY, 21);
        assert!(!post.answer(2, 1));
        assert!(!post.answer(1, 3));
        assert!(post.answer(1, 2));
        assert!(!post.answer(1, 1));
        assert_eq!(post.answers, [2]);
    }

    #[test]
    fn test_answers_are_saved_and_the_sample_answer_is_not() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 21);
        assert!(post.answer(1, 2));
        let mut progress = Progress::default();
        assert!(post.write_to(&mut progress));
        assert_eq!(progress.arcane_answers(), [2]);
        assert_eq!(ArcanePost::saved(&progress).answers, [2]);

        let mut sample = ArcanePost::sample(date(FRIDAY));
        open(&mut sample, FRIDAY, 21);
        sample.answer(SAMPLE_NUMBER, 1);
        let mut untouched = Progress::default();
        assert!(!sample.write_to(&mut untouched));
        assert!(untouched.arcane_answers().is_empty());
    }

    #[test]
    fn test_closed_days_do_not_pile_up() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 21);
        read_and_answer(&mut post, 1);
        open(&mut post, SUNDAY, 22);
        open(&mut post, SUNDAY, 23);
        assert_eq!(post.received_on, [date(FRIDAY), date(SUNDAY)]);
        assert!(!post.received_on.contains(&date(SATURDAY)));
    }

    #[test]
    fn test_after_the_last_arcane_the_passage_brings_nothing() {
        let mut post = unlocked(1);
        open(&mut post, FRIDAY, 21);
        assert!(post.mark_read(1));
        open(&mut post, SATURDAY, 21);
        assert_eq!(post.passed_on, Some(date(FRIDAY)));
        assert_eq!(post.received_on, [date(FRIDAY)]);
    }

    fn with_pocket(count: usize, pocket_count: usize) -> ArcanePost {
        ArcanePost {
            pocket_count,
            ..unlocked(count)
        }
    }

    #[test]
    fn test_passage_is_at_five_in_the_evening_whatever_the_mail_hour() {
        assert_eq!(PASSAGE, NaiveTime::from_hms_opt(17, 0, 0).unwrap());
        let mut post = unlocked(3);
        assert!(!post.pass(date(FRIDAY).and_hms_opt(16, 59, 59).unwrap()));
        assert!(post.pass(date(FRIDAY).and_hms_opt(17, 0, 0).unwrap()));
    }

    #[test]
    fn test_unlock_in_the_evening_brings_an_arcane_at_once() {
        let mut post = locked(3);
        assert!(post.unlock(at(FRIDAY, 22)));
        assert!(!post.unlock(at(FRIDAY, 23)));
        assert!(post.pass(at(FRIDAY, 22)));
        assert_eq!(post.received_on, [date(FRIDAY)]);
        assert!(!post.pass(at(FRIDAY, 23)));
    }

    #[test]
    fn test_reading_and_answering_the_same_evening_waits_for_the_next_one() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 18);
        read_and_answer(&mut post, 1);
        open(&mut post, FRIDAY, 19);
        assert_eq!(post.received_on.len(), 1);
        open(&mut post, SATURDAY, 16);
        assert_eq!(post.received_on.len(), 1);
        open(&mut post, SATURDAY, 17);
        assert_eq!(post.received_on, [date(FRIDAY), date(SATURDAY)]);
    }

    #[test]
    fn test_an_evening_without_opening_is_an_evening_without_arcane() {
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 18);
        read_and_answer(&mut post, 1);
        open(&mut post, SUNDAY, 9);
        assert_eq!(post.received_on, [date(FRIDAY)]);
        open(&mut post, SUNDAY, 23);
        assert_eq!(post.received_on, [date(FRIDAY), date(SUNDAY)]);
    }

    #[test]
    fn test_postman_stays_from_the_passage_to_midnight_while_unread() {
        let mut post = unlocked(3);
        assert!(!post.is_postman_here(at(FRIDAY, 18)));
        open(&mut post, FRIDAY, 18);
        assert!(post.is_postman_here(at(FRIDAY, 18)));
        assert!(post.is_postman_here(date(FRIDAY).and_hms_opt(23, 59, 59).unwrap()));
        assert!(!post.is_postman_here(at(SATURDAY, 0)));
        assert!(!post.is_postman_here(at(SATURDAY, 18)));
        assert_eq!(post.waiting(), Some(1));
        assert!(post.mark_read(1));
        assert!(!post.is_postman_here(at(FRIDAY, 19)));
    }

    #[test]
    fn test_next_passage_says_tonight_now_or_tomorrow() {
        let mut post = unlocked(3);
        assert_eq!(
            post.next_passage(at(FRIDAY, 10)),
            Some(NextPassage::Tonight)
        );
        assert_eq!(post.next_passage(at(FRIDAY, 18)), Some(NextPassage::Now));
        open(&mut post, FRIDAY, 18);
        assert_eq!(
            post.next_passage(at(FRIDAY, 19)),
            Some(NextPassage::Tomorrow)
        );
        assert_eq!(
            post.next_passage(at(SATURDAY, 10)),
            Some(NextPassage::Tonight)
        );
        assert_eq!(locked(3).next_passage(at(FRIDAY, 10)), None);
    }

    #[test]
    fn test_pocket_unlock_in_the_evening_brings_its_first_arcane_unless_one_came_today() {
        let mut post = with_pocket(1, 2);
        open(&mut post, FRIDAY, 21);
        read_and_answer(&mut post, 1);
        assert!(post.unlock_pocket(date(SATURDAY)));
        open(&mut post, SATURDAY, 23);
        assert_eq!(post.received_on, [date(FRIDAY), date(SATURDAY)]);

        let mut same_day = with_pocket(1, 2);
        open(&mut same_day, FRIDAY, 18);
        read_and_answer(&mut same_day, 1);
        same_day.unlock_pocket(date(FRIDAY));
        open(&mut same_day, FRIDAY, 23);
        assert_eq!(same_day.received_on, [date(FRIDAY)]);
        open(&mut same_day, SATURDAY, 17);
        assert_eq!(same_day.received_on, [date(FRIDAY), date(SATURDAY)]);
    }

    #[test]
    fn test_pocket_season_waits_for_its_unlock_then_follows_on() {
        let mut post = with_pocket(1, 2);
        open(&mut post, FRIDAY, 21);
        read_and_answer(&mut post, 1);
        open(&mut post, SATURDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY)]);
        assert!(post.unlock_pocket(date(SUNDAY)));
        assert!(!post.unlock_pocket(date(SUNDAY)));
        open(&mut post, SUNDAY, 21);
        assert_eq!(post.received_on, [date(FRIDAY), date(SUNDAY)]);
        assert_eq!(post.waiting(), Some(2));
        read_and_answer(&mut post, 2);
        open(&mut post, MONDAY, 21);
        read_and_answer(&mut post, 3);
        assert_eq!(post.received_on.len(), 3);
        open(&mut post, MONDAY + 1, 21);
        assert_eq!(post.received_on.len(), 3);
        assert_eq!(post.answers, [1, 1, 1]);
    }

    #[test]
    fn test_pocket_season_does_not_refinish_the_first_one() {
        let mut post = with_pocket(1, 1);
        open(&mut post, FRIDAY, 21);
        read_and_answer(&mut post, 1);
        assert!(post.finish(date(FRIDAY)));
        post.unlock_pocket(date(SATURDAY));
        open(&mut post, SATURDAY, 21);
        read_and_answer(&mut post, 2);
        assert!(!post.finish(date(SATURDAY)));
        assert_eq!(post.finished_on, Some(date(FRIDAY)));
    }

    #[test]
    fn test_saved_post_reads_the_pocket_unlock_from_the_second_trail() {
        let mut progress = Progress::default();
        assert_eq!(ArcanePost::saved(&progress).pocket_unlocked_on, None);
        progress.set_second_secret_unlocked_date(Some(date(SUNDAY)));
        let post = ArcanePost::saved(&progress);
        assert_eq!(post.pocket_unlocked_on, Some(date(SUNDAY)));
        assert_eq!(post.count + post.pocket_count, 42);
    }

    #[test]
    fn test_last_answer_finishes_the_season_once() {
        let mut post = unlocked(2);
        assert!(!post.finish(date(FRIDAY)));
        open(&mut post, FRIDAY, 21);
        read_and_answer(&mut post, 1);
        assert!(!post.finish(date(FRIDAY)));
        open(&mut post, SATURDAY, 21);
        read_and_answer(&mut post, 2);
        assert!(post.finish(date(SUNDAY)));
        assert!(!post.finish(date(MONDAY)));
        let mut progress = Progress::default();
        assert!(post.write_to(&mut progress));
        assert_eq!(progress.arcanes_finished_date(), Some(date(SUNDAY)));
        assert_eq!(ArcanePost::saved(&progress).finished_on, Some(date(SUNDAY)));
    }

    #[test]
    fn test_locked_post_never_delivers() {
        let mut post = ArcanePost::saved(&Progress::default());
        assert!(!post.pass(at(FRIDAY, 22)));
        assert!(!post.is_postman_here(at(FRIDAY, 22)));
        assert!(post.received_on.is_empty());
    }

    #[test]
    fn test_old_save_keeps_the_secret_locked() {
        let progress: Progress =
            serde_json::from_str(r#"{"started_on":"2026-09-01","letters_read":42}"#).unwrap();
        let post = ArcanePost::saved(&progress);
        assert_eq!(post.unlocked_on, None);
        assert!(post.received_on.is_empty());
        assert_eq!(post.read, 0);
        assert!(post.answers.is_empty());
    }

    #[test]
    fn test_saved_post_round_trips_through_the_save() {
        let mut post = ArcanePost {
            count: ARCANES.len(),
            pocket_count: POCKET_FIRST_NUMBER - FIRST_NUMBER,
            ..unlocked(0)
        };
        post.received_on = vec![date(FRIDAY), date(MONDAY)];
        post.read = 1;
        post.passed_on = Some(date(MONDAY));
        post.answers = vec![1];
        let mut progress = Progress::default();
        assert!(post.write_to(&mut progress));
        let saved = serde_json::to_string(&progress).unwrap();
        let loaded: Progress = serde_json::from_str(&saved).unwrap();
        assert_eq!(ArcanePost::saved(&loaded), post);
    }

    #[test]
    fn test_sample_arrives_at_the_passage_and_stays_out_of_the_save() {
        let mut post = ArcanePost::sample(date(FRIDAY));
        open(&mut post, FRIDAY, 21);
        assert_eq!(post.waiting(), Some(SAMPLE_NUMBER));
        let mut progress = Progress::default();
        assert!(!post.write_to(&mut progress));
        assert_eq!(progress.arcanes_unlocked_date(), None);
        assert!(progress.arcanes_received_dates().is_empty());
    }

    #[test]
    fn test_courrier_lists_read_arcanes_by_arrival() {
        let clock = StoryClock::new(date(1), 9);
        let mut post = unlocked(3);
        open(&mut post, FRIDAY, 21);
        assert!(post.mark_read(1));
        open(&mut post, SUNDAY, 21);
        let letters = [
            (clock.day_of(date(FRIDAY)), Entry::Main(19)),
            (clock.day_of(date(SATURDAY)), Entry::Main(20)),
            (clock.day_of(date(SUNDAY)), Entry::Main(21)),
        ];
        let courrier = post.courrier(&letters, &clock);
        let entries: Vec<Entry> = courrier.iter().map(|(_, entry)| *entry).collect();
        assert_eq!(
            entries,
            [
                Entry::Main(19),
                Entry::Arcane(1),
                Entry::Main(20),
                Entry::Main(21)
            ]
        );
        assert_eq!(clock.date_of(courrier[1].0), date(FRIDAY));
    }

    #[test]
    fn test_reopening_from_the_courrier_finds_the_right_mail() {
        let courrier = [
            (1, Entry::Main(0)),
            (1, Entry::Arcane(1)),
            (2, Entry::Gazette(0)),
            (3, Entry::Arcane(2)),
        ];
        assert_eq!(reopened(&courrier, 0), Some(MailStep::Letter(0)));
        assert_eq!(reopened(&courrier, 1), Some(MailStep::Arcane(1)));
        assert_eq!(reopened(&courrier, 2), Some(MailStep::Letter(1)));
        assert_eq!(reopened(&courrier, 3), Some(MailStep::Arcane(2)));
        assert_eq!(reopened(&courrier, 4), None);
    }
}
