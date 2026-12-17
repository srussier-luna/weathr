use crate::potager::{Plant, Stage, Vegetable};
use crossterm::style::Color;

const SPROUT: Color = Color::Rgb {
    r: 110,
    g: 190,
    b: 80,
};
pub(super) const WILTED: Color = Color::Rgb {
    r: 165,
    g: 150,
    b: 80,
};
/// Sprout drawn for each watered Jour de plante before ripening.
const GROWTH: [char; 5] = [',', 'v', 'v', 'Y', 'Y'];

pub(super) fn looks(plant: &Plant) -> (char, Color) {
    match plant.stage() {
        Stage::Growing => (GROWTH[usize::from(plant.watered_days)], SPROUT),
        Stage::Wilted => (',', WILTED),
        Stage::Ripe => ripe(plant.vegetable),
    }
}

fn ripe(vegetable: Vegetable) -> (char, Color) {
    let (ch, r, g, b) = match vegetable {
        Vegetable::Radish => ('o', 225, 80, 120),
        Vegetable::Lettuce => ('@', 150, 210, 90),
        Vegetable::Pea => (':', 120, 190, 80),
        Vegetable::Tomato => ('o', 225, 55, 40),
        Vegetable::Courgette => ('=', 70, 130, 55),
        Vegetable::Bean => ('|', 105, 170, 70),
    };
    (ch, Color::Rgb { r, g, b })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant(watered_days: u8, dry_days: u8) -> Plant {
        Plant {
            watered_days,
            dry_days,
            ..Plant::sown_by_player(Vegetable::Radish)
        }
    }

    #[test]
    fn test_sprout_grows_with_watered_days() {
        assert_eq!(looks(&plant(0, 0)), (',', SPROUT));
        assert_eq!(looks(&plant(4, 0)), ('Y', SPROUT));
    }

    #[test]
    fn test_wilted_and_ripe_plants_look_apart() {
        assert_eq!(looks(&plant(2, 3)), (',', WILTED));
        let (ch, color) = looks(&plant(5, 0));
        assert_eq!(ch, 'o');
        assert_ne!(color, SPROUT);
    }

    #[test]
    fn test_every_ripe_vegetable_has_its_own_look() {
        let looks: Vec<_> = Vegetable::ALL.into_iter().map(ripe).collect();
        for (index, look) in looks.iter().enumerate() {
            assert!(!looks[index + 1..].contains(look));
        }
    }
}
