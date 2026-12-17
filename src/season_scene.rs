use crate::animation::postman::RIDER;
use crate::render::TerminalRenderer;
use crossterm::event::KeyCode;
#[cfg(feature = "dev-date")]
use crossterm::event::{self, Event, KeyEvent, KeyModifiers};
use crossterm::style::Color;
use std::f64::consts::PI;
use std::io;
#[cfg(feature = "dev-date")]
use std::time::{Duration, Instant};

const WIDTH: i32 = 78;
const HEIGHT: i32 = 22;
const FPS: f64 = 30.0;
const FOOTER: &str = "  [Entrée] continuer  ";
const FOOTER_ROW: f64 = 21.0;
const FOOTER_LEAD: f64 = 0.3;
#[cfg(feature = "dev-date")]
const REPLAY_FRAME: Duration = Duration::from_millis(1000 / 30);
#[cfg(feature = "dev-date")]
const REPLAY_HOLD: Duration = Duration::from_secs(3);

const THE_END: [&str; 5] = [
    r" _____  _                _____             _",
    r"|_   _|| |__    ___     | ____| _ __    __| |",
    r"  | |  | '_ \  / _ \    |  _|  | '_ \  / _` |",
    r"  | |  | | | ||  __/    | |___ | | | || (_| |",
    r"  |_|  |_| |_| \___|    |_____||_| |_| \__,_|",
];

const SAISON_2: [&str; 5] = [
    r" ____          _                        ____",
    r"/ ___|   __ _ (_) ___   ___   _ __     |___ \",
    r"\___ \  / _` || |/ __| / _ \ | '_ \      __) |",
    r" ___) || (_| || |\__ \| (_) || | | |    / __/",
    r"|____/  \__,_||_||___/ \___/ |_| |_|   |_____|",
];

const BANNER: &str = "< THE END · SAISON 1 >";
const WAKING: &str = "  ·  le village se réveille  ·  ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    Dusk,
    White,
    Yellow,
    Orange,
    Pink,
    Mauve,
    Forest,
    Blue,
}

impl Ink {
    fn color(self) -> Color {
        let (r, g, b) = match self {
            Ink::Dusk => (0x6b, 0x64, 0x80),
            Ink::White => (0xec, 0xe8, 0xf2),
            Ink::Yellow => (0xff, 0xcc, 0x00),
            Ink::Orange => (0xfb, 0x92, 0x3c),
            Ink::Pink => (0xf9, 0xa8, 0xd4),
            Ink::Mauve => (0xc0, 0x84, 0xfc),
            Ink::Forest => (0x15, 0x80, 0x3d),
            Ink::Blue => (0x60, 0xa5, 0xfa),
        };
        Color::Rgb { r, g, b }
    }
}

/// The two full-screen scenes between the seasons, each played once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    SeasonOneEnd,
    SeasonTwoOpening,
}

impl Scene {
    fn seconds(self) -> f64 {
        match self {
            Scene::SeasonOneEnd => 9.0,
            Scene::SeasonTwoOpening => 8.0,
        }
    }

    fn frames(self) -> u16 {
        (self.seconds() * FPS).ceil() as u16
    }

    /// The scene `t` seconds in, on its 78 × 22 grid.
    fn grid(self, t: f64) -> Grid {
        let mut grid = Grid::new();
        match self {
            Scene::SeasonOneEnd => sunset(&mut grid, t),
            Scene::SeasonTwoOpening => sunrise(&mut grid, t),
        }
        if t >= self.seconds() - FOOTER_LEAD {
            grid.centered(FOOTER_ROW, FOOTER, Ink::Dusk, true);
        }
        grid
    }
}

/// One frame of a scene, drawn off-screen.
struct Grid {
    cells: Vec<(char, Ink)>,
}

fn js_round(value: f64) -> i32 {
    (value + 0.5).floor() as i32
}

fn hash(index: f64) -> f64 {
    let value = (index * 127.1 + 311.7).sin() * 43758.5453;
    value - value.floor()
}

fn progress(t: f64, from: f64, to: f64) -> f64 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

fn ease(p: f64) -> f64 {
    if p < 0.5 {
        2.0 * p * p
    } else {
        1.0 - (-2.0 * p + 2.0).powi(2) / 2.0
    }
}

fn ridge(x: i32) -> i32 {
    let x = f64::from(x);
    js_round(15.0 - (3.5 + 2.6 * (x / 7.3).sin() + 1.6 * (x / 2.9 + 1.0).sin()))
}

impl Grid {
    fn new() -> Self {
        Self {
            cells: vec![(' ', Ink::Dusk); (WIDTH * HEIGHT) as usize],
        }
    }

    fn put(&mut self, x: f64, y: f64, ch: char, ink: Ink) {
        let (x, y) = (js_round(x), js_round(y));
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            self.cells[(y * WIDTH + x) as usize] = (ch, ink);
        }
    }

    /// Spaces leave what is behind unless `solid`.
    fn text(&mut self, x: f64, y: f64, text: &str, ink: Ink, solid: bool) {
        for (offset, ch) in text.chars().enumerate() {
            if ch != ' ' || solid {
                self.put(x + offset as f64, y, ch, ink);
            }
        }
    }

    fn centered(&mut self, y: f64, text: &str, ink: Ink, solid: bool) {
        let x = (WIDTH - text.chars().count() as i32).div_euclid(2);
        self.text(f64::from(x), y, text, ink, solid);
    }

    #[cfg(test)]
    fn row(&self, y: i32) -> String {
        let start = (y * WIDTH) as usize;
        self.cells[start..start + WIDTH as usize]
            .iter()
            .map(|(ch, _)| ch)
            .collect()
    }

    /// Visible cells as screen positions, the grid centred on a `width` ×
    /// `height` screen and clipped to it.
    fn placed(&self, width: u16, height: u16) -> impl Iterator<Item = (u16, u16, char, Ink)> + '_ {
        let (width, height) = (i32::from(width), i32::from(height));
        let left = (width - WIDTH) / 2;
        let top = (height - HEIGHT) / 2;
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, (ch, _))| *ch != ' ')
            .map(move |(index, &(ch, ink))| {
                let x = left + index as i32 % WIDTH;
                let y = top + index as i32 / WIDTH;
                (x, y, ch, ink)
            })
            .filter(move |&(x, y, _, _)| (0..width).contains(&x) && (0..height).contains(&y))
            .map(|(x, y, ch, ink)| (x as u16, y as u16, ch, ink))
    }

    fn render(&self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        let (width, height) = renderer.get_size();
        renderer.clear()?;
        for (x, y, ch, ink) in self.placed(width, height) {
            renderer.render_char(x, y, ch, ink.color())?;
        }
        Ok(())
    }
}

/// Non-blank cells of `art` centred on the grid, top row at `top`.
fn art_cells(art: &[&str], top: i32) -> Vec<(i32, i32, char)> {
    let width = art.iter().map(|row| row.chars().count()).max().unwrap_or(0) as i32;
    let left = (WIDTH - width).div_euclid(2);
    art.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter(|(_, ch)| *ch != ' ')
                .map(move |(x, ch)| (left + x as i32, top + y as i32, ch))
        })
        .collect()
}

fn hills(grid: &mut Grid) {
    for x in 0..WIDTH {
        let y = ridge(x);
        let slope = ridge(x + 1) - y;
        let ch = match slope {
            s if s < 0 => '/',
            s if s > 0 => '\\',
            _ => '_',
        };
        grid.put(f64::from(x), f64::from(y), ch, Ink::Dusk);
        for below in y + 1..HEIGHT {
            grid.put(f64::from(x), f64::from(below), ' ', Ink::Dusk);
        }
    }
}

/// « Gaston s'en va au couchant »: the Facteur rides across the setting sun
/// towing a banner, the season's Lettres flying off behind him.
fn sunset(grid: &mut Grid, t: f64) {
    for i in 0..30 {
        let x = (hash(f64::from(i)) * f64::from(WIDTH)).floor();
        let y = (hash(f64::from(i + 9)) * 8.0).floor();
        grid.put(x, y, '.', if y < 4.0 { Ink::Mauve } else { Ink::Pink });
    }
    let sun_y = 7.0 + t * 1.2;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let distance = ((f64::from(x) - 58.0) / 2.0).hypot(f64::from(y) - sun_y);
            if distance < 4.2 {
                let (ch, ink) = if distance < 3.0 {
                    ('@', Ink::Yellow)
                } else {
                    ('o', Ink::Orange)
                };
                grid.put(f64::from(x), f64::from(y), ch, ink);
            }
        }
    }
    for x in 0..WIDTH {
        let column = f64::from(x);
        for y in 15..HEIGHT {
            grid.put(column, f64::from(y), ' ', Ink::Dusk);
        }
        grid.put(
            column,
            15.0,
            if x % 4 == 0 { '-' } else { '~' },
            Ink::Orange,
        );
        grid.put(column, 19.0, '=', Ink::Dusk);
    }
    for i in 0..5 {
        grid.text(
            f64::from((i * 17 + 5) % WIDTH),
            16.0,
            "_/\\_",
            Ink::Dusk,
            false,
        );
    }
    let rider_x = -12.0 + t * 18.0;
    for i in 0..12 {
        let thrown = f64::from(i) * 0.5;
        let age = t - thrown;
        if age > 0.0 && age < 2.6 {
            let ink = if i % 2 == 1 { Ink::White } else { Ink::Pink };
            grid.text(
                -12.0 + thrown * 18.0 - age * 5.0,
                17.0 - age * 5.0 + age * age * 1.3,
                "[]",
                ink,
                false,
            );
        }
    }
    for (i, ch) in BANNER.chars().enumerate() {
        let wave = f64::from(js_round((t * 6.0 - i as f64 * 0.45).sin() * 0.6));
        grid.put(rider_x - 31.0 + i as f64, 13.0 + wave, ch, Ink::Yellow);
    }
    for i in 0..8 {
        let sag = if i > 5 { 1.0 } else { 0.0 };
        grid.put(rider_x - 9.0 + f64::from(i), 14.0 + sag, '-', Ink::Dusk);
    }
    grid.text(rider_x, 16.0, RIDER[0], Ink::White, false);
    grid.text(rider_x, 17.0, RIDER[1], Ink::White, false);
    let wheels = if (t * 8.0).floor() as i64 % 2 == 1 {
        "(*)/ (*)"
    } else {
        "(+)/ (+)"
    };
    grid.text(rider_x, 18.0, wheels, Ink::White, false);
    if t > 6.6 {
        let shown = progress(t, 6.6, 8.0);
        for (x, y, ch) in art_cells(&THE_END, 2) {
            if hash(f64::from(x * 3 + y)) < shown {
                grid.put(f64::from(x), f64::from(y), ch, Ink::Yellow);
            }
        }
        if t > 8.0 {
            grid.centered(8.0, "Saison 1", Ink::Orange, false);
        }
    }
}

/// « Lever de soleil »: the night fades star by star, the sun clears the
/// hills and the title comes down in its rays.
fn sunrise(grid: &mut Grid, t: f64) {
    let night = progress(t, 0.8, 4.0);
    for i in 0..45 {
        let index = f64::from(i);
        if hash(index + 2.0) > night {
            let ch = if (t * 4.0 + index).sin() > 0.6 {
                '*'
            } else {
                '.'
            };
            let ink = if t < 3.0 { Ink::White } else { Ink::Blue };
            grid.put(
                hash(index) * f64::from(WIDTH),
                hash(index + 5.0) * 13.0,
                ch,
                ink,
            );
        }
    }
    let sun_y = 21.0 - ease(progress(t, 0.4, 4.4)) * 9.0;
    for k in 0..16 {
        let angle = f64::from(k) / 16.0 * PI * 2.0 + t * 0.4;
        for radius in [5.5, 6.5] {
            let (ch, ink) = if radius < 6.0 {
                ('·', Ink::Yellow)
            } else {
                ('*', Ink::Orange)
            };
            grid.put(
                39.0 + angle.cos() * radius * 2.0,
                sun_y + angle.sin() * radius,
                ch,
                ink,
            );
        }
    }
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if ((f64::from(x) - 39.0) / 2.0).hypot(f64::from(y) - sun_y) < 3.6 {
                grid.put(f64::from(x), f64::from(y), '@', Ink::Yellow);
            }
        }
    }
    hills(grid);
    for x in 0..WIDTH {
        grid.put(
            f64::from(x),
            20.0,
            if x % 3 == 0 { ',' } else { '_' },
            Ink::Forest,
        );
    }
    for i in 0..3 {
        let index = f64::from(i);
        let x = (t * 7.0 + index * 9.0) % f64::from(WIDTH + 10) - 5.0;
        let y = 9.0 + index + f64::from(js_round((t * 4.0 + index).sin()));
        let wing = if (t * 6.0 + index).floor() as i64 % 2 == 1 {
            'v'
        } else {
            '^'
        };
        grid.put(x, y, wing, Ink::Dusk);
    }
    if t > 4.4 {
        let top = js_round(1.0 - 7.0 * (1.0 - ease(progress(t, 4.4, 5.8))));
        for (x, y, ch) in art_cells(&SAISON_2, top) {
            grid.put(f64::from(x), f64::from(y), ch, Ink::Yellow);
        }
    }
    if t > 6.0 {
        grid.centered(7.0, WAKING, Ink::Orange, true);
    }
}

/// A scene being played, one frame at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Showing {
    pub scene: Scene,
    frame: u16,
}

impl Showing {
    pub fn start(scene: Scene) -> Self {
        Self { scene, frame: 0 }
    }

    fn seconds(self) -> f64 {
        f64::from(self.frame) / FPS
    }

    /// Once the footer shows, a key closes the scene.
    fn is_complete(self) -> bool {
        self.seconds() >= self.scene.seconds() - FOOTER_LEAD
    }

    pub fn tick(self) -> Self {
        Self {
            frame: (self.frame + 1).min(self.scene.frames()),
            ..self
        }
    }

    /// `None` once the scene is over.
    pub fn press(self, code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') if self.is_complete() => None,
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') => Some(Self {
                frame: self.scene.frames(),
                ..self
            }),
            _ => Some(self),
        }
    }

    pub fn render(self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        self.scene.grid(self.seconds()).render(renderer)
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

    const SCENES: [Scene; 2] = [Scene::SeasonOneEnd, Scene::SeasonTwoOpening];

    fn played(scene: Scene, frames: u16) -> Showing {
        (0..frames).fold(Showing::start(scene), |showing, _| showing.tick())
    }

    fn shows_art(grid: &Grid, art: &[&str], top: i32) -> bool {
        art_cells(art, top)
            .into_iter()
            .all(|(x, y, ch)| grid.cells[(y * WIDTH + x) as usize].0 == ch)
    }

    fn rows(grid: &Grid) -> Vec<String> {
        (0..HEIGHT).map(|y| grid.row(y)).collect()
    }

    #[test]
    fn test_every_frame_stays_on_the_grid() {
        for scene in SCENES {
            for frame in 0..=scene.frames() {
                let grid = scene.grid(f64::from(frame) / FPS);
                assert_eq!(grid.cells.len(), (WIDTH * HEIGHT) as usize);
            }
        }
    }

    #[test]
    fn test_the_end_closes_on_its_title_and_season() {
        let grid = Scene::SeasonOneEnd.grid(9.0);
        assert!(shows_art(&grid, &THE_END, 2));
        let rows = rows(&grid);
        assert!(rows[8].contains("Saison 1"));
        assert!(rows[21].contains("[Entrée] continuer"));
    }

    #[test]
    fn test_the_end_starts_without_its_title() {
        let rows = rows(&Scene::SeasonOneEnd.grid(0.0));
        assert!(!rows.iter().any(|row| row.contains("Saison 1")));
        assert!(!rows[21].contains("[Entrée]"));
    }

    #[test]
    fn test_season_two_closes_on_its_title_and_the_waking_village() {
        let grid = Scene::SeasonTwoOpening.grid(8.0);
        assert!(shows_art(&grid, &SAISON_2, 1));
        let rows = rows(&grid);
        assert!(rows[7].contains("le village se réveille"));
        assert!(rows[21].contains("[Entrée] continuer"));
    }

    #[test]
    fn test_season_two_rises_from_a_starry_night() {
        let midway = rows(&Scene::SeasonTwoOpening.grid(4.0));
        assert!(!midway.iter().any(|row| row.contains("le village")));
        assert!(midway.iter().any(|row| row.contains('@')));
    }

    #[test]
    fn test_frames_render_on_small_and_large_terminals() {
        for (width, height) in [(78, 22), (20, 6), (0, 0), (200, 60)] {
            for scene in SCENES {
                for t in [0.0, scene.seconds() / 2.0, scene.seconds()] {
                    let grid = scene.grid(t);
                    let placed: Vec<_> = grid.placed(width, height).collect();
                    assert!(placed.iter().all(|&(x, y, _, _)| x < width && y < height));
                    if (width, height) == (78, 22) {
                        assert_eq!(
                            placed.len(),
                            grid.cells.iter().filter(|(ch, _)| *ch != ' ').count()
                        );
                    }
                }
            }
        }
        let grid = Scene::SeasonOneEnd.grid(9.0);
        let centred: Vec<_> = grid.placed(80, 24).collect();
        assert!(
            centred
                .iter()
                .any(|&(x, y, ch, _)| (x, y, ch) == (18, 3, '_'))
        );
    }

    #[test]
    fn test_a_key_skips_to_the_end_then_closes() {
        for scene in SCENES {
            let showing = Showing::start(scene);
            assert!(!showing.is_complete());
            let done = showing.press(KeyCode::Esc).unwrap();
            assert!(done.is_complete());
            assert_eq!(done.press(KeyCode::Char('x')), Some(done));
            assert_eq!(done.press(KeyCode::Enter), None);
        }
    }

    #[test]
    fn test_the_scene_waits_on_its_last_frame() {
        let done = played(Scene::SeasonOneEnd, 1000);
        assert_eq!(done.tick(), done);
        assert!(done.is_complete());
        assert!(!played(Scene::SeasonOneEnd, 8 * 30).is_complete());
        assert!(played(Scene::SeasonOneEnd, 9 * 30 - 8).is_complete());
    }
}
