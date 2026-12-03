use crate::render::TerminalRenderer;
use crossterm::style::Color;
use std::io;

const BANNER_ROW: u16 = 0;
const BIG_BANNER_MARGIN: u16 = 2;
const BIG_BANNER_COLOR: Color = Color::Yellow;
const LETTER_GAP: &str = " ";
const WORD_GAP: &str = "   ";
const GLYPH_ROWS: usize = 4;

type Glyph = [&'static str; GLYPH_ROWS];

const B: Glyph = ["    ", "█▀▀▄", "█▀▀▄", "█▄▄▀"];
const O: Glyph = ["    ", "▄▀▀▄", "█  █", "▀▄▄▀"];
const N: Glyph = ["    ", "█▄ █", "█ ▀█", "█  █"];
const E: Glyph = ["    ", "█▀▀▀", "█▀▀ ", "█▄▄▄"];
const A: Glyph = ["    ", "▄▀▀▄", "█▄▄█", "█  █"];
const E_ACUTE: Glyph = [" ▄▀ ", "█▀▀▀", "█▀▀ ", "█▄▄▄"];
const BIG_WORDS: [&[Glyph]; 2] = [&[B, O, N, N, E], &[A, N, N, E_ACUTE, E]];
const COLOR_STEP_FRAMES: u32 = 6;
const PALETTE: [Color; 6] = [
    Color::Red,
    Color::Yellow,
    Color::Green,
    Color::Cyan,
    Color::Magenta,
    Color::White,
];

pub struct NewYearBanner {
    frame: u32,
    big_rows: Vec<String>,
}

impl NewYearBanner {
    pub fn new() -> Self {
        Self {
            frame: 0,
            big_rows: big_rows(),
        }
    }

    pub fn update(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    pub fn render(
        &self,
        renderer: &mut TerminalRenderer,
        terminal_width: u16,
        year: i32,
    ) -> io::Result<()> {
        let text = format!("*  Bonne année {year}  *");
        let length = text.chars().count() as u16;
        let x = terminal_width.saturating_sub(length) / 2;
        let shift = (self.frame / COLOR_STEP_FRAMES) as usize;

        for (i, ch) in text.chars().enumerate() {
            if ch != ' ' {
                let color = PALETTE[(i + shift) % PALETTE.len()];
                renderer.render_char(x + i as u16, BANNER_ROW, ch, color)?;
            }
        }
        Ok(())
    }

    pub fn render_big(
        &self,
        renderer: &mut TerminalRenderer,
        terminal_width: u16,
        horizon_y: u16,
    ) -> io::Result<()> {
        let Some((x, y)) = self.big_origin(terminal_width, horizon_y) else {
            return Ok(());
        };

        for (row, line) in self.big_rows.iter().enumerate() {
            for (column, ch) in line.chars().enumerate() {
                if ch != ' ' {
                    renderer.render_char(
                        x + column as u16,
                        y + row as u16,
                        ch,
                        BIG_BANNER_COLOR,
                    )?;
                }
            }
        }
        Ok(())
    }

    fn big_origin(&self, terminal_width: u16, horizon_y: u16) -> Option<(u16, u16)> {
        let width = self.big_rows.first()?.chars().count() as u16;
        let height = self.big_rows.len() as u16;
        let fits = width + 2 * BIG_BANNER_MARGIN <= terminal_width
            && height + 2 * BIG_BANNER_MARGIN <= horizon_y;

        fits.then(|| ((terminal_width - width) / 2, (horizon_y - height) / 2))
    }
}

fn big_rows() -> Vec<String> {
    (0..GLYPH_ROWS)
        .map(|row| {
            BIG_WORDS
                .iter()
                .map(|word| {
                    word.iter()
                        .map(|glyph| glyph[row])
                        .collect::<Vec<_>>()
                        .join(LETTER_GAP)
                })
                .collect::<Vec<_>>()
                .join(WORD_GAP)
        })
        .collect()
}

impl Default for NewYearBanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_big_banner_rows_share_one_width() {
        let rows = big_rows();
        let width = rows[0].chars().count();

        assert_eq!(rows.len(), GLYPH_ROWS);
        assert!(rows.iter().all(|row| row.chars().count() == width));
    }

    #[test]
    fn test_big_banner_shows_the_accent_over_the_e() {
        let rows = big_rows();
        let accent = rows[0].trim();

        assert!(!accent.is_empty());
        let column = rows[0].chars().position(|ch| ch != ' ');
        assert_eq!(rows[1].chars().nth(column.unwrap_or_default()), Some('▀'));
    }

    #[test]
    fn test_big_banner_sits_centred_in_the_sky() {
        let banner = NewYearBanner::new();
        let width = banner.big_rows[0].chars().count() as u16;

        let (x, y) = banner.big_origin(80, 13).unwrap();

        assert_eq!(x, (80 - width) / 2);
        assert_eq!(y, (13 - GLYPH_ROWS as u16) / 2);
        assert!(x + width <= 80);
        assert!(y + GLYPH_ROWS as u16 <= 13);
    }

    #[test]
    fn test_big_banner_hides_when_the_sky_is_too_small() {
        let banner = NewYearBanner::new();

        assert!(banner.big_origin(40, 13).is_none());
        assert!(banner.big_origin(80, 6).is_none());
        assert!(banner.big_origin(0, 0).is_none());
    }
}
