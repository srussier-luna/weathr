mod guests;

use crate::animation::garden;
use crate::animation::hive;
use crate::animation::lore::Unlocks;
use crate::animation::neighbours_party::Neighbour;
use crate::animation::owl;
use crate::holiday::Holiday;
use crate::render::TerminalRenderer;
use crate::scene::WorldScene;
use crate::scene::ground::Ground;
use crate::scene::mountains::Mountains;
use crate::scene::potager::lit;
use crate::scene::tree::{LIGHTS, Tree};
use crate::weather::WeatherConditions;
use crossterm::style::Color;
use guests::{Guest, Host};
use std::io;

/// Story days of the Fête du miel, before the save's season 2 shift.
pub const STORY_DAYS: [usize; 2] = [119, 120];

const MARGIN: u16 = 2;
const GAP: u16 = 2;
const COTTAGE: [&str; 6] = [
    "   ______[]_",
    "  /         \\",
    " /___________\\",
    "  |[] ___ []|",
    "  |   | |   |",
    "  |___|_|___|",
];
const COTTAGE_WIDTH: u16 = 14;
const ROOF_ROWS: usize = 3;
const OWL_PERCH: u16 = 4;
const TREE_WIDTH: u16 = 11;
const TREE_CANOPY: u16 = 5;
const TREE_TRUNK: u16 = 2;
const STAND_WIDTH: u16 = 11;
const COUNTER: [&str; 2] = ["[=========]", " |       | "];
const TARP: &str = "/~~~~~~~~~\\";
const TARP_RISE: u16 = 5;
const POLE_RISE: std::ops::RangeInclusive<u16> = 2..=4;
const SELLER_OFFSET: u16 = 4;
const LAMPION_RISE: u16 = 9;
const LAMPION_STEP: u16 = 3;
const FRONT_DEPTH: u16 = 4;

const HONEY: Color = Color::Rgb {
    r: 235,
    g: 170,
    b: 40,
};
const ROOF: Color = Color::Rgb {
    r: 190,
    g: 110,
    b: 40,
};
const WALL: Color = Color::Rgb {
    r: 225,
    g: 200,
    b: 150,
};
const WOOD: Color = Color::Rgb {
    r: 150,
    g: 100,
    b: 50,
};
const TARP_BLUE: Color = Color::Rgb {
    r: 70,
    g: 120,
    b: 180,
};
const PAPER: Color = Color::Rgb {
    r: 235,
    g: 225,
    b: 200,
};
const CAKE: Color = Color::Rgb {
    r: 255,
    g: 170,
    b: 200,
};
const FISH: Color = Color::Rgb {
    r: 160,
    g: 170,
    b: 180,
};

/// Which of its two Jours de jeu the Fête du miel is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FairDay {
    First,
    Second,
}

impl FairDay {
    /// The fête on Jour de jeu `day`, given the save's two fête days.
    pub fn among([first, second]: [usize; 2], day: usize) -> Option<Self> {
        if day == first {
            Some(FairDay::First)
        } else if day == second {
            Some(FairDay::Second)
        } else {
            None
        }
    }

    /// Sam is back from the start of the second day.
    pub fn has_sam(self) -> bool {
        self == FairDay::Second
    }
}

/// Who comes: hosts and Voisins always, Habitants once arrived in the
/// garden, Sam on the second day.
pub struct Fair {
    pub day: FairDay,
    pub unlocks: Unlocks,
    pub has_reindeer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stall {
    Honey,
    Cakes,
    Fish,
}

impl Stall {
    fn goods(self) -> (&'static str, Color) {
        match self {
            Stall::Honey => (" U U   U U ", HONEY),
            Stall::Cakes => (" @ o   o @ ", CAKE),
            Stall::Fish => (" ><>   <>< ", FISH),
        }
    }

    fn seller(self) -> Guest {
        match self {
            Stall::Honey => Guest::Host(Host::Nadia),
            Stall::Cakes => Guest::Voisin(Neighbour::Rose),
            Stall::Fish => Guest::Voisin(Neighbour::Paulo),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Cottage,
    Tree,
    Hive,
    Stand(Stall),
}

impl Piece {
    fn width(self) -> u16 {
        match self {
            Piece::Cottage => COTTAGE_WIDTH,
            Piece::Tree => TREE_WIDTH,
            Piece::Hive => hive::WIDTH,
            Piece::Stand(_) => STAND_WIDTH,
        }
    }
}

/// Back row, left to right: the house, the verger, the rucher, the stands.
const SCENE: [Piece; 10] = [
    Piece::Cottage,
    Piece::Tree,
    Piece::Tree,
    Piece::Tree,
    Piece::Hive,
    Piece::Hive,
    Piece::Hive,
    Piece::Stand(Stall::Honey),
    Piece::Stand(Stall::Cakes),
    Piece::Stand(Stall::Fish),
];
/// Indexes into `SCENE`, most needed first: narrow terminals keep the house,
/// one tree, one Ruche and the honey stand.
const PRIORITY: [usize; 10] = [0, 1, 4, 7, 8, 9, 2, 5, 3, 6];

/// Each piece that fits, with its column, in scene order and centred.
fn back_row(width: u16) -> Vec<(Piece, u16)> {
    let room = width.saturating_sub(2 * MARGIN);
    let mut is_shown = [false; SCENE.len()];
    let mut used = 0;
    for index in PRIORITY {
        let needed = SCENE[index].width() + if used == 0 { 0 } else { GAP };
        if used + needed <= room {
            is_shown[index] = true;
            used += needed;
        }
    }
    let mut x = MARGIN + (room - used) / 2;
    SCENE
        .into_iter()
        .zip(is_shown)
        .filter(|(_, is_shown)| *is_shown)
        .map(|(piece, _)| {
            let at = x;
            x += piece.width() + GAP;
            (piece, at)
        })
        .collect()
}

/// Guests standing on the grass in front: Claire and the Voisins without a
/// stand, then the Habitants, then Sam.
fn front_guests(fair: &Fair, back: &[(Piece, u16)]) -> Vec<Guest> {
    let has_stand = |stall| back.iter().any(|(piece, _)| *piece == Piece::Stand(stall));
    let voisins = Neighbour::ALL
        .into_iter()
        .filter(|neighbour| match neighbour {
            Neighbour::Rose => !has_stand(Stall::Cakes),
            Neighbour::Paulo => !has_stand(Stall::Fish),
            _ => true,
        });
    let habitants = guests::habitants(&fair.unlocks, fair.has_reindeer);
    std::iter::once(Guest::Host(Host::Claire))
        .chain(voisins.map(Guest::Voisin))
        .chain(habitants.into_iter().map(Guest::Habitant))
        .chain(fair.day.has_sam().then_some(Guest::Sam))
        .collect()
}

/// Columns of the front guests, centred. Sam's place is kept first; the
/// others line up while there is room.
fn front_row(width: u16, guests: &[Guest]) -> Vec<(Guest, u16)> {
    let room = width.saturating_sub(2 * MARGIN);
    let with_gap = |used: u16, guest: &Guest| guest.width() + if used == 0 { 0 } else { GAP };
    let mut used = guests
        .iter()
        .filter(|guest| **guest == Guest::Sam)
        .fold(0, |used, guest| used + with_gap(used, guest));
    let mut shown: Vec<Guest> = Vec::new();
    for guest in guests.iter().filter(|guest| **guest != Guest::Sam) {
        let needed = with_gap(used, guest);
        if used + needed <= room {
            shown.push(*guest);
            used += needed;
        }
    }
    shown.extend(guests.iter().filter(|guest| **guest == Guest::Sam));
    let mut x = MARGIN + (room - used) / 2;
    shown
        .into_iter()
        .map(|guest| {
            let at = x;
            x += guest.width() + GAP;
            (guest, at)
        })
        .collect()
}

/// Rain or thunderstorm puts a tarp over every stand.
fn has_tarps(conditions: &WeatherConditions) -> bool {
    conditions.is_raining || conditions.is_thunderstorm
}

/// Paper by day; lit at night, one colour after the other.
fn lampion_color(index: usize, is_day: bool) -> Color {
    if is_day {
        PAPER
    } else {
        LIGHTS[index % LIGHTS.len()]
    }
}

pub fn render(
    renderer: &mut TerminalRenderer,
    fair: &Fair,
    conditions: &WeatherConditions,
    holiday: &Holiday,
) -> io::Result<()> {
    let (width, height) = renderer.get_size();
    let horizon_y = height.saturating_sub(WorldScene::GROUND_HEIGHT);
    let is_day = conditions.is_day;
    Mountains.render(
        renderer,
        width,
        horizon_y,
        is_day,
        conditions.is_snowing || holiday.is_winter,
    )?;
    Ground.render(
        renderer,
        width,
        WorldScene::GROUND_HEIGHT,
        horizon_y,
        is_day,
    )?;

    let back = back_row(width);
    let base_y = horizon_y.saturating_sub(1);
    for &(piece, x) in &back {
        match piece {
            Piece::Cottage => render_cottage(renderer, x, base_y, fair.unlocks.owl, is_day)?,
            Piece::Tree => verger_tree(x, horizon_y).render(
                renderer,
                is_day,
                holiday,
                conditions.is_snowing,
                false,
            )?,
            Piece::Hive => {
                let (day, night) = hive::YELLOW;
                let y = horizon_y.saturating_sub(hive::HEIGHT);
                garden::draw_solid(
                    renderer,
                    x,
                    y,
                    &hive::HIVE,
                    if is_day { day } else { night },
                )?;
            }
            Piece::Stand(stall) => render_stand(renderer, stall, x, base_y, conditions)?,
        }
    }
    render_lampions(
        renderer,
        &back,
        horizon_y.saturating_sub(LAMPION_RISE),
        is_day,
    )?;

    let front_y = horizon_y + FRONT_DEPTH;
    for (guest, x) in front_row(width, &front_guests(fair, &back)) {
        guest.render(renderer, x, front_y, is_day)?;
    }
    Ok(())
}

fn verger_tree(x: u16, horizon_y: u16) -> Tree {
    Tree {
        x,
        top_y: horizon_y.saturating_sub(TREE_CANOPY + TREE_TRUNK),
        width: TREE_WIDTH,
        canopy_height: TREE_CANOPY,
        trunk_height: TREE_TRUNK,
    }
}

fn render_cottage(
    renderer: &mut TerminalRenderer,
    x: u16,
    base_y: u16,
    has_owl: bool,
    is_day: bool,
) -> io::Result<()> {
    let top_y = (base_y + 1).saturating_sub(COTTAGE.len() as u16);
    let (roof, walls) = COTTAGE.split_at(ROOF_ROWS);
    garden::draw_solid(renderer, x, top_y, roof, lit(ROOF, is_day))?;
    garden::draw_solid(
        renderer,
        x,
        top_y + ROOF_ROWS as u16,
        walls,
        lit(WALL, is_day),
    )?;
    let window = if is_day { Color::Grey } else { Color::Yellow };
    for (row, line) in walls.iter().enumerate() {
        for (column, ch) in line.chars().enumerate() {
            if matches!(ch, '[' | ']') {
                let y = top_y + (ROOF_ROWS + row) as u16;
                renderer.render_char(x + column as u16, y, ch, window)?;
            }
        }
    }
    if has_owl {
        let y = top_y.saturating_sub(2);
        garden::draw_solid(
            renderer,
            x + OWL_PERCH,
            y,
            &[owl::HEAD, owl::BODY],
            lit(owl::FEATHERS, is_day),
        )?;
    }
    Ok(())
}

fn render_stand(
    renderer: &mut TerminalRenderer,
    stall: Stall,
    x: u16,
    base_y: u16,
    conditions: &WeatherConditions,
) -> io::Result<()> {
    let is_day = conditions.is_day;
    stall.seller().render(
        renderer,
        x + SELLER_OFFSET,
        base_y.saturating_sub(2),
        is_day,
    )?;
    let (goods, color) = stall.goods();
    garden::draw(
        renderer,
        x,
        base_y.saturating_sub(2),
        &[goods],
        lit(color, is_day),
    )?;
    garden::draw_solid(
        renderer,
        x,
        base_y.saturating_sub(1),
        &COUNTER,
        lit(WOOD, is_day),
    )?;
    if has_tarps(conditions) {
        let tarp = lit(TARP_BLUE, is_day);
        renderer.render_line_colored(x, base_y.saturating_sub(TARP_RISE), TARP, tarp)?;
        for rise in POLE_RISE {
            let y = base_y.saturating_sub(rise);
            renderer.render_char(x, y, '|', lit(WOOD, is_day))?;
            renderer.render_char(x + STAND_WIDTH - 1, y, '|', lit(WOOD, is_day))?;
        }
    }
    Ok(())
}

/// A string of lampions over the verger, the rucher and the stands.
fn render_lampions(
    renderer: &mut TerminalRenderer,
    back: &[(Piece, u16)],
    y: u16,
    is_day: bool,
) -> io::Result<()> {
    let start = back
        .iter()
        .find(|(piece, _)| *piece != Piece::Cottage)
        .map(|(_, x)| *x);
    let end = back.last().map(|(piece, x)| x + piece.width());
    let (Some(start), Some(end)) = (start, end) else {
        return Ok(());
    };
    for (index, x) in (start..end).enumerate() {
        let column = index as u16;
        if column % LAMPION_STEP == 1 {
            let lampion = (column / LAMPION_STEP) as usize;
            renderer.render_char(x, y, 'o', lampion_color(lampion, is_day))?;
        } else {
            renderer.render_char(x, y, '-', lit(Color::Grey, is_day))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTHS: [u16; 6] = [60, 80, 100, 120, 160, 300];

    fn fair(day: FairDay, unlocks: Unlocks) -> Fair {
        Fair {
            day,
            unlocks,
            has_reindeer: false,
        }
    }

    fn rain() -> WeatherConditions {
        WeatherConditions {
            is_raining: true,
            ..WeatherConditions::default()
        }
    }

    #[test]
    fn test_fair_is_on_its_two_days_only() {
        assert_eq!(FairDay::among(STORY_DAYS, 118), None);
        assert_eq!(FairDay::among(STORY_DAYS, 119), Some(FairDay::First));
        assert_eq!(FairDay::among(STORY_DAYS, 120), Some(FairDay::Second));
        assert_eq!(FairDay::among(STORY_DAYS, 121), None);
    }

    #[test]
    fn test_sam_comes_on_the_second_day_only() {
        for width in WIDTHS {
            let back = back_row(width);
            let first = front_guests(&fair(FairDay::First, Unlocks::default()), &back);
            let second = front_guests(&fair(FairDay::Second, Unlocks::default()), &back);
            assert!(!first.contains(&Guest::Sam));
            assert!(second.contains(&Guest::Sam));
        }
    }

    #[test]
    fn test_house_verger_rucher_and_honey_stand_always_fit() {
        for width in WIDTHS {
            let pieces: Vec<Piece> = back_row(width)
                .into_iter()
                .map(|(piece, _)| piece)
                .collect();
            for needed in [
                Piece::Cottage,
                Piece::Tree,
                Piece::Hive,
                Piece::Stand(Stall::Honey),
            ] {
                assert!(pieces.contains(&needed), "{needed:?} at {width}");
            }
        }
        assert_eq!(back_row(160).len(), SCENE.len());
    }

    #[test]
    fn test_back_row_keeps_scene_order_inside_the_screen() {
        for width in WIDTHS {
            let back = back_row(width);
            assert!(
                back.windows(2)
                    .all(|pair| pair[0].1 + pair[0].0.width() < pair[1].1)
            );
            let (last, x) = back.last().unwrap();
            assert!(x + last.width() <= width - MARGIN, "{width}");
        }
    }

    #[test]
    fn test_every_voisin_and_host_comes() {
        for width in WIDTHS {
            let back = back_row(width);
            let front = front_guests(&fair(FairDay::First, Unlocks::default()), &back);
            let sellers = back.iter().filter_map(|(piece, _)| match piece {
                Piece::Stand(stall) => Some(stall.seller()),
                _ => None,
            });
            let all: Vec<Guest> = front.iter().copied().chain(sellers).collect();
            for host in [Host::Nadia, Host::Claire] {
                assert!(all.contains(&Guest::Host(host)), "{host:?} at {width}");
            }
            for neighbour in Neighbour::ALL {
                assert!(
                    all.contains(&Guest::Voisin(neighbour)),
                    "{neighbour:?} at {width}"
                );
            }
        }
    }

    #[test]
    fn test_arrived_habitants_stand_in_front() {
        let unlocks = Unlocks::default().with_every_habitant();
        let back = back_row(200);
        let guests = front_guests(&fair(FairDay::First, unlocks), &back);
        let row = front_row(200, &guests);
        assert_eq!(row.len(), guests.len());
        assert!(
            row.iter()
                .any(|(guest, _)| matches!(guest, Guest::Habitant(_)))
        );
    }

    #[test]
    fn test_narrow_front_row_keeps_sam_inside_the_screen() {
        let unlocks = Unlocks::default().with_every_habitant();
        for width in WIDTHS {
            let guests = front_guests(&fair(FairDay::Second, unlocks), &back_row(width));
            let row = front_row(width, &guests);
            let (last, x) = row.last().unwrap();
            assert_eq!(*last, Guest::Sam, "{width}");
            assert!(x + last.width() <= width - MARGIN, "{width}");
            assert!(
                row.windows(2)
                    .all(|pair| pair[0].1 + pair[0].0.width() < pair[1].1)
            );
        }
    }

    #[test]
    fn test_rain_puts_the_stands_under_tarps() {
        assert!(!has_tarps(&WeatherConditions::default()));
        assert!(has_tarps(&rain()));
        assert!(has_tarps(&WeatherConditions {
            is_thunderstorm: true,
            ..WeatherConditions::default()
        }));
    }

    #[test]
    fn test_lampions_light_up_at_night() {
        assert!((0..8).all(|index| lampion_color(index, true) == PAPER));
        let night: Vec<Color> = (0..LIGHTS.len())
            .map(|index| lampion_color(index, false))
            .collect();
        assert_eq!(night, LIGHTS);
    }

    #[test]
    fn test_cottage_rows_fit_its_width() {
        assert!(COTTAGE.iter().all(|row| row.len() as u16 <= COTTAGE_WIDTH));
    }
}
