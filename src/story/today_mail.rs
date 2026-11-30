use super::{StoryClock, Timeline};
use chrono::{Datelike, NaiveDate};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailItem {
    ChocolutinNote(NaiveDate),
    Letter(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodaysNotes {
    pub on: NaiveDate,
    pub days: Vec<u32>,
}

impl TodaysNotes {
    pub fn on_day(
        saved: Option<Self>,
        today: NaiveDate,
        missed: impl FnOnce() -> Vec<u32>,
    ) -> Self {
        match saved {
            Some(saved) if saved.on == today => saved,
            _ => Self {
                on: today,
                days: missed(),
            },
        }
    }

    pub fn dates(&self) -> Vec<NaiveDate> {
        self.days
            .iter()
            .filter_map(|&day| NaiveDate::from_ymd_opt(self.on.year(), 12, day))
            .collect()
    }
}

pub struct TodayMail(Vec<MailItem>);

impl TodayMail {
    pub fn new(notes: &[NaiveDate], letters: impl IntoIterator<Item = (NaiveDate, usize)>) -> Self {
        let mut dated: Vec<(NaiveDate, MailItem)> = notes
            .iter()
            .map(|&date| (date, MailItem::ChocolutinNote(date)))
            .chain(
                letters
                    .into_iter()
                    .map(|(date, index)| (date, MailItem::Letter(index))),
            )
            .collect();
        dated.sort_by_key(|&(date, item)| (date, matches!(item, MailItem::Letter(_))));
        Self(dated.into_iter().map(|(_, item)| item).collect())
    }

    pub fn beside(&self, item: MailItem, step: isize) -> Option<MailItem> {
        let position = self.0.iter().position(|&listed| listed == item)?;
        self.0.get(position.checked_add_signed(step)?).copied()
    }

    pub fn next(
        &self,
        open: Option<MailItem>,
        is_read: impl Fn(MailItem) -> bool,
    ) -> Option<MailItem> {
        open.and_then(|item| self.beside(item, 1))
            .or_else(|| self.0.iter().copied().find(|&item| !is_read(item)))
    }
}

pub fn today_mail(
    notes: &TodaysNotes,
    timeline: &Timeline,
    clock: &StoryClock,
    letters: Range<usize>,
) -> TodayMail {
    TodayMail::new(
        &notes.dates(),
        letters.filter_map(|index| {
            let (day, _) = timeline.mail_at(index)?;
            Some((clock.date_of(day), index))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn december(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn note(day: u32) -> MailItem {
        MailItem::ChocolutinNote(december(day))
    }

    fn absence() -> TodayMail {
        TodayMail::new(
            &[december(2), december(3), december(4)],
            [
                (december(2), 0),
                (december(2), 1),
                (december(3), 2),
                (december(4), 3),
                (december(5), 4),
                (december(5), 5),
            ],
        )
    }

    #[test]
    fn test_each_missed_day_gives_its_note_then_its_letters_then_today_letters() {
        assert_eq!(
            absence().0,
            [
                note(2),
                MailItem::Letter(0),
                MailItem::Letter(1),
                note(3),
                MailItem::Letter(2),
                note(4),
                MailItem::Letter(3),
                MailItem::Letter(4),
                MailItem::Letter(5),
            ]
        );
    }

    #[test]
    fn test_mail_key_walks_the_day_order_from_the_first_unread() {
        let mail = absence();
        let mut read = Vec::new();
        let mut open = None;
        let mut walked = Vec::new();
        while let Some(item) = mail.next(open, |item| read.contains(&item)) {
            read.push(item);
            walked.push(item);
            open = Some(item);
        }
        assert_eq!(walked, absence().0);
        let read_first_two = |item| item == note(2) || item == MailItem::Letter(0);
        assert_eq!(mail.next(None, read_first_two), Some(MailItem::Letter(1)));
    }

    #[test]
    fn test_arrows_follow_the_same_order_and_stop_at_both_ends() {
        let mail = absence();
        assert_eq!(mail.beside(MailItem::Letter(1), 1), Some(note(3)));
        assert_eq!(mail.beside(note(3), -1), Some(MailItem::Letter(1)));
        assert_eq!(mail.beside(note(2), -1), None);
        assert_eq!(mail.beside(MailItem::Letter(5), 1), None);
        assert_eq!(mail.beside(note(1), 1), None);
    }

    #[test]
    fn test_relaunch_the_same_day_keeps_the_notes_even_once_read() {
        let morning = TodaysNotes::on_day(None, december(5), || vec![2, 3]);
        let relaunch = TodaysNotes::on_day(Some(morning.clone()), december(5), Vec::new);
        let tomorrow = TodaysNotes::on_day(Some(morning.clone()), december(6), || vec![4]);

        assert_eq!(relaunch, morning);
        assert_eq!(relaunch.dates(), [december(2), december(3)]);
        assert_eq!(
            tomorrow,
            TodaysNotes {
                on: december(6),
                days: vec![4]
            }
        );
    }
}
