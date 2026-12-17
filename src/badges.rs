use crate::story::content::tabs::Season;
use crate::weather::WeatherCondition;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    Weather,
    Holiday,
    Loyalty,
    Common,
    Rare,
    Epic,
    Secret,
    Contribution,
    Demerit,
}

impl BadgeKind {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Weather => "Météo",
            Self::Holiday => "Fêtes",
            Self::Loyalty => "Fidélité",
            Self::Common => "Commun",
            Self::Rare => "Rares",
            Self::Epic => "Épique",
            Self::Secret => "Secrets",
            Self::Contribution => "Contribution",
            Self::Demerit => "Mauvais points",
        }
    }
}

pub struct Badge {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: BadgeKind,
    pub hint: Option<&'static str>,
    pub icon: [&'static str; 3],
    pub only_in_december: bool,
    /// Hidden, not even locked, until the save reaches this season.
    pub season: Season,
}

/// What the save may see of the collection right now.
#[derive(Clone, Copy)]
pub struct Visibility {
    pub is_december: bool,
    pub season: Season,
}

impl Visibility {
    pub const fn new(is_december: bool, season: Season) -> Self {
        Self {
            is_december,
            season,
        }
    }
}

const fn badge(
    id: &'static str,
    name: &'static str,
    kind: BadgeKind,
    icon: [&'static str; 3],
) -> Badge {
    Badge {
        id,
        name,
        kind,
        hint: None,
        icon,
        only_in_december: false,
        season: Season::One,
    }
}

const fn hinted(
    id: &'static str,
    name: &'static str,
    kind: BadgeKind,
    hint: &'static str,
    icon: [&'static str; 3],
) -> Badge {
    Badge {
        id,
        name,
        kind,
        hint: Some(hint),
        icon,
        only_in_december: false,
        season: Season::One,
    }
}

const fn december_only(
    id: &'static str,
    name: &'static str,
    kind: BadgeKind,
    hint: &'static str,
    icon: [&'static str; 3],
) -> Badge {
    Badge {
        only_in_december: true,
        ..hinted(id, name, kind, hint, icon)
    }
}

const fn in_season_two(badge: Badge) -> Badge {
    Badge {
        season: Season::Two,
        ..badge
    }
}

const fn secret(
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    icon: [&'static str; 3],
) -> Badge {
    hinted(id, name, BadgeKind::Secret, hint, icon)
}

const fn contribution(
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    icon: [&'static str; 3],
) -> Badge {
    hinted(id, name, BadgeKind::Contribution, hint, icon)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Chocolate,
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl Tier {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Chocolate => "chocolat",
            Self::Bronze => "bronze",
            Self::Silver => "argent",
            Self::Gold => "or",
            Self::Platinum => "platine",
        }
    }

    pub fn threshold(&self) -> usize {
        match self {
            Self::Chocolate => 1,
            Self::Bronze => 5,
            Self::Silver => 15,
            Self::Gold => 30,
            Self::Platinum => 40,
        }
    }

    pub fn reached(sam_cities: usize) -> Option<Self> {
        TIERS
            .into_iter()
            .rev()
            .find(|tier| sam_cities >= tier.threshold())
    }

    pub fn crossed(before: usize, after: usize) -> Vec<Self> {
        TIERS
            .into_iter()
            .filter(|tier| (before + 1..=after).contains(&tier.threshold()))
            .collect()
    }

    fn next(&self) -> Option<Self> {
        TIERS
            .into_iter()
            .find(|tier| tier.threshold() > self.threshold())
    }
}

#[derive(Clone, Copy)]
pub struct Award {
    pub badge: &'static Badge,
    tier: Option<Tier>,
}

impl From<&'static Badge> for Award {
    fn from(badge: &'static Badge) -> Self {
        Self { badge, tier: None }
    }
}

impl Award {
    pub fn sam_trail(tier: Tier) -> Self {
        Self {
            badge: &SAM_TRAIL,
            tier: Some(tier),
        }
    }

    pub fn is_new_tier(&self) -> bool {
        self.tier.is_some_and(|tier| tier != Tier::Chocolate)
    }

    pub fn name(&self) -> String {
        self.tier
            .map_or_else(|| self.badge.name.to_string(), sam_trail_name)
    }

    pub fn hint(&self) -> Option<String> {
        match self.tier {
            Some(tier) if self.is_new_tier() => {
                Some(format!("{} villes de Sam visitées", tier.threshold()))
            }
            _ => self.badge.hint.map(str::to_string),
        }
    }
}

fn sam_trail_name(tier: Tier) -> String {
    format!("{} · {}", SAM_TRAIL.name, tier.name())
}

pub fn sam_trail_line(sam_cities: usize) -> Option<String> {
    let tier = Tier::reached(sam_cities)?;
    let cities = if sam_cities > 1 { "villes" } else { "ville" };
    let name = sam_trail_name(tier);
    Some(match tier.next() {
        Some(next) => format!(
            "{name} ({sam_cities} {cities}, prochain palier\u{202F}: {} à {})",
            next.name(),
            next.threshold()
        ),
        None => format!("{name} ({sam_cities} {cities})"),
    })
}

pub const CHEATER: &str = "cheater";
pub const CHOCOLUTIN_FRIEND: &str = "streak_advent";
pub const SEASON_ONE_LETTERS: &str = "all_letters";
pub const SEASON_TWO_LETTERS: &str = "season_two_letters";

const TIERS: [Tier; 5] = [
    Tier::Chocolate,
    Tier::Bronze,
    Tier::Silver,
    Tier::Gold,
    Tier::Platinum,
];

pub const SAM_TRAIL: Badge = secret(
    "sam_trail",
    "Sur les traces de Sam",
    "visité la même ville que Sam",
    ["   ::", " ::  ", "::   "],
);

// Kept on purpose for future contributor Badges: do not remove.
const CONTRIBUTORS: &[&str] = &[];

const WRITERS: &[&str] = &["bpisano"];

const CREATORS: &[&str] = &["srussier-luna"];

pub const KINDS: [BadgeKind; 9] = [
    BadgeKind::Weather,
    BadgeKind::Holiday,
    BadgeKind::Loyalty,
    BadgeKind::Common,
    BadgeKind::Rare,
    BadgeKind::Epic,
    BadgeKind::Secret,
    BadgeKind::Contribution,
    BadgeKind::Demerit,
];

pub const BADGES: &[Badge] = &[
    badge(
        "clear",
        "Ciel dégagé",
        BadgeKind::Weather,
        [" \\|/ ", "--O--", " /|\\ "],
    ),
    badge(
        "partly_cloudy",
        "Éclaircies",
        BadgeKind::Weather,
        ["\\|/  ", "-O.-.", " (__)"],
    ),
    badge(
        "cloudy",
        "Nuageux",
        BadgeKind::Weather,
        ["  _  ", " ( ) ", "(___)"],
    ),
    badge(
        "overcast",
        "Couvert",
        BadgeKind::Weather,
        [" _ _ ", "(_)_)", "(___)"],
    ),
    badge(
        "fog",
        "Brouillard",
        BadgeKind::Weather,
        ["~~~~~", " ~~~ ", "~~~~~"],
    ),
    badge(
        "drizzle",
        "Bruine",
        BadgeKind::Weather,
        ["(___)", " ' ' ", "' ' '"],
    ),
    badge(
        "rain",
        "Pluie",
        BadgeKind::Weather,
        ["(___)", " / / ", "/ / /"],
    ),
    badge(
        "freezing_rain",
        "Pluie verglaçante",
        BadgeKind::Weather,
        ["(___)", " /*/ ", "*/ /*"],
    ),
    badge(
        "rain_showers",
        "Averses",
        BadgeKind::Weather,
        ["(___)", "/////", "/////"],
    ),
    badge(
        "snow",
        "Neige",
        BadgeKind::Weather,
        ["  *  ", "* * *", "  *  "],
    ),
    badge(
        "snow_grains",
        "Grésil",
        BadgeKind::Weather,
        ["(___)", " .:. ", ".:.:."],
    ),
    badge(
        "snow_showers",
        "Averses de neige",
        BadgeKind::Weather,
        ["(___)", "* * *", " * * "],
    ),
    badge(
        "thunderstorm",
        "Orage",
        BadgeKind::Weather,
        ["(___)", " _/  ", " /   "],
    ),
    badge(
        "thunderstorm_hail",
        "Orage de grêle",
        BadgeKind::Weather,
        ["(___)", " _/ o", "o/ o "],
    ),
    badge(
        "christmas",
        "Noël",
        BadgeKind::Holiday,
        ["  *  ", " /^\\ ", "/___\\"],
    ),
    badge(
        "national_day",
        "14 juillet",
        BadgeKind::Holiday,
        ["\\ * /", "* + *", "/ * \\"],
    ),
    badge(
        "halloween",
        "Halloween",
        BadgeKind::Holiday,
        [" _|_ ", "(^ ^)", "(\\_/)"],
    ),
    badge(
        "new_year",
        "Nouvel An",
        BadgeKind::Holiday,
        [" \\ / ", "  |  ", " _|_ "],
    ),
    badge(
        "easter",
        "Pâques",
        BadgeKind::Holiday,
        [" .-. ", "(~~~)", " '-' "],
    ),
    badge(
        "neighbours_party",
        "Fête des voisins",
        BadgeKind::Holiday,
        ["o   o", "[===]", " | | "],
    ),
    badge(
        "perseids",
        "Perséides",
        BadgeKind::Holiday,
        ["  * *", " / / ", "/ /  "],
    ),
    badge(
        "music_day",
        "Fête de la musique",
        BadgeKind::Holiday,
        ["  |\\ ", "  |  ", "(_|  "],
    ),
    badge(
        "geminids",
        "Géminides",
        BadgeKind::Holiday,
        ["* *  ", " \\ \\ ", "  \\ \\"],
    ),
    badge(
        "candlemas",
        "Chandeleur",
        BadgeKind::Holiday,
        [" _._ ", "(o .)", " '-' "],
    ),
    badge(
        "may_day",
        "1er mai",
        BadgeKind::Holiday,
        [" .--.", " |o o", "\\|/  "],
    ),
    badge(
        "streak_3",
        "3 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "| 3 |", "|___|"],
    ),
    badge(
        "streak_7",
        "7 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "| 7 |", "|___|"],
    ),
    badge(
        "streak_30",
        "30 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "|30 |", "|___|"],
    ),
    badge(
        "streak_60",
        "60 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "|60 |", "|___|"],
    ),
    badge(
        "streak_100",
        "100 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "|100|", "|___|"],
    ),
    badge(
        "streak_365",
        "365 jours d'affilée",
        BadgeKind::Loyalty,
        ["[===]", "|365|", "|___|"],
    ),
    badge(
        "visit_150",
        "Habitué",
        BadgeKind::Loyalty,
        [" /^\\ ", "|150|", "|___|"],
    ),
    badge(
        "visit_365",
        "Pilier du village",
        BadgeKind::Loyalty,
        [" /^\\ ", "|365|", "|___|"],
    ),
    december_only(
        CHOCOLUTIN_FRIEND,
        "Ami de Chocolutin",
        BadgeKind::Loyalty,
        "accueilli Chocolutin 24 jours",
        ["  /\\*", " (oo)", "[###]"],
    ),
    badge(
        "traveller",
        "Voyageur",
        BadgeKind::Common,
        [" .-. ", "|===|", "|___|"],
    ),
    badge(
        "riddle_1",
        "Première énigme",
        BadgeKind::Common,
        [" .-. ", "  .' ", "  .  "],
    ),
    badge(
        "riddle_10",
        "Dix énigmes",
        BadgeKind::Common,
        ["?   ?", " 10  ", "?   ?"],
    ),
    badge(
        "postman",
        "Facteur",
        BadgeKind::Common,
        [" .-. ", "|__|>", "  |  "],
    ),
    badge(
        "snowman",
        "Bonhomme de neige",
        BadgeKind::Common,
        [" _|_ ", " (o) ", "(   )"],
    ),
    badge(
        "first_bottle",
        "Bouteille à la mer",
        BadgeKind::Common,
        ["  _  ", " | | ", "~[_]~"],
    ),
    badge(
        "compass",
        "Boussole",
        BadgeKind::Common,
        ["  N  ", "W-o-E", "  S  "],
    ),
    in_season_two(badge(
        "first_harvest",
        "Première récolte",
        BadgeKind::Common,
        [" \\|/ ", " (_) ", "  v  "],
    )),
    in_season_two(badge(
        "thanks_rain",
        "Merci la pluie",
        BadgeKind::Common,
        ["(___)", " ' ' ", " \\|/ "],
    )),
    badge(
        "rainbow",
        "Arc-en-ciel",
        BadgeKind::Rare,
        [" ___ ", "/ _ \\", "|/ \\|"],
    ),
    badge(
        "shooting_star",
        "Étoile filante",
        BadgeKind::Rare,
        ["    *", " .*' ", "*'   "],
    ),
    badge(
        "backpacker",
        "Baroudeur",
        BadgeKind::Rare,
        [" .-. ", "/[_]\\", "\\___/"],
    ),
    in_season_two(badge(
        "green_thumb",
        "Main verte",
        BadgeKind::Rare,
        ["Y Y Y", "Y Y Y", "Y Y Y"],
    )),
    badge(
        "all_letters",
        "Lettres saison 1",
        BadgeKind::Epic,
        ["_____", "|\\_/|", "|___|"],
    ),
    in_season_two(badge(
        SEASON_TWO_LETTERS,
        "Lettres saison 2",
        BadgeKind::Epic,
        ["_____", "|\\_/|", "|_2_|"],
    )),
    badge(
        "all_objects",
        "Tous les objets",
        BadgeKind::Epic,
        ["_____", "|_$_|", "|___|"],
    ),
    badge(
        "all_riddles",
        "Toutes les énigmes",
        BadgeKind::Epic,
        ["?_?_?", "|???|", "|___|"],
    ),
    badge(
        "all_recipes",
        "Toutes les recettes",
        BadgeKind::Epic,
        [" ___ ", "(___)", " \\_/ "],
    ),
    in_season_two(badge(
        "full_potager",
        "Potager complet",
        BadgeKind::Epic,
        ["_____", "|o@:|", "|___|"],
    )),
    secret(
        "night_owl",
        "Oiseau de nuit",
        "ouvert entre minuit et 5 h",
        [" ___ ", "(o,o)", "{`\"`}"],
    ),
    secret(
        "early_bird",
        "Lève-tôt",
        "ouvert entre 5 h et 7 h",
        [" \\|/ ", "--O--", "_____"],
    ),
    secret(
        "star_hunter",
        "Chasseur d'étoiles",
        "3 étoiles filantes sans fermer weathr",
        ["*  * ", "  *  ", " *  *"],
    ),
    secret(
        "full_weather",
        "Collection complète",
        "tous les badges météo",
        [" _ _ ", "|\\|/|", "|___|"],
    ),
    secret(
        "patience",
        "Patience",
        "weathr ouvert 1 h d'affilée",
        [" ___ ", " \\:/ ", " /.\\ "],
    ),
    secret(
        "night_reading",
        "Lecture nocturne",
        "une lettre lue entre 22 h et 6 h",
        ["  ,  ", " |=| ", " |_| "],
    ),
    secret(
        "summer_holidays",
        "Grandes vacances",
        "boîte aux lettres pleine",
        [" _n_ ", "| | |", "|_|_|"],
    ),
    SAM_TRAIL,
    contribution(
        "sky_lookout",
        "Vigie du ciel",
        "a repéré les nuages pressés",
        [" .-. ", "(___)", "  \\o "],
    ),
    contribution(
        "time_master",
        "Maître du temps",
        "a mis le village à l'heure",
        ["\\___/", " )_( ", "/___\\"],
    ),
    contribution(
        "village_quill",
        "Plume du village",
        "a prêté sa plume au village",
        ["   //", "  // ", " /'  "],
    ),
    contribution(
        "village_creator",
        "Créateur du village",
        "a fait naître le village",
        [" *^* ", " /_\\ ", " |_| "],
    ),
    hinted(
        CHEATER,
        "Tricheur",
        BadgeKind::Demerit,
        "pris la main dans le sac",
        ["  ^  ", " /=\\ ", "(-_-)"],
    ),
];

pub fn collection(
    earned: &BTreeSet<String>,
    visibility: Visibility,
) -> impl Iterator<Item = &'static Badge> + '_ {
    BADGES.iter().filter(move |badge| {
        badge.kind != BadgeKind::Demerit && is_shown(badge, earned, visibility)
    })
}

pub fn collection_progress(earned: &BTreeSet<String>, visibility: Visibility) -> (usize, usize) {
    let shown: Vec<&Badge> = collection(earned, visibility).collect();
    let owned = shown
        .iter()
        .filter(|badge| earned.contains(badge.id))
        .count();
    (owned, shown.len())
}

pub fn is_shown(badge: &Badge, earned: &BTreeSet<String>, visibility: Visibility) -> bool {
    if earned.contains(badge.id) {
        return true;
    }
    if badge.season > visibility.season {
        return false;
    }
    if badge.only_in_december {
        return visibility.is_december;
    }
    !matches!(badge.kind, BadgeKind::Demerit | BadgeKind::Contribution)
}

pub fn weather_badges() -> impl Iterator<Item = &'static Badge> {
    BADGES
        .iter()
        .filter(|badge| badge.kind == BadgeKind::Weather)
}

pub fn weather_badge(condition: WeatherCondition) -> &'static str {
    match condition {
        WeatherCondition::Clear => "clear",
        WeatherCondition::PartlyCloudy => "partly_cloudy",
        WeatherCondition::Cloudy => "cloudy",
        WeatherCondition::Overcast => "overcast",
        WeatherCondition::Fog => "fog",
        WeatherCondition::Drizzle => "drizzle",
        WeatherCondition::Rain => "rain",
        WeatherCondition::FreezingRain => "freezing_rain",
        WeatherCondition::RainShowers => "rain_showers",
        WeatherCondition::Snow => "snow",
        WeatherCondition::SnowGrains => "snow_grains",
        WeatherCondition::SnowShowers => "snow_showers",
        WeatherCondition::Thunderstorm => "thunderstorm",
        WeatherCondition::ThunderstormHail => "thunderstorm_hail",
    }
}

pub fn find(id: &str) -> Option<&'static Badge> {
    BADGES.iter().find(|badge| badge.id == id)
}

pub fn name(id: &str) -> &'static str {
    find(id).map_or("?", |badge| badge.name)
}

pub fn is_time_master(user_name: Option<&str>) -> bool {
    is_listed(user_name, CONTRIBUTORS)
}

pub fn is_village_quill(user_name: Option<&str>) -> bool {
    is_listed(user_name, WRITERS)
}

pub fn is_village_creator(user_name: Option<&str>) -> bool {
    is_listed(user_name, CREATORS)
}

fn is_listed(user_name: Option<&str>, logins: &[&str]) -> bool {
    user_name.is_some_and(|name| logins.contains(&name.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECEMBER: Visibility = Visibility::new(true, Season::One);
    const JUNE: Visibility = Visibility::new(false, Season::One);

    #[test]
    fn test_every_badge_icon_is_three_lines_of_five_chars() {
        for badge in BADGES {
            assert!(
                badge.icon.iter().all(|line| line.chars().count() == 5),
                "{}",
                badge.id
            );
        }
    }

    #[test]
    fn test_cheater_badge_is_alone_in_its_family_and_out_of_the_collection() {
        let demerits: Vec<_> = BADGES
            .iter()
            .filter(|badge| badge.kind == BadgeKind::Demerit)
            .map(|badge| badge.id)
            .collect();
        assert_eq!(demerits, [CHEATER]);
        assert!(find(CHEATER).is_some_and(|badge| badge.hint.is_some()));
        let cheater = BTreeSet::from([CHEATER.to_string()]);
        assert!(collection(&cheater, JUNE).all(|badge| badge.id != CHEATER));
    }

    #[test]
    fn test_tier_follows_sam_cities_count() {
        let tiers: Vec<_> = [0, 1, 4, 5, 14, 15, 29, 30, 39, 40]
            .into_iter()
            .map(Tier::reached)
            .collect();
        assert_eq!(
            tiers,
            [
                None,
                Some(Tier::Chocolate),
                Some(Tier::Chocolate),
                Some(Tier::Bronze),
                Some(Tier::Bronze),
                Some(Tier::Silver),
                Some(Tier::Silver),
                Some(Tier::Gold),
                Some(Tier::Gold),
                Some(Tier::Platinum),
            ]
        );
    }

    #[test]
    fn test_crossed_tiers_are_the_new_ones_only() {
        assert_eq!(Tier::crossed(0, 1), [Tier::Chocolate]);
        assert_eq!(Tier::crossed(4, 5), [Tier::Bronze]);
        assert!(Tier::crossed(5, 5).is_empty());
        assert!(Tier::crossed(5, 6).is_empty());
        assert_eq!(Tier::crossed(0, 5), [Tier::Chocolate, Tier::Bronze]);
        assert_eq!(Tier::crossed(39, 40), [Tier::Platinum]);
    }

    #[test]
    fn test_sam_trail_line_shows_tier_and_next_one() {
        assert_eq!(sam_trail_line(0), None);
        assert_eq!(
            sam_trail_line(1).as_deref(),
            Some("Sur les traces de Sam · chocolat (1 ville, prochain palier\u{202F}: bronze à 5)")
        );
        assert_eq!(
            sam_trail_line(12).as_deref(),
            Some(
                "Sur les traces de Sam · bronze (12 villes, prochain palier\u{202F}: argent à 15)"
            )
        );
        assert_eq!(
            sam_trail_line(20).as_deref(),
            Some("Sur les traces de Sam · argent (20 villes, prochain palier\u{202F}: or à 30)")
        );
        assert_eq!(
            sam_trail_line(40).as_deref(),
            Some("Sur les traces de Sam · platine (40 villes)")
        );
    }

    #[test]
    fn test_first_tier_is_a_new_badge_then_new_tiers() {
        let chocolate = Award::sam_trail(Tier::Chocolate);
        assert!(!chocolate.is_new_tier());
        assert_eq!(chocolate.name(), "Sur les traces de Sam · chocolat");
        assert_eq!(
            chocolate.hint().as_deref(),
            Some("visité la même ville que Sam")
        );

        let bronze = Award::sam_trail(Tier::Bronze);
        assert!(bronze.is_new_tier());
        assert_eq!(bronze.name(), "Sur les traces de Sam · bronze");
        assert_eq!(bronze.hint().as_deref(), Some("5 villes de Sam visitées"));
    }

    #[test]
    fn test_plain_badge_award_keeps_its_name_and_hint() {
        let patience = Award::from(find("patience").unwrap());
        assert!(!patience.is_new_tier());
        assert_eq!(patience.name(), "Patience");
        assert_eq!(
            patience.hint().as_deref(),
            Some("weathr ouvert 1 h d'affilée")
        );
    }

    #[test]
    fn test_sam_trail_is_one_secret_badge() {
        let sam_trail = BADGES.iter().filter(|badge| badge.id == SAM_TRAIL.id);
        assert_eq!(sam_trail.count(), 1);
        assert!(find(SAM_TRAIL.id).is_some_and(|badge| badge.kind == BadgeKind::Secret));
    }

    fn row(kind: BadgeKind) -> Vec<&'static str> {
        BADGES
            .iter()
            .filter(|badge| badge.kind == kind)
            .map(|badge| badge.name)
            .collect()
    }

    #[test]
    fn test_rows_are_ordered_from_weather_to_secrets() {
        let titles: Vec<_> = KINDS.iter().map(BadgeKind::title).collect();
        assert_eq!(
            titles,
            [
                "Météo",
                "Fêtes",
                "Fidélité",
                "Commun",
                "Rares",
                "Épique",
                "Secrets",
                "Contribution",
                "Mauvais points",
            ]
        );
    }

    #[test]
    fn test_loyalty_keeps_only_the_streaks_and_visit_days() {
        assert!(
            BADGES
                .iter()
                .filter(|badge| badge.kind == BadgeKind::Loyalty)
                .all(|badge| badge.id.starts_with("streak_") || badge.id.starts_with("visit_"))
        );
        for id in ["streak_3", "streak_7", "streak_30"] {
            assert!(find(id).is_some_and(|badge| badge.kind == BadgeKind::Loyalty));
        }
    }

    #[test]
    fn test_common_row_holds_the_easiest_badges() {
        assert_eq!(
            row(BadgeKind::Common),
            [
                "Voyageur",
                "Première énigme",
                "Dix énigmes",
                "Facteur",
                "Bonhomme de neige",
                "Bouteille à la mer",
                "Boussole",
                "Première récolte",
                "Merci la pluie",
            ]
        );
    }

    #[test]
    fn test_backpacker_joins_the_rare_row() {
        assert_eq!(
            row(BadgeKind::Rare),
            ["Arc-en-ciel", "Étoile filante", "Baroudeur", "Main verte"]
        );
    }

    #[test]
    fn test_epic_row_collects_everything() {
        assert_eq!(
            row(BadgeKind::Epic),
            [
                "Lettres saison 1",
                "Lettres saison 2",
                "Tous les objets",
                "Toutes les énigmes",
                "Toutes les recettes",
                "Potager complet",
            ]
        );
    }

    #[test]
    fn test_streak_badges_follow_each_other_in_loyalty() {
        let streaks: Vec<_> = BADGES
            .iter()
            .filter(|badge| badge.id.starts_with("streak_"))
            .map(|badge| (badge.id, badge.kind == BadgeKind::Loyalty))
            .collect();
        assert_eq!(
            streaks,
            [
                ("streak_3", true),
                ("streak_7", true),
                ("streak_30", true),
                ("streak_60", true),
                ("streak_100", true),
                ("streak_365", true),
                ("streak_advent", true),
            ]
        );
        assert_eq!(find("streak_60").unwrap().name, "60 jours d'affilée");
        assert_eq!(find("streak_100").unwrap().name, "100 jours d'affilée");
        assert_eq!(find("streak_365").unwrap().name, "365 jours d'affilée");
    }

    #[test]
    fn test_visit_day_badges_come_after_the_streaks_in_loyalty() {
        let loyalty: Vec<_> = BADGES
            .iter()
            .filter(|badge| badge.kind == BadgeKind::Loyalty)
            .map(|badge| badge.name)
            .collect();
        assert_eq!(
            loyalty[loyalty.len() - 4..],
            [
                "365 jours d'affilée",
                "Habitué",
                "Pilier du village",
                "Ami de Chocolutin"
            ]
        );
        assert_eq!(find("visit_150").unwrap().name, "Habitué");
        assert_eq!(find("visit_365").unwrap().name, "Pilier du village");
    }

    #[test]
    fn test_candlemas_badge_is_a_fete() {
        let badge = find("candlemas").unwrap();
        assert_eq!(badge.name, "Chandeleur");
        assert!(badge.kind == BadgeKind::Holiday);
        assert!(badge.hint.is_none());
    }

    #[test]
    fn test_may_day_badge_is_a_fete() {
        let badge = find("may_day").unwrap();
        assert_eq!(badge.name, "1er mai");
        assert!(badge.kind == BadgeKind::Holiday);
        assert!(badge.hint.is_none());
    }

    #[test]
    fn test_is_listed_matches_exact_name() {
        assert!(is_listed(Some("Alex Martin"), &["Alex Martin"]));
    }

    #[test]
    fn test_is_listed_ignores_surrounding_whitespace() {
        assert!(is_listed(Some(" Alex Martin\n"), &["Alex Martin"]));
    }

    #[test]
    fn test_is_listed_rejects_other_name() {
        assert!(!is_listed(Some("Alex Martinez"), &["Alex Martin"]));
    }

    #[test]
    fn test_is_listed_rejects_missing_name() {
        assert!(!is_listed(None, &["Alex Martin"]));
        assert!(!is_listed(Some(""), &["Alex Martin"]));
    }

    #[test]
    fn test_time_master_is_out_of_reach_while_contributors_is_empty() {
        assert!(CONTRIBUTORS.is_empty());
        assert!(!is_time_master(Some("Alex Martin")));
        assert!(!is_time_master(Some("")));
        assert!(!is_time_master(None));
    }

    #[test]
    fn test_village_quill_goes_to_the_listed_writer() {
        assert!(is_village_quill(Some("bpisano")));
        assert!(is_village_quill(Some(" bpisano\n")));
        assert!(!is_village_quill(Some("Alex Martin")));
        assert!(!is_village_quill(Some("")));
        assert!(!is_village_quill(None));
    }

    #[test]
    fn test_village_creator_goes_to_the_listed_creator() {
        assert!(is_village_creator(Some("srussier-luna")));
        assert!(is_village_creator(Some(" srussier-luna\n")));
        assert!(!is_village_creator(Some("bpisano")));
        assert!(!is_village_creator(Some("")));
        assert!(!is_village_creator(None));
    }

    #[test]
    fn test_contribution_row_holds_the_badges_given_to_people() {
        assert_eq!(
            row(BadgeKind::Contribution),
            [
                "Vigie du ciel",
                "Maître du temps",
                "Plume du village",
                "Créateur du village"
            ]
        );
        assert!(
            BADGES
                .iter()
                .filter(|badge| badge.kind == BadgeKind::Contribution)
                .all(|badge| badge.hint.is_some())
        );
    }

    #[test]
    fn test_contribution_badges_leave_the_collection_unless_owned() {
        let none = BTreeSet::new();
        let owned = BTreeSet::from(["sky_lookout".to_string(), "village_quill".to_string()]);
        assert!(collection(&none, DECEMBER).all(|badge| badge.kind != BadgeKind::Contribution));
        assert_eq!(collection(&none, DECEMBER).count(), BADGES.len() - 10);
        assert_eq!(collection(&owned, DECEMBER).count(), BADGES.len() - 8);
        assert_eq!(collection_progress(&owned, DECEMBER), (2, BADGES.len() - 8));
        assert!(is_shown(find("village_quill").unwrap(), &owned, DECEMBER));
        assert!(!is_shown(find("time_master").unwrap(), &owned, DECEMBER));
    }

    #[test]
    fn test_chocolutin_friend_stays_hidden_outside_december_until_owned() {
        let december_only: Vec<_> = BADGES
            .iter()
            .filter(|badge| badge.only_in_december)
            .map(|badge| badge.id)
            .collect();
        assert_eq!(december_only, [CHOCOLUTIN_FRIEND]);
        let badge = find(CHOCOLUTIN_FRIEND).unwrap();
        let none = BTreeSet::new();
        assert!(!is_shown(badge, &none, JUNE));
        assert!(collection(&none, JUNE).all(|badge| badge.id != CHOCOLUTIN_FRIEND));
        assert_eq!(collection_progress(&none, JUNE), (0, BADGES.len() - 11));
    }

    #[test]
    fn test_season_two_badges_stay_hidden_until_season_two_starts() {
        let none = BTreeSet::new();
        let badge = find(SEASON_TWO_LETTERS).unwrap();
        let season_two = Visibility::new(false, Season::Two);
        assert!(!is_shown(badge, &none, JUNE));
        assert!(collection(&none, JUNE).all(|badge| badge.id != SEASON_TWO_LETTERS));
        assert!(is_shown(badge, &none, season_two));
        assert_eq!(
            collection_progress(&none, season_two),
            (0, collection_progress(&none, JUNE).1 + 5)
        );
        assert!(is_shown(find(SEASON_ONE_LETTERS).unwrap(), &none, JUNE));
    }

    #[test]
    fn test_potager_badges_stay_hidden_until_season_two_starts() {
        let none = BTreeSet::new();
        let season_two = Visibility::new(false, Season::Two);
        for id in [
            "first_harvest",
            "thanks_rain",
            "green_thumb",
            "full_potager",
        ] {
            let badge = find(id).unwrap();
            assert!(!is_shown(badge, &none, JUNE), "{id}");
            assert!(collection(&none, JUNE).all(|badge| badge.id != id));
            assert!(is_shown(badge, &none, season_two), "{id}");
            assert!(collection(&none, season_two).any(|badge| badge.id == id));
        }
    }

    #[test]
    fn test_chocolutin_friend_shows_in_december_even_when_not_owned() {
        let none = BTreeSet::new();
        assert!(is_shown(find(CHOCOLUTIN_FRIEND).unwrap(), &none, DECEMBER));
        assert_eq!(collection_progress(&none, DECEMBER), (0, BADGES.len() - 10));
    }

    #[test]
    fn test_owned_chocolutin_friend_shows_all_year() {
        let owned = BTreeSet::from([CHOCOLUTIN_FRIEND.to_string()]);
        assert!(is_shown(find(CHOCOLUTIN_FRIEND).unwrap(), &owned, JUNE));
        assert_eq!(collection_progress(&owned, JUNE), (1, BADGES.len() - 10));
    }
}
