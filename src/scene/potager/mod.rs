mod plant;

use crate::animation::garden::scatter;
use crate::animation::lore::Unlocks;
use crate::holiday::Holiday;
use crate::potager::{BED_COUNT, Bed, COLUMNS};
use crate::real_time;
use crate::render::TerminalRenderer;
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use std::io;

/// Back row smallest, front row full size: the beds recede, seen from above
/// at an angle.
const DEPTH: [f32; 3] = [0.7, 0.85, 1.0];
const MIN_BED_HEIGHT: u16 = 3;
const MAX_BED_HEIGHT: u16 = 7;
const MIN_BED_WIDTH: u16 = 7;
const MAX_BED_WIDTH: u16 = 26;
const ROW_GAP: u16 = 1;
const COLUMN_GAP: f32 = 4.0;
const SHARE_OF_WIDTH: f32 = 0.6;
const BORDER_MARGIN: u16 = 2;
const GRASS_DENSITY: f32 = 0.12;
const GRASS: [char; 4] = [',', '\'', '"', '.'];
const MULCH: [char; 4] = ['%', '#', ';', ','];
const SCARECROW: [&str; 4] = [" ,^, ", " (o) ", "<-|->", "  |  "];
const PINWHEEL_STEP_MILLIS: i64 = 200;
const PINWHEEL_BLADES: [char; 2] = ['x', '+'];
const PINWHEEL_COLORS: [Color; 3] = [
    Color::Rgb {
        r: 220,
        g: 60,
        b: 60,
    },
    Color::Rgb {
        r: 240,
        g: 200,
        b: 40,
    },
    Color::Rgb {
        r: 60,
        g: 190,
        b: 220,
    },
];

const GRASS_GREEN: Color = Color::Rgb {
    r: 70,
    g: 150,
    b: 60,
};
const SOIL: Color = Color::Rgb {
    r: 140,
    g: 95,
    b: 55,
};
const WOOD: Color = Color::Rgb {
    r: 170,
    g: 120,
    b: 70,
};
const STRAW: Color = Color::Rgb {
    r: 200,
    g: 170,
    b: 100,
};
const LAVENDER: Color = Color::Rgb {
    r: 175,
    g: 130,
    b: 225,
};
const LEAF: Color = Color::Rgb {
    r: 90,
    g: 140,
    b: 90,
};
const WET_SOIL: Color = Color::Rgb {
    r: 95,
    g: 65,
    b: 45,
};
const SELECTED: Color = Color::Rgb {
    r: 250,
    g: 220,
    b: 90,
};
const PLANT_SPACING: u16 = 3;

/// Where a Carré sits on screen, border planks included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BedFrame {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl BedFrame {
    fn right(self) -> u16 {
        self.x + self.width
    }

    fn bottom(self) -> u16 {
        self.y + self.height
    }
}

struct Paint {
    x: u16,
    y: u16,
    ch: char,
    color: Color,
}

/// The 9 Carrés, 3 × 3, back row first. Each row is centred and narrower
/// than the one in front of it; the grid sits in the middle of the screen,
/// below the Barre du haut and above the Barre du bas.
pub fn bed_frames(width: u16, height: u16) -> [BedFrame; BED_COUNT] {
    let top = (height / 4).max(5) + 1;
    let bottom = height.saturating_sub(3);
    let room = bottom.saturating_sub(top);
    let depth: f32 = DEPTH.iter().sum();
    let gaps = ROW_GAP * (DEPTH.len() as u16 - 1);
    let front_height = (room.saturating_sub(gaps) as f32 / depth) as u16;
    let front_height = front_height.clamp(MIN_BED_HEIGHT, MAX_BED_HEIGHT);
    let front_width = ((width as f32 * SHARE_OF_WIDTH - 2.0 * COLUMN_GAP) / COLUMNS as f32) as u16;
    let front_width = front_width.clamp(MIN_BED_WIDTH, MAX_BED_WIDTH);

    let heights = DEPTH.map(|scale| scaled(front_height, scale).max(MIN_BED_HEIGHT));
    let grid_height = heights.iter().sum::<u16>() + gaps;
    let mut y = top + room.saturating_sub(grid_height) / 2;

    let mut frames = [BedFrame {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    }; BED_COUNT];
    for (row, (scale, bed_height)) in DEPTH.into_iter().zip(heights).enumerate() {
        let bed_width = scaled(front_width, scale).max(MIN_BED_WIDTH);
        let gap = (COLUMN_GAP * scale).round() as u16;
        let row_width = bed_width * COLUMNS as u16 + gap * (COLUMNS as u16 - 1);
        let left = width.saturating_sub(row_width) / 2;
        for column in 0..COLUMNS {
            frames[row * COLUMNS + column] = BedFrame {
                x: left + column as u16 * (bed_width + gap),
                y,
                width: bed_width,
                height: bed_height,
            };
        }
        y += bed_height + ROW_GAP;
    }
    frames
}

fn scaled(size: u16, scale: f32) -> u16 {
    (size as f32 * scale).round() as u16
}

/// Night darkens the ground: every colour at half its daylight.
fn lit(color: Color, is_day: bool) -> Color {
    match color {
        Color::Rgb { r, g, b } if !is_day => Color::Rgb {
            r: r / 2,
            g: g / 2,
            b: b / 2,
        },
        _ => color,
    }
}

fn grass(width: u16, height: u16, paints: &mut Vec<Paint>) {
    for y in 0..height {
        for x in 0..width {
            let seed = u32::from(y).wrapping_mul(7919);
            if scatter(x, seed) < GRASS_DENSITY {
                let blade = GRASS[(scatter(x, seed + 3) * GRASS.len() as f32) as usize];
                paints.push(Paint {
                    x,
                    y,
                    ch: blade,
                    color: GRASS_GREEN,
                });
            }
        }
    }
}

fn bed(frame: BedFrame, bed: Bed, is_winter: bool, is_selected: bool, paints: &mut Vec<Paint>) {
    let last_row = frame.height - 1;
    let last_column = frame.width - 1;
    let wood = if is_selected { SELECTED } else { WOOD };
    let plant = bed.plant();
    let soil = if plant.is_some_and(|plant| plant.is_watered) {
        WET_SOIL
    } else {
        SOIL
    };
    for row in 0..frame.height {
        for column in 0..frame.width {
            let (x, y) = (frame.x + column, frame.y + row);
            let is_plank = row == 0 || row == last_row || column == 0 || column == last_column;
            let is_furrow = row % 2 == 1;
            let (ch, color) = if is_plank {
                (plank(row, column, last_row, last_column), wood)
            } else if is_winter {
                let pick = scatter(x, u32::from(y).wrapping_mul(31));
                (MULCH[(pick * MULCH.len() as f32) as usize], STRAW)
            } else if let Some(plant) = plant
                && is_furrow
                && column % PLANT_SPACING == 1
            {
                plant::looks(plant)
            } else if is_furrow {
                ('~', soil)
            } else {
                ('.', soil)
            };
            paints.push(Paint { x, y, ch, color });
        }
    }
}

fn plank(row: u16, column: u16, last_row: u16, last_column: u16) -> char {
    let is_corner = column == 0 || column == last_column;
    match (row, is_corner) {
        (0, true) => '.',
        (_, true) if row == last_row => '\'',
        (_, true) => '|',
        _ => '-',
    }
}

/// Barrier or lavender hedge around the grid, its sides leaning with the
/// beds.
fn border(frames: &[BedFrame; BED_COUNT], is_hedge: bool, paints: &mut Vec<Paint>) {
    let back = frames[0];
    let back_right = frames[COLUMNS - 1].right();
    let front = frames[BED_COUNT - COLUMNS];
    let front_right = frames[BED_COUNT - 1].right();
    let top = back.y.saturating_sub(1);
    let bottom = front.bottom();
    let rows = (bottom - top).max(1) as f32;
    let edge = |from: u16, to: u16, y: u16| {
        let along = (y - top) as f32 / rows;
        (from as f32 + (to as f32 - from as f32) * along).round() as u16
    };
    let left = |y| edge(back.x, front.x, y).saturating_sub(BORDER_MARGIN);
    let right = |y| edge(back_right, front_right, y) + BORDER_MARGIN - 1;

    let mut put = |x: u16, y: u16, line: char, post: char| {
        let (ch, color) = if is_hedge {
            if scatter(x, u32::from(y).wrapping_mul(13)) < 0.3 {
                ('*', LEAF)
            } else {
                ('%', LAVENDER)
            }
        } else if x % 3 == 0 {
            (post, WOOD)
        } else {
            (line, WOOD)
        };
        paints.push(Paint { x, y, ch, color });
    };
    for y in [top, bottom] {
        for x in left(y)..=right(y) {
            put(x, y, '-', '+');
        }
    }
    for y in top + 1..bottom {
        put(left(y), y, '/', '/');
        put(right(y), y, '\\', '\\');
    }
}

fn scarecrow(frames: &[BedFrame; BED_COUNT], width: u16, paints: &mut Vec<Paint>) {
    let middle = frames[2 * COLUMNS - 1];
    let x = middle.right() + 2 * BORDER_MARGIN + 1;
    if x + SCARECROW[2].len() as u16 >= width {
        return;
    }
    for (row, line) in SCARECROW.iter().enumerate() {
        for (column, ch) in line.chars().enumerate() {
            if ch != ' ' {
                paints.push(Paint {
                    x: x + column as u16,
                    y: middle.y.saturating_sub(1) + row as u16,
                    ch,
                    color: STRAW,
                });
            }
        }
    }
}

fn pinwheels(frames: &[BedFrame; BED_COUNT], spin: usize, paints: &mut Vec<Paint>) {
    for row in 0..DEPTH.len() {
        let left_bed = frames[row * COLUMNS + row % 2];
        let next_bed = frames[row * COLUMNS + row % 2 + 1];
        let x = left_bed.right() + (next_bed.x - left_bed.right()) / 2;
        let blade = PINWHEEL_BLADES[(spin + row) % PINWHEEL_BLADES.len()];
        paints.push(Paint {
            x,
            y: left_bed.y,
            ch: blade,
            color: PINWHEEL_COLORS[row % PINWHEEL_COLORS.len()],
        });
        paints.push(Paint {
            x,
            y: left_bed.y + 1,
            ch: '|',
            color: WOOD,
        });
    }
}

/// What the Carrés hold and which one the arrows selected.
#[derive(Clone, Copy)]
pub struct Beds<'a> {
    pub beds: &'a [Bed; BED_COUNT],
    pub selected: usize,
}

fn paints(
    width: u16,
    height: u16,
    unlocks: &Unlocks,
    beds: Beds,
    is_winter: bool,
    spin: usize,
) -> Vec<Paint> {
    let mut paints = Vec::new();
    grass(width, height, &mut paints);
    let frames = bed_frames(width, height);
    for (index, (frame, state)) in frames.into_iter().zip(beds.beds).enumerate() {
        bed(
            frame,
            *state,
            is_winter,
            index == beds.selected,
            &mut paints,
        );
    }
    if unlocks.potager_fence {
        border(&frames, unlocks.choices.lavender_hedge, &mut paints);
    }
    if unlocks.scarecrow {
        if unlocks.choices.pinwheels {
            pinwheels(&frames, spin, &mut paints);
        } else {
            scarecrow(&frames, width, &mut paints);
        }
    }
    paints
}

/// The Potager, seen from above: no sky, the weather falls over it from the
/// foreground layer.
pub fn render(
    renderer: &mut TerminalRenderer,
    unlocks: &Unlocks,
    conditions: &WeatherConditions,
    holiday: &Holiday,
    beds: Beds,
) -> io::Result<()> {
    let (width, height) = renderer.get_size();
    let spin = (real_time::now().timestamp_millis() / PINWHEEL_STEP_MILLIS) as usize;
    for paint in paints(width, height, unlocks, beds, holiday.is_winter, spin) {
        let color = lit(paint.color, conditions.is_day);
        renderer.render_char(paint.x, paint.y, paint.ch, color)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::potager::{Plant, Vegetable};

    const SIZES: [(u16, u16); 4] = [(70, 20), (100, 30), (160, 40), (300, 70)];
    const EMPTY: Beds = Beds {
        beds: &[Bed::Empty; BED_COUNT],
        selected: BED_COUNT,
    };

    fn inside(frame: BedFrame) -> impl Iterator<Item = (u16, u16)> {
        (frame.y + 1..frame.bottom() - 1)
            .flat_map(move |y| (frame.x + 1..frame.right() - 1).map(move |x| (x, y)))
    }

    fn drawn_in(paints: &[Paint], frame: BedFrame) -> Vec<char> {
        let cells: Vec<(u16, u16)> = inside(frame).collect();
        paints
            .iter()
            .filter(|paint| paint.color != GRASS_GREEN && cells.contains(&(paint.x, paint.y)))
            .map(|paint| paint.ch)
            .collect()
    }

    fn potager() -> Unlocks {
        Unlocks {
            potager: true,
            ..Unlocks::default()
        }
    }

    fn brightness(color: Color) -> u32 {
        match color {
            Color::Rgb { r, g, b } => u32::from(r) + u32::from(g) + u32::from(b),
            _ => 0,
        }
    }

    #[test]
    fn test_nine_beds_three_by_three_recede_toward_the_back() {
        for (width, height) in SIZES {
            let frames = bed_frames(width, height);
            for row in frames.chunks(COLUMNS) {
                assert!(row.iter().all(|frame| frame.y == row[0].y));
                assert!(row.windows(2).all(|pair| pair[0].right() < pair[1].x));
            }
            for (back, front) in frames.iter().zip(&frames[COLUMNS..]) {
                assert!(back.bottom() < front.y, "{width}x{height}");
                assert!(back.width <= front.width, "{width}x{height}");
            }
            assert!(frames[0].x >= frames[COLUMNS * 2].x, "{width}x{height}");
        }
    }

    #[test]
    fn test_beds_and_border_stay_between_the_bars() {
        for (width, height) in SIZES {
            let frames = bed_frames(width, height);
            assert!(frames[0].y > height / 4, "{width}x{height}");
            assert!(
                frames[BED_COUNT - 1].bottom() < height - 1,
                "{width}x{height}"
            );
            assert!(frames[BED_COUNT - 1].right() + BORDER_MARGIN < width);
            assert!(frames.iter().all(|frame| frame.height >= MIN_BED_HEIGHT));
        }
    }

    #[test]
    fn test_summer_beds_are_tilled_and_empty() {
        let paints = paints(100, 30, &potager(), EMPTY, false, 0);
        for frame in bed_frames(100, 30) {
            let soil = drawn_in(&paints, frame);
            assert!(soil.contains(&'~'));
            assert!(soil.iter().all(|ch| matches!(ch, '~' | '.')));
        }
    }

    #[test]
    fn test_winter_beds_are_bare_and_mulched() {
        let paints = paints(100, 30, &potager(), EMPTY, true, 0);
        for frame in bed_frames(100, 30) {
            let mulch = drawn_in(&paints, frame);
            assert!(!mulch.is_empty());
            assert!(mulch.iter().all(|ch| MULCH.contains(ch)));
        }
    }

    #[test]
    fn test_night_darkens_the_ground() {
        for color in [GRASS_GREEN, SOIL, WOOD, STRAW, LAVENDER] {
            assert!(brightness(lit(color, false)) < brightness(lit(color, true)));
        }
    }

    #[test]
    fn test_border_shows_its_answer_and_defaults_to_the_barrier() {
        let with_border = |lavender_hedge| {
            let mut unlocks = Unlocks {
                potager_fence: true,
                ..potager()
            };
            unlocks.choices.lavender_hedge = lavender_hedge;
            paints(100, 30, &unlocks, EMPTY, false, 0)
        };
        let has = |paints: &[Paint], color| paints.iter().any(|paint| paint.color == color);
        let hedge = with_border(true);
        assert!(has(&hedge, LAVENDER));
        let barrier = with_border(false);
        assert!(!has(&barrier, LAVENDER));
        assert!(barrier.iter().any(|paint| paint.ch == '+'));
        let before = paints(100, 30, &potager(), EMPTY, false, 0);
        assert!(
            !before
                .iter()
                .any(|paint| paint.ch == '+' || paint.ch == '/')
        );
    }

    #[test]
    fn test_scarecrow_shows_its_answer_and_defaults_to_the_scarecrow() {
        let with_scarecrow = |pinwheels| {
            let mut unlocks = Unlocks {
                scarecrow: true,
                ..potager()
            };
            unlocks.choices.pinwheels = pinwheels;
            paints(100, 30, &unlocks, EMPTY, false, 0)
        };
        let has = |paints: &[Paint], ch| paints.iter().any(|paint| paint.ch == ch);
        assert!(has(&with_scarecrow(false), '^'));
        assert!(!has(&with_scarecrow(false), 'x'));
        assert!(has(&with_scarecrow(true), 'x'));
        assert!(!has(&with_scarecrow(true), '^'));
        assert!(!has(&paints(100, 30, &potager(), EMPTY, false, 0), '^'));
    }

    #[test]
    fn test_selected_bed_is_highlighted_alone() {
        let beds = Beds {
            selected: 4,
            ..EMPTY
        };
        let paints = paints(100, 30, &potager(), beds, false, 0);
        let frames = bed_frames(100, 30);
        let highlighted: Vec<_> = paints
            .iter()
            .filter(|paint| paint.color == SELECTED)
            .collect();
        assert!(!highlighted.is_empty());
        assert!(highlighted.iter().all(|paint| {
            let frame = frames[4];
            (frame.x..frame.right()).contains(&paint.x)
                && (frame.y..frame.bottom()).contains(&paint.y)
        }));
    }

    #[test]
    fn test_planted_beds_show_wet_soil_and_wilted_plants() {
        let watered = Plant {
            is_watered: true,
            ..Plant::sown_by_player(Vegetable::Radish)
        };
        let wilted = Plant {
            dry_days: 3,
            ..Plant::sown_by_player(Vegetable::Radish)
        };
        let mut beds = [Bed::Empty; BED_COUNT];
        beds[6] = Bed::Planted(watered);
        beds[7] = Bed::Planted(wilted);
        let paints = paints(
            100,
            30,
            &potager(),
            Beds {
                beds: &beds,
                ..EMPTY
            },
            false,
            0,
        );
        let frames = bed_frames(100, 30);
        let colors_in = |frame: BedFrame| -> Vec<Color> {
            let cells: Vec<(u16, u16)> = inside(frame).collect();
            paints
                .iter()
                .filter(|paint| cells.contains(&(paint.x, paint.y)))
                .map(|paint| paint.color)
                .collect()
        };
        assert!(colors_in(frames[6]).contains(&WET_SOIL));
        assert!(!colors_in(frames[7]).contains(&WET_SOIL));
        assert!(colors_in(frames[7]).contains(&plant::WILTED));
        assert!(!colors_in(frames[0]).contains(&plant::WILTED));
    }
}
