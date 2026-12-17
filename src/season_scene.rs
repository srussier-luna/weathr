use crate::render::TerminalRenderer;
use crossterm::event::KeyCode;
#[cfg(feature = "dev-date")]
use crossterm::event::{self, Event, KeyEvent, KeyModifiers};
use crossterm::style::Color;
use std::io;
#[cfg(feature = "dev-date")]
use std::time::{Duration, Instant};

const FRAMES_PER_ROW: u16 = 6;
const FOOTER: &str = "[Entrée] continuer";
#[cfg(feature = "dev-date")]
const REPLAY_FRAME: Duration = Duration::from_millis(1000 / 30);
#[cfg(feature = "dev-date")]
const REPLAY_HOLD: Duration = Duration::from_secs(3);

const SEASON_ONE_END: [&str; 9] = [
    r"\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/\/",
    "",
    r" _____  _                _____             _",
    r"|_   _|| |__    ___     | ____| _ __    __| |",
    r"  | |  | '_ \  / _ \    |  _|  | '_ \  / _` |",
    r"  | |  | | | ||  __/    | |___ | | | || (_| |",
    r"  |_|  |_| |_| \___|    |_____||_| |_| \__,_|",
    "",
    "Saison 1",
];

const SEASON_TWO_OPENING: [&str; 7] = [
    r" ____          _                        ____",
    r"/ ___|   __ _ (_) ___   ___   _ __     |___ \",
    r"\___ \  / _` || |/ __| / _ \ | '_ \      __) |",
    r" ___) || (_| || |\__ \| (_) || | | |    / __/",
    r"|____/  \__,_||_||___/ \___/ |_| |_|   |_____|",
    "",
    r". * . * . * . * . * . * . * . * . * . * . * .",
];

/// The two full-screen scenes between the seasons, each played once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    SeasonOneEnd,
    SeasonTwoOpening,
}

impl Scene {
    fn art(self) -> &'static [&'static str] {
        match self {
            Scene::SeasonOneEnd => &SEASON_ONE_END,
            Scene::SeasonTwoOpening => &SEASON_TWO_OPENING,
        }
    }

    fn color(self) -> Color {
        match self {
            Scene::SeasonOneEnd => Color::Yellow,
            Scene::SeasonTwoOpening => Color::Green,
        }
    }
}

/// A scene being played: its rows appear one by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Showing {
    pub scene: Scene,
    frame: u16,
}

impl Showing {
    pub fn start(scene: Scene) -> Self {
        Self { scene, frame: 0 }
    }

    fn rows_shown(self) -> usize {
        usize::from(self.frame / FRAMES_PER_ROW).min(self.scene.art().len())
    }

    fn is_complete(self) -> bool {
        self.rows_shown() == self.scene.art().len()
    }

    pub fn tick(self) -> Self {
        if self.is_complete() {
            self
        } else {
            Self {
                frame: self.frame + 1,
                ..self
            }
        }
    }

    /// `None` once the scene is over.
    pub fn press(self, code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') if self.is_complete() => None,
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') => Some(Self {
                frame: FRAMES_PER_ROW * self.scene.art().len() as u16,
                ..self
            }),
            _ => Some(self),
        }
    }

    pub fn render(self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        let (_, height) = renderer.get_size();
        renderer.clear()?;
        let art = self.scene.art();
        let top = height.saturating_sub(art.len() as u16) / 2;
        let width = art.iter().map(|row| row.chars().count()).max().unwrap_or(0);
        let shown: Vec<String> = art[..self.rows_shown()]
            .iter()
            .map(|row| format!("{row:<width$}"))
            .collect();
        renderer.render_centered_colored(&shown, top, self.scene.color())?;
        if self.is_complete() {
            renderer.render_centered_colored(
                &[FOOTER.to_string()],
                height.saturating_sub(2),
                Color::Grey,
            )?;
        }
        Ok(())
    }
}

/// `--animation`: both scenes back to back, each held on its last frame;
/// the save is never read nor written.
#[cfg(feature = "dev-date")]
pub fn replay(renderer: &mut TerminalRenderer) -> io::Result<()> {
    for scene in [Scene::SeasonOneEnd, Scene::SeasonTwoOpening] {
        let mut showing = Showing::start(scene);
        let mut complete_since: Option<Instant> = None;
        while complete_since.is_none_or(|since| since.elapsed() < REPLAY_HOLD) {
            showing.render(renderer)?;
            renderer.flush()?;
            if event::poll(REPLAY_FRAME)? {
                match event::read()? {
                    Event::Resize(width, height) => renderer.manual_resize(width, height)?,
                    Event::Key(key) if is_quit(key) => return Ok(()),
                    Event::Key(key) => match showing.press(key.code) {
                        Some(next) => showing = next,
                        None => break,
                    },
                    _ => {}
                }
            }
            showing = showing.tick();
            if showing.is_complete() && complete_since.is_none() {
                complete_since = Some(Instant::now());
            }
        }
    }
    Ok(())
}

#[cfg(feature = "dev-date")]
fn is_quit(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))
        || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(scene: Scene, frames: u16) -> Showing {
        (0..frames).fold(Showing::start(scene), |showing, _| showing.tick())
    }

    #[test]
    fn test_rows_appear_one_by_one_then_wait_for_a_key() {
        let showing = Showing::start(Scene::SeasonOneEnd);
        assert_eq!(showing.rows_shown(), 0);
        assert_eq!(played(Scene::SeasonOneEnd, FRAMES_PER_ROW).rows_shown(), 1);

        let done = played(Scene::SeasonOneEnd, 1000);
        assert!(done.is_complete());
        assert_eq!(done.tick(), done);
        assert_eq!(done.press(KeyCode::Char('x')), Some(done));
        assert_eq!(done.press(KeyCode::Enter), None);
    }

    #[test]
    fn test_first_key_shows_the_whole_scene_second_one_ends_it() {
        let shown = Showing::start(Scene::SeasonTwoOpening)
            .press(KeyCode::Esc)
            .unwrap();
        assert!(shown.is_complete());
        assert_eq!(shown.press(KeyCode::Esc), None);
    }
}
