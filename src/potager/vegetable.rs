use serde::{Deserialize, Serialize};

/// What a Carré can grow. Each one has a seed item and a vegetable item in
/// the Inventaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vegetable {
    Radish,
    Lettuce,
    Pea,
    Tomato,
    Courgette,
    Bean,
}

impl Vegetable {
    pub const ALL: [Vegetable; 6] = [
        Vegetable::Radish,
        Vegetable::Lettuce,
        Vegetable::Pea,
        Vegetable::Tomato,
        Vegetable::Courgette,
        Vegetable::Bean,
    ];

    /// Inventaire id of the harvested vegetable.
    pub fn id(self) -> &'static str {
        match self {
            Vegetable::Radish => "radis",
            Vegetable::Lettuce => "salade",
            Vegetable::Pea => "petits-pois",
            Vegetable::Tomato => "tomate",
            Vegetable::Courgette => "courgette",
            Vegetable::Bean => "haricot",
        }
    }

    /// Inventaire id of its seeds.
    pub fn seed_id(self) -> &'static str {
        match self {
            Vegetable::Radish => "graines-radis",
            Vegetable::Lettuce => "graines-salade",
            Vegetable::Pea => "graines-petits-pois",
            Vegetable::Tomato => "graines-tomate",
            Vegetable::Courgette => "graines-courgette",
            Vegetable::Bean => "graines-haricot",
        }
    }

    pub fn from_seed_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|vegetable| vegetable.seed_id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seed_ids_lead_back_to_their_vegetable() {
        for vegetable in Vegetable::ALL {
            assert_eq!(
                Vegetable::from_seed_id(vegetable.seed_id()),
                Some(vegetable)
            );
            assert_eq!(vegetable.seed_id(), format!("graines-{}", vegetable.id()));
        }
        assert_eq!(Vegetable::from_seed_id("radis"), None);
    }
}
