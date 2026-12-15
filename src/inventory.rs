use crate::overlay::{Frame, Line, View};
use std::collections::BTreeMap;

pub const NO_ACTION: &str = "Ça servira bien un jour.";
const FOOTER: &str = "[↑] [↓] choisir  [Entrée] utiliser  [i] ou [Echap] fermer";

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const ITEMS: &[Item] = &[Item {
    id: "graines-radis",
    name: "Graines de radis",
    description: "Une pincée de petites graines rondes. Ça pousse vite, paraît-il.",
}];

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

// Used once items can be obtained (#44, #45).
#[allow(dead_code)]
pub fn add(inventory: &mut BTreeMap<String, u32>, id: &str, count: u32) {
    if count == 0 {
        return;
    }
    let held = inventory.entry(id.to_string()).or_default();
    *held = held.saturating_add(count);
}

// Used once items can be obtained (#44, #45).
#[allow(dead_code)]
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

pub fn view(held: &[Held], selected: usize, is_used: bool) -> View {
    let mut lines = Vec::new();
    for (index, held) in held.iter().enumerate() {
        let marker = if index == selected { ">" } else { " " };
        lines.push(Line::Preformatted(format!(
            "{marker} {} ×{}",
            held.item.name, held.count
        )));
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_shipped_catalog_holds_radish_seeds() {
        assert_eq!(ITEMS[0].id, "graines-radis");
        assert_eq!(ITEMS[0].name, "Graines de radis");
    }
}
