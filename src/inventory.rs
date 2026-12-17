use crate::overlay::{Frame, Line, View};
use std::collections::BTreeMap;

pub const NO_ACTION: &str = "Ça servira bien un jour.";
const FOOTER: &str = "[↑] [↓] choisir  [Entrée] utiliser  [i] ou [Echap] fermer";
const SOWING_FOOTER: &str = "[↑] [↓] choisir  [Entrée] semer  [Echap] annuler";

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const ITEMS: &[Item] = &[
    Item {
        id: "arrosoir",
        name: "Arrosoir",
        description: "Cabossé, il fuit un peu. Les plantes ne s'en plaignent pas.",
    },
    Item {
        id: "transplantoir",
        name: "Transplantoir",
        description: "Le manche est usé, la lame encore bonne. Il connaît la terre mieux que toi.",
    },
    Item {
        id: "graines-radis",
        name: "Graines de radis",
        description: "Une pincée de petites graines rondes. Ça pousse vite, paraît-il.",
    },
    Item {
        id: "graines-salade",
        name: "Graines de salade",
        description: "Des graines plates et légères. Surtout, n'éternue pas dessus.",
    },
    Item {
        id: "graines-petits-pois",
        name: "Graines de petits pois",
        description: "Des pois secs et ridés. Ils n'attendent qu'un carré.",
    },
    Item {
        id: "graines-tomate",
        name: "Graines de tomate",
        description: "Minuscules, pour des tomates qui montent jusqu'à la gouttière.",
    },
    Item {
        id: "graines-courgette",
        name: "Graines de courgette",
        description: "De grosses graines pâles. Une seule suffit pour nourrir la rue.",
    },
    Item {
        id: "graines-haricot",
        name: "Graines de haricot",
        description: "Des haricots secs et tachetés. Ils grimpent sur tout ce qui ne bouge pas.",
    },
    Item {
        id: "radis",
        name: "Radis",
        description: "Rose dehors, blanc dedans, piquant juste ce qu'il faut.",
    },
    Item {
        id: "salade",
        name: "Salade",
        description: "Une belle tête qui croque. Regarde quand même s'il n'y a pas d'escargot.",
    },
    Item {
        id: "petits-pois",
        name: "Petits pois",
        description: "Une poignée de cosses bien pleines, à écosser sur les marches.",
    },
    Item {
        id: "tomate",
        name: "Tomate",
        description: "Rouge et chaude de soleil. Elle sent le jardin.",
    },
    Item {
        id: "courgette",
        name: "Courgette",
        description: "Une courgette. Demain, il y en aura trois. C'est comme ça.",
    },
    Item {
        id: "haricot",
        name: "Haricots",
        description: "Une poignée de haricots verts qui cassent net.",
    },
];

pub struct Held<'a> {
    pub item: &'a Item,
    pub count: u32,
}

pub fn held<'a>(catalog: &'a [Item], inventory: &BTreeMap<String, u32>) -> Vec<Held<'a>> {
    catalog
        .iter()
        .filter_map(|item| {
            inventory
                .get(item.id)
                .filter(|count| **count > 0)
                .map(|&count| Held { item, count })
        })
        .collect()
}

pub fn add(inventory: &mut BTreeMap<String, u32>, id: &str, count: u32) {
    if count == 0 {
        return;
    }
    let held = inventory.entry(id.to_string()).or_default();
    *held = held.saturating_add(count);
}

pub fn remove(inventory: &mut BTreeMap<String, u32>, id: &str, count: u32) {
    let Some(held) = inventory.get_mut(id) else {
        return;
    };
    *held = held.saturating_sub(count);
    if *held == 0 {
        inventory.remove(id);
    }
}

pub fn selection_after(selected: usize, step: isize, held_count: usize) -> usize {
    selected
        .saturating_add_signed(step)
        .min(held_count.saturating_sub(1))
}

fn held_line(held: &Held, is_selected: bool) -> Line {
    let marker = if is_selected { ">" } else { " " };
    Line::Preformatted(format!("{marker} {} ×{}", held.item.name, held.count))
}

pub fn view(held: &[Held], selected: usize, is_used: bool) -> View {
    let mut lines = Vec::new();
    for (index, held) in held.iter().enumerate() {
        lines.push(held_line(held, index == selected));
        if index == selected {
            lines.push(Line::Preformatted(format!("  {}", held.item.description)));
        }
    }
    if is_used {
        lines.push(Line::Blank);
        lines.push(Line::Centered(NO_ACTION.to_string()));
    }
    View {
        title: "Inventaire".to_string(),
        lines,
        footer: FOOTER.to_string(),
        frame: Frame::Plain,
    }
}

/// Seeds to pick from for an empty Carré.
pub fn sowing_view(seeds: &[Held], selected: usize) -> View {
    View {
        title: "Semer".to_string(),
        lines: seeds
            .iter()
            .enumerate()
            .map(|(index, held)| held_line(held, index == selected))
            .collect(),
        footer: SOWING_FOOTER.to_string(),
        frame: Frame::Plain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::potager::{TROWEL, Vegetable, WATERING_CAN};

    const TEST_ITEMS: &[Item] = &[
        Item {
            id: "graines-radis",
            name: "Graines de radis",
            description: "Des graines.",
        },
        Item {
            id: "arrosoir",
            name: "Arrosoir",
            description: "Un arrosoir.",
        },
    ];

    fn inventory(entries: &[(&str, u32)]) -> BTreeMap<String, u32> {
        entries
            .iter()
            .map(|(id, count)| (id.to_string(), *count))
            .collect()
    }

    fn texts(view: &View) -> Vec<String> {
        view.lines
            .iter()
            .filter_map(|line| match line {
                Line::Preformatted(text) | Line::Centered(text) => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn test_adding_sums_and_removing_to_zero_drops_the_entry() {
        let mut held = BTreeMap::new();
        add(&mut held, "graines-radis", 2);
        add(&mut held, "graines-radis", 1);
        assert_eq!(held.get("graines-radis"), Some(&3));
        remove(&mut held, "graines-radis", 1);
        assert_eq!(held.get("graines-radis"), Some(&2));
        remove(&mut held, "graines-radis", 5);
        assert!(held.is_empty());
    }

    #[test]
    fn test_adding_nothing_keeps_no_entry() {
        let mut held = BTreeMap::new();
        add(&mut held, "graines-radis", 0);
        assert!(held.is_empty());
    }

    #[test]
    fn test_held_items_follow_the_catalog_order() {
        let held = held(
            TEST_ITEMS,
            &inventory(&[("arrosoir", 1), ("graines-radis", 3)]),
        );
        let ids: Vec<_> = held.iter().map(|held| held.item.id).collect();
        assert_eq!(ids, ["graines-radis", "arrosoir"]);
    }

    #[test]
    fn test_unknown_ids_and_empty_counts_are_not_shown() {
        let held = held(
            TEST_ITEMS,
            &inventory(&[("cle-mystere", 1), ("arrosoir", 0)]),
        );
        assert!(held.is_empty());
    }

    #[test]
    fn test_selection_moves_and_stays_inside_the_list() {
        assert_eq!(selection_after(0, 1, 2), 1);
        assert_eq!(selection_after(1, 1, 2), 1);
        assert_eq!(selection_after(1, -1, 2), 0);
        assert_eq!(selection_after(0, -1, 2), 0);
    }

    #[test]
    fn test_view_lists_counts_and_describes_the_selected_item() {
        let held = held(
            TEST_ITEMS,
            &inventory(&[("graines-radis", 3), ("arrosoir", 1)]),
        );
        let lines = texts(&view(&held, 1, false));
        assert_eq!(
            lines,
            ["  Graines de radis ×3", "> Arrosoir ×1", "  Un arrosoir.",]
        );
    }

    #[test]
    fn test_using_an_item_without_action_says_so() {
        let held = held(TEST_ITEMS, &inventory(&[("graines-radis", 3)]));
        let lines = texts(&view(&held, 0, true));
        assert_eq!(lines.last().map(String::as_str), Some(NO_ACTION));
    }

    #[test]
    fn test_shipped_catalog_holds_the_potager_tools_seeds_and_vegetables() {
        let has = |id: &str| ITEMS.iter().any(|item| item.id == id);
        assert!(has(WATERING_CAN) && has(TROWEL));
        for vegetable in Vegetable::ALL {
            assert!(has(vegetable.seed_id()), "{}", vegetable.seed_id());
            assert!(has(vegetable.id()), "{}", vegetable.id());
        }
    }

    #[test]
    fn test_sowing_lists_seeds_without_descriptions() {
        let held = held(TEST_ITEMS, &inventory(&[("graines-radis", 3)]));
        assert_eq!(texts(&sowing_view(&held, 0)), ["> Graines de radis ×3"]);
    }
}
