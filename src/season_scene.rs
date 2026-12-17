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

const DESIGN_WIDTH: i32 = 78;
const DESIGN_HEIGHT: i32 = 22;
const FPS: f64 = 30.0;
const FOOTER: &str = "  [Entrée] continuer  ";
const FOOTER_LEAD: f64 = 0.3;
const CROSSING: f64 = 17.0;
const STORY_CROSSING: f64 = 6.6;
const PACE: f64 = CROSSING / STORY_CROSSING;
const TITLE_DELAY: f64 = 0.3;
const TITLE_REVEAL: f64 = 1.4;
const SUBTITLE_PADDING: i32 = 2;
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
const SEASON_ONE: &str = "Saison 1";
const SEASON_ONE_LINE: &str = "  Saison 1  ";
const VILLAGE_WAKES: &str = "le village se réveille";

const LETTERING_ROWS: usize = 5;
const LETTERING: [(char, [&str; LETTERING_ROWS]); 13] = [
    ('S', [" ___ ", "/ __|", "\\__ \\", "|___/", "     "]),
    ('a', ["      ", " __ _ ", "/ _` |", "\\__,_|", "      "]),
    ('e', ["     ", " ___ ", "/ -_)", "\\___|", "     "]),
    ('é', ["   / ", " ___ ", "/ -_)", "\\___|", "     "]),
    ('g', ["      ", " __ _ ", "/ _` |", "\\__, |", "|___/ "]),
    ('i', [" _ ", "(_)", "| |", "|_|", "   "]),
    ('l', [" _ ", "| |", "| |", "|_|", "   "]),
    ('n', ["      ", " _ _  ", "| ' \\ ", "|_||_|", "      "]),
    ('o', ["     ", " ___ ", "/ _ \\", "\\___/", "     "]),
    ('r', ["     ", " _ _ ", "| '_|", "|_|  ", "     "]),
    ('s', ["    ", " ___", "(_-<", "/__/", "    "]),
    ('v', ["      ", "__ __ ", "\\ V / ", " \\_/  ", "      "]),
    ('1', [" _ ", "/ |", "| |", "|_|", "   "]),
];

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
            Scene::SeasonOneEnd => CROSSING + TITLE_DELAY + TITLE_REVEAL + 1.3,
            Scene::SeasonTwoOpening => 8.0,
        }
    }

    fn frames(self) -> u16 {
        (self.seconds() * FPS).ceil() as u16
    }

    /// The scene `t` seconds in, on a `width` × `height` screen.
    fn grid(self, width: u16, height: u16, t: f64) -> Grid {
        let mut grid = Grid::new(width, height);
        match self {
            Scene::SeasonOneEnd => sunset(&mut grid, t),
            Scene::SeasonTwoOpening => sunrise(&mut grid, t),
        }
        if t >= self.seconds() - FOOTER_LEAD {
            let last_row = f64::from(grid.height - 1);
            grid.centered(last_row, FOOTER, Ink::Dusk, true);
        }
        grid
    }
}

/// One frame of a scene, drawn off-screen. Scenes are laid out on a 78 × 22
/// design and stretched to the screen; glyphs keep their size.
struct Grid {
    width: i32,
    height: i32,
    cells: Vec<Cell>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    ch: char,
    ink: Ink,
    is_bold: bool,
}

const BLANK: Cell = Cell {
    ch: ' ',
    ink: Ink::Dusk,
    is_bold: false,
};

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

/// Height of the hills at design column `x`, in design rows.
fn ridge(x: f64) -> f64 {
    15.0 - (3.5 + 2.6 * (x / 7.3).sin() + 1.6 * (x / 2.9 + 1.0).sin())
}

impl Grid {
    fn new(width: u16, height: u16) -> Self {
        Self {
            width: i32::from(width),
            height: i32::from(height),
            cells: vec![BLANK; usize::from(width) * usize::from(height)],
        }
    }

    /// Screen columns per design column.
    fn wide(&self) -> f64 {
        f64::from(self.width) / f64::from(DESIGN_WIDTH)
    }

    /// Screen rows per design row.
    fn tall(&self) -> f64 {
        f64::from(self.height) / f64::from(DESIGN_HEIGHT)
    }

    /// Screen row of design row `y`.
    fn row_of(&self, y: f64) -> i32 {
        js_round(y * self.tall())
    }

    /// Design stars spread over the real area at the same density.
    fn star_count(&self, design: i32) -> i32 {
        js_round(
            f64::from(design * self.width * self.height) / f64::from(DESIGN_WIDTH * DESIGN_HEIGHT),
        )
    }

    fn put(&mut self, x: f64, y: f64, ch: char, ink: Ink) {
        self.set(
            js_round(x),
            js_round(y),
            Cell {
                ch,
                ink,
                is_bold: false,
            },
        );
    }

    fn set(&mut self, x: i32, y: i32, cell: Cell) {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            self.cells[(y * self.width + x) as usize] = cell;
        }
    }

    /// A subtitle in small lettering below `top`, bold on cleared cells so
    /// nothing shows through; one padded bold line when the lettering does
    /// not fit across the screen or above `floor`.
    fn subtitle(&mut self, top: i32, floor: i32, text: &str, line: &str, ink: Ink) {
        let rows = lettering(text);
        let width = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0) as i32;
        let height = rows.len() as i32;
        let (rows, width, height) =
            if width + 2 * SUBTITLE_PADDING <= self.width && top + height < floor {
                (rows, width, height)
            } else {
                (vec![line.to_string()], line.chars().count() as i32, 1)
            };
        let left = (self.width - width).div_euclid(2);
        let padding = i32::from(height > 1);
        for y in top - padding..top + height + padding {
            for x in left - SUBTITLE_PADDING..left + width + SUBTITLE_PADDING {
                self.set(x, y, BLANK);
            }
        }
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != ' ' {
                    self.set(
                        left + x as i32,
                        top + y as i32,
                        Cell {
                            ch,
                            ink,
                            is_bold: true,
                        },
                    );
                }
            }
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
        let x = (self.width - text.chars().count() as i32).div_euclid(2);
        self.text(f64::from(x), y, text, ink, solid);
    }

    /// Non-blank cells of `art` centred across the screen, top row at `top`,
    /// with their position inside the art.
    fn art_cells(&self, art: &[&str], top: i32) -> Vec<(i32, i32, i32, i32, char)> {
        let width = art.iter().map(|row| row.chars().count()).max().unwrap_or(0) as i32;
        let left = (self.width - width).div_euclid(2);
        art.iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.chars()
                    .enumerate()
                    .filter(|(_, ch)| *ch != ' ')
                    .map(move |(x, ch)| {
                        let (x, y) = (x as i32, y as i32);
                        (left + x, top + y, x, y, ch)
                    })
            })
            .collect()
    }

    #[cfg(test)]
    fn row(&self, y: i32) -> String {
        let start = (y * self.width) as usize;
        self.cells[start..start + self.width as usize]
            .iter()
            .map(|cell| cell.ch)
            .collect()
    }

    fn render(&self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        renderer.clear()?;
        for (index, cell) in self.cells.iter().enumerate() {
            if cell.ch != ' ' {
                let (x, y) = (
                    (index as i32 % self.width) as u16,
                    (index as i32 / self.width) as u16,
                );
                if cell.is_bold {
                    renderer.render_bold_char(x, y, cell.ch, cell.ink.color())?;
                } else {
                    renderer.render_char(x, y, cell.ch, cell.ink.color())?;
                }
            }
        }
        Ok(())
    }
}

fn hills(grid: &mut Grid) {
    let step = f64::from(DESIGN_WIDTH) / f64::from(grid.width.max(1));
    let height_of = |grid: &Grid, x: i32| js_round(ridge(f64::from(x) * step) * grid.tall());
    for x in 0..grid.width {
        let y = height_of(grid, x);
        let slope = height_of(grid, x + 1) - y;
        let ch = match slope {
            s if s < 0 => '/',
            s if s > 0 => '\\',
            _ => '_',
        };
        grid.put(f64::from(x), f64::from(y), ch, Ink::Dusk);
        for below in y + 1..grid.height {
            grid.put(f64::from(x), f64::from(below), ' ', Ink::Dusk);
        }
    }
}

fn sun(grid: &mut Grid, center_x: f64, center_y: f64, paint: impl Fn(f64) -> Option<(char, Ink)>) {
    for y in 0..grid.height {
        for x in 0..grid.width {
            let distance = ((f64::from(x) - center_x) / 2.0).hypot(f64::from(y) - center_y);
            if let Some((ch, ink)) = paint(distance) {
                grid.put(f64::from(x), f64::from(y), ch, ink);
            }
        }
    }
}

/// « Gaston s'en va au couchant »: the Facteur rides across the setting sun
/// towing a banner, the season's Lettres flying off behind him.
fn sunset(grid: &mut Grid, t: f64) {
    let (wide, tall) = (grid.wide(), grid.tall());
    let story = t / PACE;
    let crossed = f64::from(grid.width) + 44.0;
    let rider_at = |story: f64| -12.0 + story / STORY_CROSSING * crossed;
    for i in 0..grid.star_count(30) {
        let x = (hash(f64::from(i)) * f64::from(grid.width)).floor();
        let y = (hash(f64::from(i + 9)) * 8.0 * tall).floor();
        let ink = if y < 4.0 * tall {
            Ink::Mauve
        } else {
            Ink::Pink
        };
        grid.put(x, y, '.', ink);
    }
    sun(grid, 58.0 * wide, (7.0 + story * 1.2) * tall, |distance| {
        if distance < 3.0 * tall {
            Some(('@', Ink::Yellow))
        } else if distance < 4.2 * tall {
            Some(('o', Ink::Orange))
        } else {
            None
        }
    });
    let horizon = grid.row_of(15.0);
    let road = grid.row_of(19.0);
    for x in 0..grid.width {
        let column = f64::from(x);
        for y in horizon..grid.height {
            grid.put(column, f64::from(y), ' ', Ink::Dusk);
        }
        grid.put(
            column,
            f64::from(horizon),
            if x % 4 == 0 { '-' } else { '~' },
            Ink::Orange,
        );
        grid.put(column, f64::from(road), '=', Ink::Dusk);
    }
    for i in 0..5 {
        grid.text(
            f64::from((i * 17 + 5) % DESIGN_WIDTH) * wide,
            f64::from(horizon + 1),
            "_/\\_",
            Ink::Dusk,
            false,
        );
    }
    let rider_top = road - 3;
    let rider_x = rider_at(story);
    for i in 0..12 {
        let thrown = f64::from(i) * 0.5;
        let age = story - thrown;
        if age > 0.0 && age < 2.6 {
            let ink = if i % 2 == 1 { Ink::White } else { Ink::Pink };
            grid.text(
                rider_at(thrown) - age * 5.0 * wide,
                f64::from(rider_top + 1) - age * 5.0 * tall + age * age * 1.3 * tall,
                "[]",
                ink,
                false,
            );
        }
    }
    for (i, ch) in BANNER.chars().enumerate() {
        let wave = js_round((story * 6.0 - i as f64 * 0.45).sin() * 0.6);
        grid.put(
            rider_x - 31.0 + i as f64,
            f64::from(rider_top - 3 + wave),
            ch,
            Ink::Yellow,
        );
    }
    for i in 0..8 {
        let sag = if i > 5 { 1 } else { 0 };
        grid.put(
            rider_x - 9.0 + f64::from(i),
            f64::from(rider_top - 2 + sag),
            '-',
            Ink::Dusk,
        );
    }
    grid.text(rider_x, f64::from(rider_top), RIDER[0], Ink::White, false);
    grid.text(
        rider_x,
        f64::from(rider_top + 1),
        RIDER[1],
        Ink::White,
        false,
    );
    let wheels = if (story * 8.0).floor() as i64 % 2 == 1 {
        "(*)/ (*)"
    } else {
        "(+)/ (+)"
    };
    grid.text(rider_x, f64::from(rider_top + 2), wheels, Ink::White, false);
    let title_from = CROSSING + TITLE_DELAY;
    if t > title_from {
        let shown = progress(t, title_from, title_from + TITLE_REVEAL);
        let top = grid.row_of(2.0);
        for (x, y, art_x, art_y, ch) in grid.art_cells(&THE_END, top) {
            if hash(f64::from((art_x + 16) * 3 + art_y + 2)) < shown {
                grid.put(f64::from(x), f64::from(y), ch, Ink::Yellow);
            }
        }
        if t > title_from + TITLE_REVEAL {
            grid.subtitle(top + 6, horizon, SEASON_ONE, SEASON_ONE_LINE, Ink::Orange);
        }
    }
}

/// « Lever de soleil »: the night fades star by star, the sun clears the
/// hills and the title comes down in its rays.
fn sunrise(grid: &mut Grid, t: f64) {
    let (wide, tall) = (grid.wide(), grid.tall());
    let night = progress(t, 0.8, 4.0);
    for i in 0..grid.star_count(45) {
        let index = f64::from(i);
        if hash(index + 2.0) > night {
            let ch = if (t * 4.0 + index).sin() > 0.6 {
                '*'
            } else {
                '.'
            };
            let ink = if t < 3.0 { Ink::White } else { Ink::Blue };
            grid.put(
                hash(index) * f64::from(grid.width),
                hash(index + 5.0) * 13.0 * tall,
                ch,
                ink,
            );
        }
    }
    let center_x = f64::from(grid.width) / 2.0;
    let sun_y = (21.0 - ease(progress(t, 0.4, 4.4)) * 9.0) * tall;
    for k in 0..16 {
        let angle = f64::from(k) / 16.0 * PI * 2.0 + t * 0.4;
        for radius in [5.5, 6.5] {
            let (ch, ink) = if radius < 6.0 {
                ('·', Ink::Yellow)
            } else {
                ('*', Ink::Orange)
            };
            grid.put(
                center_x + angle.cos() * radius * 2.0 * tall,
                sun_y + angle.sin() * radius * tall,
                ch,
                ink,
            );
        }
    }
    sun(grid, center_x, sun_y, |distance| {
        (distance < 3.6 * tall).then_some(('@', Ink::Yellow))
    });
    hills(grid);
    let grass = grid.row_of(20.0);
    for x in 0..grid.width {
        grid.put(
            f64::from(x),
            f64::from(grass),
            if x % 3 == 0 { ',' } else { '_' },
            Ink::Forest,
        );
    }
    for i in 0..3 {
        let index = f64::from(i);
        let x = (t * 7.0 * wide + index * 9.0 * wide) % f64::from(grid.width + 10) - 5.0;
        let y = 9.0 * tall + index + f64::from(js_round((t * 4.0 + index).sin()));
        let wing = if (t * 6.0 + index).floor() as i64 % 2 == 1 {
            'v'
        } else {
            '^'
        };
        grid.put(x, y, wing, Ink::Dusk);
    }
    let title_top = grid.row_of(1.0);
    if t > 4.4 {
        let top = js_round(1.0 * tall - 7.0 * (1.0 - ease(progress(t, 4.4, 5.8))));
        for (x, y, _, _, ch) in grid.art_cells(&SAISON_2, top) {
            grid.put(f64::from(x), f64::from(y), ch, Ink::Yellow);
        }
    }
    if t > 6.0 {
        let grass = grid.row_of(20.0);
        grid.subtitle(title_top + 6, grass, VILLAGE_WAKES, WAKING, Ink::Orange);
    }
}

/// `text` in small lettering, one string per row.
fn lettering(text: &str) -> Vec<String> {
    let mut rows = vec![String::new(); LETTERING_ROWS];
    for ch in text.chars() {
        match LETTERING.iter().find(|(known, _)| *known == ch) {
            Some((_, glyph)) => {
                for (row, part) in rows.iter_mut().zip(glyph) {
                    row.push_str(part);
                }
            }
            None => rows.iter_mut().for_each(|row| row.push_str("  ")),
        }
    }
    while rows.last().is_some_and(|row| row.trim().is_empty()) {
        rows.pop();
    }
    rows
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

    /// Drawn for the screen's current size, so a resize applies at once.
    pub fn render(self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        let (width, height) = renderer.get_size();
        self.scene
            .grid(width, height, self.seconds())
            .render(renderer)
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
    const SIZES: [(u16, u16); 6] = [(78, 22), (200, 60), (120, 30), (20, 6), (1, 1), (0, 0)];

    fn played(scene: Scene, frames: u16) -> Showing {
        (0..frames).fold(Showing::start(scene), |showing, _| showing.tick())
    }

    fn shows_art(grid: &Grid, art: &[&str], top: i32) -> bool {
        grid.art_cells(art, top)
            .into_iter()
            .all(|(x, y, _, _, ch)| grid.cells[(y * grid.width + x) as usize].ch == ch)
    }

    fn rows(grid: &Grid) -> Vec<String> {
        (0..grid.height).map(|y| grid.row(y)).collect()
    }

    fn rider_row(width: u16, t: f64) -> String {
        let grid = Scene::SeasonOneEnd.grid(width, 22, t);
        grid.row(grid.row_of(19.0) - 2)
    }

    /// Big subtitle rows `top..` if every cell of its padded box is either a
    /// bold lettering cell or cleared.
    fn shows_subtitle(grid: &Grid, text: &str, top: i32) -> bool {
        let rows = lettering(text);
        let width = rows.iter().map(|row| row.chars().count()).max().unwrap() as i32;
        let left = (grid.width - width).div_euclid(2);
        let drawn = rows.iter().enumerate().all(|(y, row)| {
            row.chars().enumerate().all(|(x, ch)| {
                let cell = grid.cells[((top + y as i32) * grid.width + left + x as i32) as usize];
                if ch == ' ' {
                    cell == BLANK
                } else {
                    cell.ch == ch && cell.is_bold
                }
            })
        });
        let cleared = (left - SUBTITLE_PADDING..left + width + SUBTITLE_PADDING).all(|x| {
            [top - 1, top + rows.len() as i32]
                .iter()
                .all(|&y| grid.cells[(y * grid.width + x) as usize] == BLANK)
        });
        drawn && cleared
    }

    fn bold_line(grid: &Grid, y: i32, line: &str) -> bool {
        let left = (grid.width - line.chars().count() as i32).div_euclid(2);
        line.chars().enumerate().all(|(x, ch)| {
            let cell = grid.cells[(y * grid.width + left + x as i32) as usize];
            if ch == ' ' {
                cell == BLANK
            } else {
                cell.ch == ch && cell.is_bold
            }
        })
    }

    #[test]
    fn test_every_frame_fills_the_screen_at_any_size() {
        for (width, height) in SIZES {
            for scene in SCENES {
                for frame in (0..=scene.frames()).step_by(7) {
                    let grid = scene.grid(width, height, f64::from(frame) / FPS);
                    assert_eq!(grid.cells.len(), usize::from(width) * usize::from(height));
                }
            }
        }
    }

    #[test]
    fn test_ground_spans_the_whole_width_of_a_large_screen() {
        let sunset = Scene::SeasonOneEnd.grid(200, 60, 1.0);
        let road = sunset.row_of(19.0);
        assert!(sunset.row(road).chars().all(|ch| ch == '='));
        let horizon = sunset.row(sunset.row_of(15.0));
        assert!(horizon.chars().all(|ch| ch == '~' || ch == '-'));

        let sunrise = Scene::SeasonTwoOpening.grid(200, 60, 1.0);
        let grass = sunrise.row(sunrise.row_of(20.0));
        assert!(grass.chars().all(|ch| ch == '_' || ch == ','));
        assert_eq!(grass.chars().count(), 200);
    }

    #[test]
    fn test_the_facteur_takes_seventeen_seconds_to_cross_any_width() {
        for width in [78, 200] {
            assert!(!rider_row(width, 0.0).contains('<'));
            assert!(rider_row(width, 1.5).contains('<'));
            assert!(rider_row(width, 8.5).contains('<'));
            assert!(rider_row(width, 11.0).contains('<'));
            assert!(!rider_row(width, 16.9).contains('<'));
            let banner_row = |t| {
                let grid = Scene::SeasonOneEnd.grid(width, 22, t);
                (grid.row_of(19.0) - 7..grid.row_of(19.0) - 4).any(|y| grid.row(y).contains('<'))
            };
            assert!(banner_row(16.0));
            assert!(!banner_row(17.0));
        }
        assert_eq!(Scene::SeasonOneEnd.seconds(), 20.0);
    }

    #[test]
    fn test_the_end_waits_for_the_facteur_to_leave() {
        for width in [78, 200] {
            for tenth in 0..=173 {
                let grid = Scene::SeasonOneEnd.grid(width, 22, f64::from(tenth) / 10.0);
                assert!(!rows(&grid).iter().any(|row| row.contains("|_   _|")));
            }
            let grid = Scene::SeasonOneEnd.grid(width, 22, 18.7);
            assert!(shows_art(&grid, &THE_END, grid.row_of(2.0)));
        }
    }

    #[test]
    fn test_the_end_closes_on_its_title_and_big_bold_season() {
        for (width, height) in [(78, 22), (200, 60)] {
            let grid = Scene::SeasonOneEnd.grid(width, height, 20.0);
            let top = grid.row_of(2.0);
            assert!(shows_art(&grid, &THE_END, top));
            assert!(shows_subtitle(&grid, SEASON_ONE, top + 6));
            let rows = rows(&grid);
            assert!(rows[rows.len() - 1].contains("[Entrée] continuer"));
        }
    }

    #[test]
    fn test_season_one_turns_into_a_bold_line_when_too_small() {
        let grid = Scene::SeasonOneEnd.grid(40, 10, 20.0);
        let top = grid.row_of(2.0);
        assert!(bold_line(&grid, top + 6, SEASON_ONE_LINE));
    }

    #[test]
    fn test_the_end_starts_without_its_title() {
        let rows = rows(&Scene::SeasonOneEnd.grid(78, 22, 0.0));
        assert!(!rows.iter().any(|row| row.contains("Saison 1")));
        assert!(!rows[21].contains("[Entrée]"));
    }

    #[test]
    fn test_season_two_closes_on_its_title_and_the_waking_village() {
        for (width, height) in [(78, 22), (200, 60)] {
            let grid = Scene::SeasonTwoOpening.grid(width, height, 8.0);
            let top = grid.row_of(1.0);
            assert!(shows_art(&grid, &SAISON_2, top));
            let rows = rows(&grid);
            assert!(rows[rows.len() - 1].contains("[Entrée] continuer"));
        }
        let wide = Scene::SeasonTwoOpening.grid(200, 60, 8.0);
        assert!(shows_subtitle(&wide, VILLAGE_WAKES, wide.row_of(1.0) + 6));
        let narrow = Scene::SeasonTwoOpening.grid(78, 22, 8.0);
        assert!(bold_line(&narrow, 7, WAKING));
        assert!(narrow.row(7).contains("le village se réveille"));
    }

    #[test]
    fn test_no_star_or_ray_passes_under_the_waking_line() {
        for tenth in 61..=80 {
            let grid = Scene::SeasonTwoOpening.grid(78, 22, f64::from(tenth) / 10.0);
            assert!(bold_line(&grid, 7, WAKING));
        }
    }

    #[test]
    fn test_season_two_rises_from_a_starry_night() {
        let midway = rows(&Scene::SeasonTwoOpening.grid(78, 22, 4.0));
        assert!(!midway.iter().any(|row| row.contains("le village")));
        assert!(midway.iter().any(|row| row.contains('@')));
    }

    #[test]
    fn test_stars_keep_their_density_on_a_larger_screen() {
        let grid = Grid::new(156, 44);
        assert_eq!(grid.star_count(30), 120);
        assert_eq!(Grid::new(78, 22).star_count(45), 45);
        assert_eq!(Grid::new(0, 0).star_count(45), 0);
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
        assert!(!played(Scene::SeasonOneEnd, 19 * 30).is_complete());
        assert!(played(Scene::SeasonOneEnd, 20 * 30 - 8).is_complete());
    }
}
