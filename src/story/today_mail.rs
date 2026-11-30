use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailItem {
    ChocolutinNote(NaiveDate),
    Letter(usize),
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

    pub fn has_unread_after(&self, item: MailItem, is_read: impl Fn(MailItem) -> bool) -> bool {
        self.0
            .iter()
            .skip_while(|&&listed| listed != item)
            .skip(1)
            .any(|&listed| !is_read(listed))
    }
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
    fn test_unread_after_counts_notes_and_letters() {
        let mail = absence();
        let read_until_letter_one =
            |item| matches!(item, MailItem::Letter(index) if index <= 1) || item == note(2);
        assert!(mail.has_unread_after(MailItem::Letter(1), read_until_letter_one));
        assert!(!mail.has_unread_after(MailItem::Letter(5), |_| false));
        assert!(!mail.has_unread_after(MailItem::Letter(9), |_| false));
    }
}
