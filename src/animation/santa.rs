use crate::animation::cloud_bank::CloudBank;
use crate::render::TerminalRenderer;
use crossterm::style::Color;
use std::io;

const SLEIGH: [&str; 4] = [
    r" *  .  *   __      _                {}   \}   {/  ",
    r"   .    * |  \__ ('>  _____________/=___/=___/=*  ",
    r"  *   .   \     \(~)_/                            ",
    r"     .  *  \========/               ``   ``   ``  ",
];
const LEG_POSES: [&str; 3] = [r">\/>", "||", r"\>"];
const LEG_SLOTS: [u16; 3] = [36, 41, 46];
const LEG_ROW: u16 = 2;
const LEG_FRAMES: u32 = 6;
const WIDTH: u16 = 50;
const TRAIL_END: u16 = 10;
const SANTA: [(u16, u16); 3] = [(0, 19), (1, 17), (2, 17)];
const SANTA_WIDTH: u16 = 3;
const REINS: (u16, u16) = (22, 35);
const TEAM_START: u16 = 35;
const SPEED: f32 = 0.25;
const ALTITUDE: u16 = CloudBank::TOP + 1;
const FUR: Color = Color::Rgb {
    r: 200,
    g: 150,
    b: 100,
};
const WOOD: Color = Color::Rgb {
    r: 140,
    g: 70,
    b: 40,
};

#[derive(Default)]
pub struct Sleigh {
    x: Option<f32>,
    frame: u32,
}

impl Sleigh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn take_off(&mut self) {
        self.x = Some(-f32::from(WIDTH));
    }

    pub fn is_flying(&self) -> bool {
        self.x.is_some()
    }

    pub fn update(&mut self, term_width: u16) {
        self.frame = self.frame.wrapping_add(1);
        self.x = self
            .x
            .map(|x| x + SPEED)
            .filter(|&x| x < f32::from(term_width));
    }

    pub fn render(&self, renderer: &mut TerminalRenderer, horizon_y: u16) -> io::Result<()> {
        for (column, y, ch, color) in self.cells(horizon_y) {
            if let Ok(column) = u16::try_from(column) {
                renderer.render_char(column, y, ch, color)?;
            }
        }
        Ok(())
    }

    fn cells(&self, horizon_y: u16) -> Vec<(i32, u16, char, Color)> {
        let Some(x) = self.x else {
            return Vec::new();
        };
        let x = x as i32;
        let pose = (self.frame / LEG_FRAMES) as usize;
        let legs = LEG_SLOTS
            .iter()
            .enumerate()
            .flat_map(move |(index, &slot)| {
                let pose = LEG_POSES[(index + pose) % LEG_POSES.len()];
                pose.chars()
                    .enumerate()
                    .map(move |(offset, ch)| (LEG_ROW, slot + offset as u16, ch))
            });
        SLEIGH
            .iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(move |(col, ch)| (row as u16, col as u16, ch))
            })
            .chain(legs)
            .filter(|&(row, _, ch)| ch != ' ' && ALTITUDE + row < horizon_y)
            .map(|(row, col, ch)| (x + i32::from(col), ALTITUDE + row, ch, color(row, col, ch)))
            .collect()
    }
}

fn color(row: u16, col: u16, ch: char) -> Color {
    let is_santa = SANTA
        .iter()
        .any(|&(santa_row, start)| row == santa_row && (start..start + SANTA_WIDTH).contains(&col));
    if col < TRAIL_END {
        Color::Grey
    } else if is_santa || (ch == '*' && col >= TEAM_START) {
        Color::Red
    } else if col >= TEAM_START {
        FUR
    } else if row == 1 && (REINS.0..REINS.1).contains(&col) {
        Color::Grey
    } else {
        WOOD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sleigh_rows_are_as_wide_as_the_sleigh() {
        assert!(
            SLEIGH
                .iter()
                .all(|line| line.chars().count() == WIDTH as usize)
        );
    }

    #[test]
    fn test_legs_fit_under_each_reindeer() {
        let row: Vec<char> = SLEIGH[LEG_ROW as usize].chars().collect();
        for slot in LEG_SLOTS {
            for pose in LEG_POSES {
                let end = slot + pose.chars().count() as u16;
                assert!(end <= WIDTH);
                assert!(row[slot as usize..end as usize].iter().all(|&ch| ch == ' '));
            }
        }
    }

    #[test]
    fn test_legs_move_in_flight() {
        let mut sleigh = Sleigh::new();
        sleigh.take_off();
        let legs = |sleigh: &Sleigh| -> Vec<char> {
            sleigh
                .cells(40)
                .into_iter()
                .filter(|&(_, y, _, _)| y == ALTITUDE + LEG_ROW)
                .map(|(_, _, ch, _)| ch)
                .collect()
        };
        let before = legs(&sleigh);
        for _ in 0..LEG_FRAMES {
            sleigh.update(200);
        }
        assert_ne!(legs(&sleigh), before);
    }

    #[test]
    fn test_santa_and_noses_are_red() {
        assert_eq!(color(1, 18, '\''), Color::Red);
        assert_eq!(color(2, 18, '~'), Color::Red);
        assert_eq!(color(1, 47, '*'), Color::Red);
        assert_eq!(color(0, 1, '*'), Color::Grey);
        assert_eq!(color(0, 36, '{'), FUR);
    }

    #[test]
    fn test_short_sky_draws_only_the_rows_that_fit() {
        let mut sleigh = Sleigh::new();
        sleigh.take_off();
        sleigh.update(80);
        assert!(sleigh.cells(ALTITUDE).is_empty());
        let cells = sleigh.cells(ALTITUDE + 2);
        assert!(!cells.is_empty());
        assert!(cells.iter().all(|&(_, y, _, _)| y < ALTITUDE + 2));
    }

    #[test]
    fn test_sleigh_enters_from_the_left_edge() {
        let mut sleigh = Sleigh::new();
        sleigh.take_off();
        for _ in 0..60 {
            sleigh.update(80);
        }
        let cells = sleigh.cells(40);
        assert!(cells.iter().any(|&(column, _, _, _)| column < 0));
        assert!(cells.iter().any(|&(column, _, _, _)| column >= 0));
    }

    #[test]
    fn test_sleigh_crosses_the_sky_once() {
        let mut sleigh = Sleigh::new();
        assert!(!sleigh.is_flying());
        sleigh.take_off();
        let frames = (0..2000)
            .take_while(|_| {
                sleigh.update(80);
                sleigh.is_flying()
            })
            .count();
        assert_eq!(frames as f32, (80.0 + f32::from(WIDTH)) / SPEED - 1.0);
        sleigh.update(80);
        assert!(!sleigh.is_flying());
    }
}
