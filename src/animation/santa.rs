use crate::animation::cloud_bank::CloudBank;
use crate::render::TerminalRenderer;
use crossterm::style::Color;
use std::io;

const SLEIGH: [&str; 5] = [
    r" *  .  *   __        _   __                    ",
    r"   .    *  | \__  `\O/ `--  {}     \}     {/   ",
    r"  *   .    \     \_(~)/_______/=_____/=_____/=*",
    r"     .  *   \=======/                          ",
    r"  .    *   ----`---`---    `` ``  ```` `` ``   ",
];
const LEGS: [&str; 2] = [r"//\\  >\/> || \>", r">\/>  //\\ \> ||"];
const LEGS_X: u16 = 27;
const LEG_ROW: u16 = 3;
const STRIDE_FRAMES: u32 = 6;
const WIDTH: u16 = 47;
const TRAIL_END: u16 = 10;
const SANTA: [(u16, u16, u16); 2] = [(1, 18, 4), (2, 19, 3)];
const REINS: [u16; 5] = [23, 24, 25, 32, 39];
const TEAM_STARTS: [u16; 5] = [WIDTH, 28, 23, LEGS_X, LEGS_X];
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
        let stride = LEGS[(self.frame / STRIDE_FRAMES) as usize % LEGS.len()];
        let legs = stride
            .chars()
            .enumerate()
            .map(|(offset, ch)| (LEG_ROW, LEGS_X + offset as u16, ch));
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
    let is_santa = SANTA.iter().any(|&(santa_row, start, width)| {
        row == santa_row && (start..start + width).contains(&col)
    });
    let is_team = col >= TEAM_STARTS[row as usize];
    if col < TRAIL_END {
        Color::Grey
    } else if is_santa || (ch == '*' && is_team) {
        Color::Red
    } else if row == 2 && REINS.contains(&col) {
        Color::White
    } else if is_team {
        FUR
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
    fn test_leg_frames_fit_under_the_reindeer() {
        let row: Vec<char> = SLEIGH[LEG_ROW as usize].chars().collect();
        let width = LEGS[0].chars().count();
        for stride in LEGS {
            assert_eq!(stride.chars().count(), width);
            let end = LEGS_X as usize + width;
            assert!(end <= WIDTH as usize);
            assert!(row[LEGS_X as usize..end].iter().all(|&ch| ch == ' '));
        }
    }

    #[test]
    fn test_reindeer_match_the_model() {
        let team = |row: usize, from: usize| -> String {
            SLEIGH[row]
                .chars()
                .skip(from)
                .collect::<String>()
                .trim_end()
                .to_string()
        };
        assert_eq!(team(1, 28), r"{}     \}     {/");
        assert_eq!(team(2, 23), "_______/=_____/=_____/=*");
        assert_eq!(LEGS[0], r"//\\  >\/> || \>");
        assert_eq!(team(4, 27), "`` ``  ```` `` ``");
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
        for _ in 0..STRIDE_FRAMES {
            sleigh.update(200);
        }
        assert_ne!(legs(&sleigh), before);
    }

    #[test]
    fn test_santa_and_noses_are_red() {
        assert_eq!(color(1, 20, 'O'), Color::Red);
        assert_eq!(color(2, 20, '~'), Color::Red);
        assert_eq!(color(2, 46, '*'), Color::Red);
        assert_eq!(color(0, 1, '*'), Color::Grey);
        assert_eq!(color(1, 28, '{'), FUR);
        assert_eq!(color(2, 31, '='), FUR);
        assert_eq!(color(3, 27, '/'), FUR);
        assert_eq!(color(2, 25, '_'), Color::White);
        assert_eq!(color(2, 26, '_'), FUR);
        assert_eq!(color(2, 32, '_'), Color::White);
        assert_eq!(color(2, 33, '_'), FUR);
        assert_eq!(color(2, 39, '_'), Color::White);
        assert_eq!(color(2, 43, '_'), FUR);
        assert_eq!(color(3, 13, '='), WOOD);
        assert_eq!(color(4, 11, '-'), WOOD);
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
