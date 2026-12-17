#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailStep {
    PostmanNote,
    Letter(usize),
    Arcane(usize),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMail {
    Letter(usize),
    Note,
}

pub fn is_postman_note_waiting(box_full: bool, note_day: Option<usize>, day: usize) -> bool {
    box_full && note_day != Some(day)
}

pub fn next_mail(
    open_mail: Option<OpenMail>,
    range_start: usize,
    available: usize,
    letters_read: usize,
    is_note_waiting: bool,
    waiting_arcane: Option<usize>,
) -> Option<MailStep> {
    let arcane_or = |step| waiting_arcane.map_or(step, MailStep::Arcane);
    if available == 0 {
        return match open_mail {
            Some(OpenMail::Note) => Some(arcane_or(MailStep::Close)),
            _ => waiting_arcane.map(MailStep::Arcane),
        };
    }
    Some(match open_mail {
        Some(OpenMail::Letter(index)) if index < range_start => {
            if letters_read < available {
                MailStep::Letter(letters_read)
            } else if is_note_waiting {
                MailStep::PostmanNote
            } else {
                arcane_or(MailStep::Close)
            }
        }
        Some(OpenMail::Letter(index)) if index + 1 < available => MailStep::Letter(index + 1),
        Some(OpenMail::Letter(_)) => arcane_or(MailStep::Close),
        _ if is_note_waiting => MailStep::PostmanNote,
        Some(OpenMail::Note) if letters_read < available => MailStep::Letter(letters_read),
        Some(OpenMail::Note) => arcane_or(MailStep::Close),
        None if letters_read < available => MailStep::Letter(letters_read),
        None => arcane_or(MailStep::Letter(available - 1)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::content::letters;
    use crate::story::pause::is_box_full;
    use crate::story::season::SeasonTwo;
    use crate::story::sources::{self, Recipes};
    use crate::story::{StoryClock, Timeline};
    use chrono::NaiveDate;

    fn timeline_on(day: usize) -> Timeline {
        let clock = StoryClock::new(NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), 9);
        Timeline::new(
            &sources::registered(
                letters::defaults().len(),
                SeasonTwo::default(),
                Recipes::default(),
            ),
            &clock,
            day,
        )
    }

    #[test]
    fn test_full_box_opens_the_postman_note_before_any_letter() {
        let timeline = timeline_on(7);
        let available = timeline.delivered_by(7);
        let waiting = is_postman_note_waiting(is_box_full(&timeline, 7, 0), None, 7);

        assert!(waiting);
        assert_eq!(
            next_mail(None, 0, available, 0, waiting, None),
            Some(MailStep::PostmanNote)
        );
        assert_eq!(
            next_mail(None, 0, available, 0, false, None),
            Some(MailStep::Letter(0))
        );
        assert_eq!(
            next_mail(Some(OpenMail::Letter(0)), 0, available, 0, waiting, None),
            Some(MailStep::Letter(1))
        );
        assert_eq!(
            next_mail(
                Some(OpenMail::Letter(available - 1)),
                0,
                available,
                0,
                waiting,
                None
            ),
            Some(MailStep::Close)
        );
    }

    #[test]
    fn test_opened_postman_note_comes_back_only_with_a_new_pause() {
        let timeline = timeline_on(7);
        let available = timeline.delivered_by(7);
        let waiting = is_postman_note_waiting(is_box_full(&timeline, 7, 0), Some(7), 7);

        assert!(!waiting);
        assert_eq!(
            next_mail(None, 0, available, 0, waiting, None),
            Some(MailStep::Letter(0))
        );
        assert!(!is_postman_note_waiting(
            is_box_full(&timeline, 7, 1),
            None,
            7
        ));
        assert!(is_postman_note_waiting(
            is_box_full(&timeline_on(8), 8, 1),
            Some(7),
            8
        ));
    }

    #[test]
    fn test_mail_from_a_past_letter_jumps_to_the_next_unread() {
        assert_eq!(
            next_mail(Some(OpenMail::Letter(1)), 5, 8, 6, false, None),
            Some(MailStep::Letter(6))
        );
        assert_eq!(
            next_mail(Some(OpenMail::Letter(4)), 5, 8, 6, true, None),
            Some(MailStep::Letter(6))
        );
        assert_eq!(
            next_mail(Some(OpenMail::Letter(1)), 5, 8, 8, true, None),
            Some(MailStep::PostmanNote)
        );
        assert_eq!(
            next_mail(Some(OpenMail::Letter(1)), 5, 8, 8, false, None),
            Some(MailStep::Close)
        );
        assert_eq!(
            next_mail(Some(OpenMail::Letter(5)), 5, 8, 8, false, None),
            Some(MailStep::Letter(6))
        );
    }

    #[test]
    fn test_empty_courrier_opens_nothing() {
        assert_eq!(next_mail(None, 0, 0, 0, true, None), None);
    }

    #[test]
    fn test_mail_after_a_note_opens_the_next_unread_or_closes() {
        let note = Some(OpenMail::Note);
        assert_eq!(
            next_mail(note, 5, 8, 6, true, None),
            Some(MailStep::PostmanNote)
        );
        assert_eq!(
            next_mail(note, 5, 8, 6, false, None),
            Some(MailStep::Letter(6))
        );
        assert_eq!(next_mail(note, 5, 8, 8, false, None), Some(MailStep::Close));
        assert_eq!(next_mail(note, 0, 0, 0, false, None), Some(MailStep::Close));
    }

    #[test]
    fn test_waiting_arcane_comes_after_the_unread_letters() {
        let letter = |index| Some(OpenMail::Letter(index));
        assert_eq!(
            next_mail(None, 0, 5, 3, false, Some(1)),
            Some(MailStep::Letter(3))
        );
        assert_eq!(
            next_mail(letter(3), 0, 5, 4, false, Some(1)),
            Some(MailStep::Letter(4))
        );
        assert_eq!(
            next_mail(letter(4), 0, 5, 5, false, Some(1)),
            Some(MailStep::Arcane(1))
        );
        assert_eq!(
            next_mail(None, 0, 5, 5, false, Some(1)),
            Some(MailStep::Arcane(1))
        );
        assert_eq!(
            next_mail(None, 0, 5, 5, false, None),
            Some(MailStep::Letter(4))
        );
        assert_eq!(
            next_mail(None, 0, 5, 3, true, Some(1)),
            Some(MailStep::PostmanNote)
        );
        assert_eq!(
            next_mail(None, 0, 0, 0, false, Some(1)),
            Some(MailStep::Arcane(1))
        );
    }
}
