use super::{Line, MUTED, PINK, Segment, width};
use crate::app_state::AppState;
use crate::potager::Action;
use crate::scene::decorations::ARCANE_VIOLET;
use crossterm::style::Color;

const GAP: &str = "   ";
const COMPACT_GAP: &str = "  ";

enum Item {
    Key(char, &'static str),
    /// `[Entrée]` and what it does right now.
    Enter(&'static str),
    Counter(char, String),
    /// Same text as a `Key`, blinking violet: an Arcane waits.
    Glow(char, &'static str),
    Alert {
        key: char,
        label: String,
        detail: Option<String>,
    },
}

impl Item {
    fn alert(key: char, label: &str, detail: Option<String>) -> Self {
        Self::Alert {
            key,
            label: format!("{label}\u{202F}!"),
            detail,
        }
    }

    fn text(&self, is_compact: bool) -> String {
        match self {
            Self::Key(key, _) | Self::Glow(key, _) if is_compact => format!("[{key}]"),
            Self::Enter(_) if is_compact => "[Entrée]".to_string(),
            Self::Enter(label) => format!("[Entrée] {label}"),
            Self::Key(key, label) | Self::Glow(key, label) => format!("[{key}] {label}"),
            Self::Alert {
                key,
                label,
                detail: Some(detail),
            } if !is_compact => format!("[{key}] {label} {detail}"),
            Self::Counter(key, label) | Self::Alert { key, label, .. } => {
                format!("[{key}] {label}")
            }
        }
    }

    fn color(&self, is_lit: bool) -> Color {
        match self {
            Self::Alert { .. } if is_lit => PINK,
            Self::Glow(..) if is_lit => ARCANE_VIOLET,
            _ => MUTED,
        }
    }
}

pub fn line(state: &AppState, is_lit: bool, max_width: usize) -> Line {
    let items = items(state);
    let full = join(&items, false, is_lit);
    if width(&full) <= max_width {
        full
    } else {
        join(&items, true, is_lit)
    }
}

fn items(state: &AppState) -> Vec<Item> {
    let mail = if state.is_mail_waiting {
        Item::alert('c', "Lettre", None)
    } else if state.is_arcane_waiting {
        Item::Glow('c', "Courrier")
    } else {
        Item::Key('c', "Courrier")
    };
    let finds = state
        .finds_hint
        .filter(|_| state.potager_keys.is_none())
        .map(|hint| Item::alert('r', hint, None));
    let count = format!("{}/{}", state.badges_earned, state.badges_total);
    let badges = if state.has_new_badge {
        Item::alert('b', "Badge", Some(count))
    } else {
        Item::Counter('b', format!("Badges {count}"))
    };
    let potager = state.potager_keys.unwrap_or_default();
    [
        potager
            .action
            .map(|action| Item::Enter(action_label(action))),
        potager.can_tend.then_some(Item::Key('o', "S'occuper")),
        Some(mail),
        finds,
        Some(badges),
        state
            .holiday
            .is_december
            .then_some(Item::Key('v', "Calendrier")),
        Some(Item::Key('h', "Aide")),
        Some(Item::Key('q', "Quitter")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn action_label(action: Action) -> &'static str {
    match action {
        Action::Sow => "Semer",
        Action::Water => "Arroser",
        Action::Harvest => "Récolter",
    }
}

fn join(items: &[Item], is_compact: bool, is_lit: bool) -> Line {
    let gap = if is_compact { COMPACT_GAP } else { GAP };
    let mut line = Line::new();
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            line.push(Segment::new(gap, MUTED));
        }
        line.push(Segment::new(item.text(is_compact), item.color(is_lit)));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::PotagerKeys;
    use crate::config::LocationDisplay;
    use crate::holiday::Holiday;
    use crate::hud::text;
    use crate::weather::{WeatherLocation, WeatherUnits};
    use chrono::NaiveDate;

    fn state() -> AppState {
        let location = WeatherLocation {
            latitude: 0.0,
            longitude: 0.0,
            elevation: None,
        };
        let mut state = AppState::new(
            location,
            None,
            LocationDisplay::default(),
            false,
            WeatherUnits::default(),
        );
        state.set_progress_summary(false, 3, 12);
        state
    }

    fn colors(line: &Line) -> Vec<(String, Color)> {
        line.iter()
            .filter(|segment| !segment.text.trim().is_empty())
            .map(|segment| (segment.text.clone(), segment.color))
            .collect()
    }

    #[test]
    fn test_idle_toolbar_lists_every_key_in_grey() {
        let line = line(&state(), true, 66);

        assert_eq!(
            text(&line),
            "[c] Courrier   [b] Badges 3/12   [h] Aide   [q] Quitter"
        );
        assert!(line.iter().all(|segment| segment.color == MUTED));
    }

    #[test]
    fn test_waiting_letter_blinks_pink_and_grey() {
        let mut state = state();
        state.set_progress_summary(true, 3, 12);

        let lit = line(&state, true, 66);
        assert_eq!(colors(&lit)[0], ("[c] Lettre\u{202F}!".to_string(), PINK));
        let dim = line(&state, false, 66);
        assert_eq!(colors(&dim)[0], ("[c] Lettre\u{202F}!".to_string(), MUTED));
    }

    #[test]
    fn test_visible_find_comes_right_after_the_mail_key() {
        let mut state = state();
        state.set_finds_hint(Some("Objet"));

        let line = line(&state, true, 76);
        assert_eq!(
            text(&line),
            "[c] Courrier   [r] Objet\u{202F}!   [b] Badges 3/12   [h] Aide   [q] Quitter"
        );
        assert_eq!(colors(&line)[1].1, PINK);
        assert_eq!(colors(&line)[0].1, MUTED);
    }

    #[test]
    fn test_waiting_arcane_blinks_courrier_violet_once_the_letters_are_read() {
        let mut state = state();
        state.is_arcane_waiting = true;
        let lit = line(&state, true, 200);
        let dim = line(&state, false, 200);
        assert_eq!(colors(&lit)[0], ("[c] Courrier".to_string(), ARCANE_VIOLET));
        assert_eq!(colors(&dim)[0], ("[c] Courrier".to_string(), MUTED));
        state.set_progress_summary(true, 3, 12);
        let letter = line(&state, true, 200);
        assert_eq!(
            colors(&letter)[0],
            ("[c] Lettre\u{202F}!".to_string(), PINK)
        );
    }

    #[test]
    fn test_new_badge_blinks_pink_and_grey() {
        let mut state = state();
        state.set_new_badge(true);

        let lit = line(&state, true, 66);
        assert_eq!(
            text(&lit),
            "[c] Courrier   [b] Badge\u{202F}! 3/12   [h] Aide   [q] Quitter"
        );
        assert_eq!(
            colors(&lit)[1],
            ("[b] Badge\u{202F}! 3/12".to_string(), PINK)
        );
        let dim = line(&state, false, 66);
        assert_eq!(colors(&dim)[1].1, MUTED);
    }

    #[test]
    fn test_seen_badges_bring_back_the_grey_count() {
        let mut state = state();
        state.set_new_badge(true);
        state.set_new_badge(false);

        let line = line(&state, true, 66);
        assert_eq!(colors(&line)[1], ("[b] Badges 3/12".to_string(), MUTED));
    }

    #[test]
    fn test_crowded_toolbar_with_new_badge_fits_70_columns() {
        let mut state = state();
        state.set_progress_summary(true, 54, 54);
        state.set_finds_hint(Some("Objet et bouteille"));
        state.set_new_badge(true);

        let line = line(&state, true, 66);
        assert!(width(&line) <= 66, "{}", text(&line));
        assert_eq!(
            text(&line),
            "[c] Lettre\u{202F}!  [r] Objet et bouteille\u{202F}!  [b] Badge\u{202F}!  [h]  [q]"
        );
        assert!(colors(&line)[..3].iter().all(|(_, color)| *color == PINK));
    }

    #[test]
    fn test_calendar_key_shows_only_in_december() {
        let mut state = state();
        state.holiday = Holiday::on(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        assert_eq!(
            text(&line(&state, true, 80)),
            "[c] Courrier   [b] Badges 3/12   [v] Calendrier   [h] Aide   [q] Quitter"
        );
        state.holiday = Holiday::on(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        assert!(text(&line(&state, true, 80)).contains("[v] Calendrier"));

        for (month, day) in [(11, 30), (1, 1)] {
            state.holiday = Holiday::on(NaiveDate::from_ymd_opt(2026, month, day).unwrap());
            assert!(!text(&line(&state, true, 80)).contains("[v]"));
        }
    }

    #[test]
    fn test_crowded_december_toolbar_fits_70_columns() {
        let mut state = state();
        state.holiday = Holiday::on(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
        state.set_progress_summary(true, 54, 54);
        state.set_finds_hint(Some("Objet et bouteille"));
        state.set_new_badge(true);

        let line = line(&state, true, 66);
        assert!(width(&line) <= 66, "{}", text(&line));
        assert!(text(&line).ends_with("[v]  [h]  [q]"));
    }

    #[test]
    fn test_crowded_toolbar_fits_70_columns() {
        let mut state = state();
        state.set_progress_summary(true, 54, 54);
        state.set_finds_hint(Some("Objet et bouteille"));

        let line = line(&state, true, 66);
        assert!(width(&line) <= 66, "{}", text(&line));
        assert_eq!(
            text(&line),
            "[c] Lettre\u{202F}!  [r] Objet et bouteille\u{202F}!  [b] Badges 54/54  [h]  [q]"
        );
    }

    #[test]
    fn test_potager_keys_come_first_only_in_the_potager() {
        let mut state = state();
        state.set_finds_hint(Some("Objet"));
        state.potager_keys = Some(PotagerKeys {
            action: Some(Action::Water),
            can_tend: true,
        });
        assert_eq!(
            text(&line(&state, true, 200)),
            "[Entrée] Arroser   [o] S'occuper   [c] Courrier   [b] Badges 3/12   [h] Aide   [q] Quitter"
        );
        state.potager_keys = Some(PotagerKeys::default());
        assert_eq!(
            text(&line(&state, true, 200)),
            "[c] Courrier   [b] Badges 3/12   [h] Aide   [q] Quitter"
        );
        state.potager_keys = None;
        assert!(text(&line(&state, true, 200)).contains("[r] Objet"));
    }

    #[test]
    fn test_crowded_potager_toolbar_fits_70_columns() {
        let mut state = state();
        state.holiday = Holiday::on(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
        state.set_progress_summary(true, 54, 54);
        state.set_finds_hint(Some("Objet et bouteille"));
        state.set_new_badge(true);
        state.potager_keys = Some(PotagerKeys {
            action: Some(Action::Harvest),
            can_tend: true,
        });

        let line = line(&state, true, 66);
        assert!(width(&line) <= 66, "{}", text(&line));
        assert!(text(&line).starts_with("[Entrée]  [o]  [c] Lettre"));
    }
}
