use crate::animation::invocation::{Invocation, Pose};
use crossterm::event::KeyCode;

pub const BUBBLE: &str = "Mes hommages. Voilà des siècles qu'on ne m'avait appelé. Je passerai chez toi le soir, désormais.";
pub const FOOTER: &str = "[Echap] passer";
const DARKENING_FRAMES: u16 = 30;
const ARRIVING_FRAMES: u16 = 60;
const CASTING_FRAMES: u16 = 60;
const SPEAKING_FRAMES: u16 = 90;
const LEAVING_FRAMES: u16 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Darkening(u16),
    Arriving(u16),
    Casting(u16),
    Speaking(u16),
    Leaving(u16),
}

fn progress(frame: u16, frames: u16) -> f32 {
    f32::from(frame + 1) / f32::from(frames)
}

impl Step {
    pub const START: Self = Self::Darkening(0);

    pub fn tick(self) -> Option<Self> {
        Some(match self {
            Self::Darkening(frame) if frame + 1 < DARKENING_FRAMES => Self::Darkening(frame + 1),
            Self::Darkening(_) => Self::Arriving(0),
            Self::Arriving(frame) if frame + 1 < ARRIVING_FRAMES => Self::Arriving(frame + 1),
            Self::Arriving(_) => Self::Casting(0),
            Self::Casting(frame) if frame + 1 < CASTING_FRAMES => Self::Casting(frame + 1),
            Self::Casting(_) => Self::Speaking(0),
            Self::Speaking(frame) if frame + 1 < SPEAKING_FRAMES => Self::Speaking(frame + 1),
            Self::Speaking(_) => Self::Leaving(0),
            Self::Leaving(frame) if frame + 1 < LEAVING_FRAMES => Self::Leaving(frame + 1),
            Self::Leaving(_) => return None,
        })
    }

    pub fn press(self, code: KeyCode) -> Option<Self> {
        (code != KeyCode::Esc).then_some(self)
    }

    pub fn shows_violet_mailbox(self) -> bool {
        match self {
            Self::Darkening(_) | Self::Arriving(_) => false,
            Self::Casting(frame) => frame >= CASTING_FRAMES / 2,
            Self::Speaking(_) | Self::Leaving(_) => true,
        }
    }

    pub fn is_speaking(self) -> bool {
        matches!(self, Self::Speaking(_))
    }

    pub fn scene(self) -> Invocation {
        let (mage, sky_sparkles) = match self {
            Self::Darkening(frame) => (Pose::Hidden, Some(frame)),
            Self::Arriving(frame) => (
                Pose::Arriving(progress(frame, ARRIVING_FRAMES)),
                Some(DARKENING_FRAMES + frame),
            ),
            Self::Casting(frame) => (Pose::Casting(frame), None),
            Self::Speaking(_) => (Pose::Hovering, None),
            Self::Leaving(frame) => (Pose::Leaving(progress(frame, LEAVING_FRAMES)), None),
        };
        Invocation {
            mage,
            sky_sparkles,
            shows_violet_mailbox: self.shows_violet_mailbox(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FPS: usize = 30;

    fn walk() -> Vec<Step> {
        let mut steps = vec![Step::START];
        while let Some(next) = steps.last().and_then(|step| step.tick()) {
            steps.push(next);
        }
        steps
    }

    fn stage(step: Step) -> u8 {
        match step {
            Step::Darkening(_) => 0,
            Step::Arriving(_) => 1,
            Step::Casting(_) => 2,
            Step::Speaking(_) => 3,
            Step::Leaving(_) => 4,
        }
    }

    #[test]
    fn test_scene_walks_every_step_in_order_then_ends() {
        let mut stages: Vec<u8> = walk().into_iter().map(stage).collect();
        stages.dedup();
        assert_eq!(stages, [0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_scene_lasts_about_ten_seconds() {
        let frames = walk().len();
        assert!((8 * FPS..=12 * FPS).contains(&frames), "{frames}");
    }

    #[test]
    fn test_echap_ends_the_scene_at_any_step() {
        for step in walk() {
            assert_eq!(step.press(KeyCode::Esc), None, "{step:?}");
            assert_eq!(step.press(KeyCode::Enter), Some(step));
            assert_eq!(step.press(KeyCode::Char('c')), Some(step));
        }
    }

    #[test]
    fn test_violet_mailbox_appears_while_casting_then_stays() {
        let shown: Vec<bool> = walk().into_iter().map(Step::shows_violet_mailbox).collect();
        let first = shown.iter().position(|is_shown| *is_shown).unwrap();
        assert!(shown[first..].iter().all(|is_shown| *is_shown));
        assert!(matches!(walk()[first], Step::Casting(_)));
    }

    #[test]
    fn test_sky_sparkles_before_the_mage_arrives_then_mage_crosses_the_sky() {
        let start = Step::START.scene();
        assert_eq!(start.mage, Pose::Hidden);
        assert!(start.sky_sparkles.is_some());
        assert_eq!(
            Step::Arriving(ARRIVING_FRAMES - 1).scene().mage,
            Pose::Arriving(1.0)
        );
        assert_eq!(Step::Speaking(0).scene().mage, Pose::Hovering);
        assert_eq!(
            Step::Leaving(LEAVING_FRAMES - 1).scene().mage,
            Pose::Leaving(1.0)
        );
    }

    #[test]
    fn test_bubble_is_one_short_line_with_project_typography() {
        assert!(BUBBLE.chars().count() <= 120);
        assert!(!BUBBLE.contains('\n'));
        let chars: Vec<char> = BUBBLE.chars().collect();
        for (index, mark) in chars.iter().enumerate() {
            if matches!(mark, ';' | ':' | '!' | '?') {
                assert_eq!(chars.get(index.wrapping_sub(1)), Some(&'\u{202F}'));
            }
        }
        assert!(Step::Speaking(0).is_speaking());
        assert!(!Step::Leaving(0).is_speaking());
    }
}
