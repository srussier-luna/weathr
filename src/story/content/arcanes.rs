use super::pocket_arcanes::{
    HEADING, INTRO_AFTER_CARD, INTRO_AFTER_ENDING, INTRO_CLOSING, INTRO_OPENING, POCKET_ARCANES,
};
use super::{MailContent, ReadContext, text};
use crate::overlay::{Frame, Line, View};
use std::cmp::Ordering;

pub const FIRST_NUMBER: usize = 1;
pub const SAMPLE_NUMBER: usize = 0;
/// The second season numbers its Arcanes on from the first: n° 22 is its first one.
pub const POCKET_FIRST_NUMBER: usize = FIRST_NUMBER + ARCANES.len();
const TIE_BREAKER: usize = 20;
const SAMPLE: &str = "Ceci est une Arcane d'exemple. Les vraies arriveront une à une, le soir.";
const ARCANE_FOOTER: &str = "[l] sommaire  [Echap] fermer";
const QUESTION_FOOTER: &str = "[1] [2] répondre  [l] sommaire  [Echap] fermer";
pub(super) const VARIANT: &str = "{VARIANTE}";

/// Which way an answer leans. The first season weighs Restore against Release, the second
/// Unfold against Contain; each pair leans toward its season's first or second ending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    Restore,
    Release,
    Unfold,
    Contain,
}

impl Lean {
    fn ending_index(self) -> usize {
        match self {
            Lean::Restore | Lean::Unfold => 0,
            Lean::Release | Lean::Contain => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    NewMythology,
    GodsRetirement,
}

pub(super) struct Closing {
    pub(super) lines: &'static [&'static str],
    pub(super) farewells: [&'static str; 2],
}

pub(super) enum Body {
    Letter(&'static [&'static str], [Lean; 2]),
    Closing([Closing; 2]),
}

pub struct Card {
    pub name: &'static str,
    pub(super) drawing: &'static [&'static str],
    pub(super) variants: Option<[&'static str; 2]>,
    pub(super) body: Body,
    pub(super) question: &'static str,
    pub(super) options: [&'static str; 2],
}

struct Season {
    first_number: usize,
    cards: &'static [Card; 21],
}

const SEASONS: [Season; 2] = [
    Season {
        first_number: FIRST_NUMBER,
        cards: &ARCANES,
    },
    Season {
        first_number: POCKET_FIRST_NUMBER,
        cards: &POCKET_ARCANES,
    },
];

fn season(number: usize) -> Option<&'static Season> {
    SEASONS.iter().find(|season| {
        (season.first_number..season.first_number + season.cards.len()).contains(&number)
    })
}

const INTRO: [&str; 6] = [
    "Bonsoir. Pardonne l'heure\u{202F}: le soir est la seule tournée qu'on m'a laissée.",
    "Je porte le courrier d'un Syndicat un peu particulier.",
    "Son règlement exige un témoin extérieur, sans préciser lequel. Tu as ramassé la carte.",
    "Vingt et une lettres, une par soir, à condition de répondre.",
    "Je ne lis jamais le courrier. Je sais seulement ce qu'il pèse.",
    "Avec mes respects, l'Arcano-Facteur.",
];
pub const ARCANES: [Card; 21] = [
    Card {
        name: "Le Bateleur",
        drawing: &[
            r" *                       *",
            r"      .--.",
            r"     / .. \_______________",
            r"     \ '' /     |_|  |_|",
            r"      '--'",
            r" *                       *",
        ],
        variants: None,
        body: Body::Letter(
            &[
                "Ce matin, j'ai voulu lancer le lever du soleil moi-même, comme avant.",
                "J'avais la baguette, le geste, le petit discours.",
                "Le soleil s'est levé sans moi, quatre minutes d'avance. Personne n'a applaudi. Personne n'a rien vu.",
                "À mon étal «\u{202F}Tout pour bien commencer\u{202F}», l'inventaire dit\u{202F}: «\u{202F}Commencements en stock\u{202F}: aucun.\u{202F}»",
                "On m'a volé, c'est la seule explication.",
                "J'ai porté plainte au Syndicat des Divinités Déclassées, dont je suis le membre n° 1.",
                "Le règlement réclame un témoin extérieur. Te voilà.",
                "J'ai lancé ma pièce pour décider. Elle est encore retombée sur la tranche.",
                "Le Bateleur, membre n° 1 (à jour de cotisation)",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Il me reste une clé, celle qui fait démarrer les choses. Je la garde, ou je la laisse sur l'étal\u{202F}?",
        options: ["Garde-la", "Laisse-la sur l'étal"],
    },
    Card {
        name: "La Papesse",
        drawing: &[
            r"          .^.",
            r"         (===)",
            r"         (===)",
            r"   .---------------.",
            r"   |\     (o)     /|",
            r"   | '-._______.-' |",
            r"   '---------------'",
        ],
        variants: Some([
            "Le Bateleur garde sa clé dans sa manche. Il dit que c'est sur ton avis.",
            "La clé du Bateleur a disparu de l'étal. Un enfant l'a récupérée. Il l'essaie sur toutes les portes.",
        ]),
        body: Body::Letter(
            &[
                "Chut. Je t'écris du vestiaire de la bibliothèque, entre deux manteaux.",
                VARIANT,
                "Cette nuit, j'ai fait l'inventaire de la voûte du Syndicat\u{202F}: vingt et une enveloppes scellées.",
                "Une par dieu, chacune avec un ordre de mission. Toutes portent le même sceau\u{202F}: un cercle fermé.",
                "Le Syndicat a voté qu'il voulait dire «\u{202F}zéro\u{202F}».",
                "Je n'ai pas voté. Je garde les secrets, je ne les interprète pas.",
                "Au-dessus de la porte de la voûte, il est gravé\u{202F}: «\u{202F}Ne s'ouvre que quand c'est fini.\u{202F}»",
                "Un détail, que je ne note nulle part\u{202F}: l'une des enveloppes est tiède.",
                "La Papesse, vestiaire, ticket n° 2",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "L'enveloppe tiède\u{202F}: je la garde contre moi, ou je la range avec les autres\u{202F}?",
        options: ["Garde-la contre toi", "Range-la avec les autres"],
    },
    Card {
        name: "L'Impératrice",
        drawing: &[
            r"           _",
            r"          ( `",
            r"           |",
            r"         \ | /",
            r"          \|/",
            r"      .---------.",
            r"       \_______/",
        ],
        variants: Some([
            "La Papesse garde l'enveloppe tiède contre elle. Elle dit que tu l'as voulu.",
            "La Papesse a rangé l'enveloppe tiède avec les autres. Elle chauffe toute l'étagère.",
        ]),
        body: Body::Letter(
            &[
                "Je vends des graines au poids, au marché couvert. Ça occupe les mains.",
                VARIANT,
                "Hier, pour ne pas perdre la main, j'ai semé un monde dans un pot de yaourt.",
                "Il a germé avant que je trouve l'arrosoir. Puis il a refusé mon eau.",
                "Poliment, je dois dire\u{202F}: il s'est penché de l'autre côté de l'arrosoir.",
                "Ce matin, au bout de la tige, il y avait une lune. Petite comme un pépin.",
                "Les mondes, je les ai trop bien semés, voilà le problème.",
                "Je l'apporterai jeudi à l'Auberge des Quatre Chemins, où se réunit le Syndicat. Tu verras bien.",
                "L'Impératrice, graines au poids",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je la plante dehors, ou je la rempote dans plus grand\u{202F}?",
        options: ["Plante-la dehors", "Rempote-la"],
    },
    Card {
        name: "L'Empereur",
        drawing: &[
            r"         *  .  *",
            r"       .         .",
            r"         *  '  *",
            r"    _/\__/\__/\__/\__/\_",
            r"    \                  /",
            r"     \________________/",
        ],
        variants: Some([
            "La plante de l'Impératrice pousse dehors, près du fossé. Elle ne demande rien.",
            "Le pot de l'Impératrice trône à l'auberge. Sa petite lune fait de l'ombre.",
        ]),
        body: Body::Letter(
            &[
                "Rapport de nuit, toit du parking, niveau 6. Quarante-deux voitures, comptées comme des étoiles.",
                "De minuit à l'aube, j'ai inspecté le ciel, constellation par constellation.",
                "Rien n'a bougé depuis mon départ. Pas d'un cheveu. C'est vexant.",
                "Les constellations, je les ai trop bien attachées. Je le consigne, à contrecœur.",
                "Une seule anomalie\u{202F}: une constellation neuve, en forme de cercle. Ce n'est pas moi qui l'ai posée.",
                VARIANT,
                "Le trésorier du Syndicat, l'ancien dieu des moissons, a relevé une coïncidence.",
                "Chacun de nous a démissionné le lendemain de sa dernière demande.",
                "Il trouve ça curieux. Moi aussi, à titre privé. Je te transmets pour information, témoin. Repos.",
                "L'Empereur, casquette réglementaire",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Ce soir, je redonne un ordre au ciel, ou je le regarde sans rien dire\u{202F}?",
        options: ["Donne un ordre", "Regarde"],
    },
    Card {
        name: "Le Pape",
        drawing: &[
            r"           .^.",
            r"          {===}",
            r"          {===}",
            r"    ,---.       _",
            r"   /_____\     (o)",
            r"      |         |\",
            r"      J         |/",
        ],
        variants: Some([
            "L'Empereur a crié un ordre au ciel. Une étoile a cligné, par politesse.",
            "L'Empereur a regardé le ciel sans un mot. Il dit que c'était reposant.",
        ]),
        body: Body::Letter(
            &[
                "Objets trouvés de la gare, guichet 5. Registre du jour, extrait\u{202F}:",
                "«\u{202F}Un geste\u{202F}: toucher du bois. Toujours en service. Propriétaire inconnu.\u{202F}»",
                "«\u{202F}Un vœu sur un cil, intact. Même mention.\u{202F}» J'en ai trois tiroirs pleins.",
                "Aussi trouvé\u{202F}: un parapluie qui ne s'ouvre qu'à l'intérieur. Je le garde.",
                "Les gens n'ont pas oublié nos gestes. Ils ont seulement oublié de nous les rendre.",
                VARIANT,
                "Le trésorier a vérifié son registre\u{202F}: la colonne «\u{202F}en attente\u{202F}» est vide depuis longtemps.",
                "Il y a une autre colonne. Personne ne la lit\u{202F}: elle est à droite.",
                "Si tu as perdu un geste, passe au guichet. On ne pose pas de questions.",
                "Le Pape, objets trouvés",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je réclame ces gestes au nom du Syndicat, ou je les laisse à qui s'en sert\u{202F}?",
        options: ["Réclame-les", "Laisse-les"],
    },
    Card {
        name: "L'Amoureux",
        drawing: &[
            r"    .--.    .--.",
            r"   /    \  /    \",
            r"   \    /><\    /",
            r"    '--'    '--'",
            r"        o   o",
            r"         \ /",
            r"         / \",
        ],
        variants: Some([
            "Le Pape a réclamé ses gestes. Personne n'a compris, mais on a touché du bois.",
            "Le Pape a laissé les gestes à leurs propriétaires. Ils leur vont bien.",
        ]),
        body: Body::Letter(
            &[
                "Je vends des rubans au mètre. On me demande surtout du gros-grain.",
                VARIANT,
                "Hier soir, à l'auberge, deux inconnus se sont assis à la même table.",
                "Ils ont parlé du temps, puis d'autre chose, puis se sont quittés bons amis.",
                "J'avais mon fil et mes ciseaux. Je n'ai servi à rien. Tu aurais aimé voir ça.",
                "Mes ciseaux, de toute façon, ne coupent plus que les ombres.",
                "La patronne, l'ancienne déesse des carrefours, m'a montré sa vieille carte des routes.",
                "Un des carrefours n'a pas de nom. «\u{202F}Un passage\u{202F}», dit-elle. Rien de plus.",
                "Au fond d'un tiroir, elle garde la plus vieille nappe du Syndicat, toute déchirée.",
                "L'Amoureux, mercerie, rayon rubans",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "La vieille nappe\u{202F}: j'en fais des rubans pour tout le monde, ou je la recouds\u{202F}?",
        options: ["Fais des rubans", "Recouds-la"],
    },
    Card {
        name: "Le Chariot",
        drawing: &[
            r"              *~~~~~",
            r"    .----------------.",
            r"    |  ____________  |",
            r"    | |            | |",
            r"    |(O)----------(O)|",
            r"    '--'          '--'",
        ],
        variants: Some([
            "La vieille nappe est partie en rubans. J'en ai noué un à mon rétroviseur.",
            "La nappe du Syndicat est recousue. Les taches d'ambroisie sont d'origine.",
        ]),
        body: Body::Letter(
            &[
                "Dernière navette de l'observatoire, 23 h 40. Personne à bord, comme d'habitude.",
                "Dans le virage du col, une comète égarée. J'ouvre la portière\u{202F}: «\u{202F}Je te ramène\u{202F}?\u{202F}»",
                "Elle connaissait la route. Elle est partie devant.",
                "Mes deux chevaux d'autrefois sont devenus mes deux phares. Le gauche faiblit. Il boude.",
                VARIANT,
                "En redescendant, j'ai doublé le facteur du soir, sur son balai. Tu le connais.",
                "Je lui ai proposé de monter. Refus poli, comme toujours\u{202F}: «\u{202F}Merci. J'ai encore un passage à faire.\u{202F}»",
                "Il n'est pas du Syndicat\u{202F}: il n'a jamais démissionné. Je ne sais pas qui lui paie ses heures.",
                "Le Chariot, navette de nuit",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je lui propose encore de le conduire, ou je le laisse voler seul\u{202F}?",
        options: ["Propose encore", "Laisse-le voler"],
    },
    Card {
        name: "La Justice",
        drawing: &[
            r"             _",
            r"      ______( )______",
            r"      |      |      |",
            r"      |      |    [===]",
            r"    \___/    |   \_____/",
            r"           __|__",
        ],
        variants: Some([
            "Le Chariot a encore proposé de conduire le facteur. Refus poli, consigné.",
            "Le Chariot laisse le facteur voler seul. Il le suit des phares, de loin.",
        ]),
        body: Body::Letter(
            &[
                "Audience du jeudi, arrière-salle de l'auberge. Affaire Syndicat contre Oubli.",
                VARIANT,
                "L'accusé ne s'est pas présenté. Faute d'adresse, il n'a jamais été convoqué.",
                "J'ai ordonné l'ouverture des enveloppes. La Papesse a refusé, règlement en main\u{202F}:",
                "«\u{202F}Une enveloppe ne s'ouvre que quand c'est fini.\u{202F}» Donc ce n'est pas fini. Reste à savoir pour qui.",
                "Vingt enveloppes sont froides. Une seule est tiède.",
                "Ma balance, posée vide sur la table, est restée parfaitement droite.",
                "Le reste de la semaine, je juge les confitures à la foire. Même rigueur.",
                "Témoin, ta présence a été notée. Ton avis le sera aussi.",
                "La Justice, présidente de séance",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je classe l'affaire faute de coupable, ou je condamne l'Oubli par défaut\u{202F}?",
        options: ["Classe l'affaire", "Condamne l'Oubli"],
    },
    Card {
        name: "L'Hermite",
        drawing: &[
            r"   ______________",
            r"                 |",
            r"               .-+-.",
            r"               | * |",
            r"               |   |",
            r"               '---'",
        ],
        variants: Some([
            "L'affaire de l'Oubli est classée. La Justice est retournée à ses confitures.",
            "L'Oubli a été condamné par défaut. Personne ne sait où envoyer l'amende.",
        ]),
        body: Body::Letter(
            &[
                "Je fais toujours ma tournée de réverbères, avec ma lanterne et ma perche.",
                VARIANT,
                "La ville est passée à l'automatique. Chaque lampe s'allume juste avant moi.",
                "Hier, je suis monté allumer la dernière étoile à la main, comme autrefois.",
                "Elle brillait déjà. Elle avait appris toute seule, à force de me regarder.",
                "Dans mon carnet, chaque ligne finit pareil\u{202F}: «\u{202F}n'a plus besoin de moi\u{202F}».",
                "Je l'écris en appuyant fort sur le crayon.",
                "Cette nuit, une lumière est passée au ras des toits, assise sur un balai.",
                "Le facteur du soir. Je l'ai connu quand il avait encore un titre.",
                "L'Hermite, allumeur, en tournée",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je garde ma lanterne allumée, ou je la souffle pour mieux voir\u{202F}?",
        options: ["Garde-la allumée", "Souffle-la"],
    },
    Card {
        name: "La Roue de Fortune",
        drawing: &[
            r"       [] [] [] []",
            r"      .-----------.",
            r"     / \    |    / \",
            r"    |   \   |   /   |",
            r"    |----- (o) -----|",
            r"     \   /  |  \   /",
            r"      '-----------'",
        ],
        variants: Some([
            "L'Hermite garde sa lanterne allumée. On la voit du haut de ma roue.",
            "L'Hermite a soufflé sa lanterne. Il dit qu'on voit mieux les autres.",
        ]),
        body: Body::Letter(
            &[
                "Approchez\u{202F}! Pardon, l'habitude. Je tiens la grande roue de la fête foraine.",
                VARIANT,
                "Hier soir, elle s'est arrêtée. Toutes les nacelles en haut, en même temps.",
                "Le mécanicien dit que c'est impossible. Il a raison, et pourtant.",
                "Elle n'est pas en panne. Elle a fini son tour, voilà tout.",
                "Je l'ai dit au Syndicat. Ils ont ri\u{202F}: un cercle, ça ne finit pas, paraît-il.",
                "À mon stand, chaque ticket gagne le même lot\u{202F}: un autre ticket.",
                "Le trésorier a tout recompté, à ma demande\u{202F}: pas une démission sans une dernière demande la veille.",
                "Vingt sur vingt. Il trouve ça trop rond.",
                "La Roue de Fortune, manège n° 10",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je relance la roue, ou je la laisse arrêtée là-haut\u{202F}?",
        options: ["Relance-la", "Laisse-la là-haut"],
    },
    Card {
        name: "La Force",
        drawing: &[
            r"         .-.   .-.",
            r"        (   `-'   )",
            r"         '-'   '-'",
            r"       ,,,,,,,,,,,",
            r"      { (o)   (o) }",
            r"       {   \_/   }",
            r"        '''''''''",
        ],
        variants: Some([
            "La grande roue tourne de nouveau. Mes bêtes la regardent sans comprendre.",
            "La grande roue est arrêtée en haut. Mes bêtes y dorment, c'est plus calme.",
        ]),
        body: Body::Letter(
            &[
                "Je vis dans un deux-pièces avec le premier vent, le premier orage et un dragon grand comme un chat.",
                "Le dragon ne mange que des tartines brûlées.",
                VARIANT,
                "Hier, j'ai appelé l'orage pour sa sortie du soir. Il n'est pas venu.",
                "Il était déjà dehors. Il a fait son travail tout seul, puis il est rentré sécher sur le radiateur.",
                "Sans laisse. Sans moi.",
                "La nuit, mes bêtes se mettent à la fenêtre et suivent le balai du facteur.",
                "Lui s'arrête devant chaque porte du village. Même la tienne. Il compte.",
                "La Force, gardienne, troisième étage",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je laisse la porte ouverte, ou je leur remets leur collier\u{202F}?",
        options: ["Laisse la porte ouverte", "Remets les colliers"],
    },
    Card {
        name: "Le Pendu",
        drawing: &[
            r"  =================",
            r"         |",
            r"        _|_",
            r"       / | \",
            r"         |",
            r"        ( )",
        ],
        variants: Some([
            "La porte de la Force est restée ouverte. Un petit dragon dort sur ma branche.",
            "Les bêtes de la Force ont repris leur collier. D'ici, je vois leurs laisses.",
        ]),
        body: Body::Letter(
            &[
                "Je t'écris la tête en bas, pendu par un pied à ma branche. Ça ne gêne pas.",
                VARIANT,
                "Je ne suis jamais redescendu, et je n'ai jamais signé de démission.",
                "Je suis le seul. Ça laisse du temps pour relire.",
                "Au mur de l'auberge, la devise du Syndicat\u{202F}: «\u{202F}On ne nous demande plus rien.\u{202F}»",
                "Vue d'ici, la tête en bas, elle dit autre chose\u{202F}: «\u{202F}On n'a plus rien à nous demander.\u{202F}»",
                "À l'assemblée, ils ont dit que j'avais le sang à la tête.",
                "Autre chose\u{202F}: dans le jeu de cartes du Syndicat, il en manque une.",
                "Celle qui n'a pas de numéro. Elle est chez toi, je crois.",
                "Le Pendu, branche du milieu",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je reste ici, ou je redescends\u{202F}?",
        options: ["Reste là-haut", "Redescends"],
    },
    Card {
        name: "L'Arcane sans nom",
        drawing: &[
            r"     |    _____",
            r"     |    \   /",
            r"     |     \ /",
            r"     |     / \",
            r"     |    /___\",
            r"    _|_",
        ],
        variants: Some([
            "Le Pendu est toujours sur sa branche. On passe à côté, par respect.",
            "Le Pendu est redescendu. Il marche un peu de travers, ça lui passera.",
        ]),
        body: Body::Letter(
            &[
                "Au marché, c'est moi qui dis «\u{202F}on ferme\u{202F}». Puis je baisse les rideaux.",
                VARIANT,
                "Tu aurais vu l'assemblée, jeudi\u{202F}: tout le monde s'agitait. Pas moi.",
                "Je leur ai dit\u{202F}: «\u{202F}Ceci n'est pas une fin, et les fins, je m'y connais.\u{202F}»",
                "«\u{202F}Une fin, ça sent la poussière. Ici, ça sent le travail rendu.\u{202F}» Ils ont changé de sujet.",
                "Je balaie la fin du marché avec un balai sans paille, un manche nu.",
                "La paille, je l'ai prêtée au facteur du soir il y a longtemps, pour qu'il finisse sa tournée.",
                "Il ne l'a jamais rendue. Il n'a jamais fini.",
                "L'Arcane sans nom (inutile de chercher)",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Le vieux manche\u{202F}: je le garde en souvenir, ou je le donne pour chauffer l'auberge\u{202F}?",
        options: ["Garde-le", "Brûle-le à l'auberge"],
    },
    Card {
        name: "La Tempérance",
        drawing: &[
            r"     ___",
            r"    /   \__",
            r"    |     ~~~~.     ___",
            r"    \___/     :    /   \",
            r"              '.   |   |",
            r"                   \___/",
        ],
        variants: Some([
            "Le vieux manche est accroché au-dessus de mon comptoir. Personne n'y touche.",
            "Le vieux manche a chauffé l'auberge hier. Il a brûlé bleu, puis plus rien.",
        ]),
        body: Body::Letter(
            &[
                "Je sers au comptoir de l'auberge. Je mélange, je dose, j'essuie.",
                VARIANT,
                "Pour la caisse du Syndicat, j'ai voulu changer du plomb en or.",
                "J'ai obtenu du plomb, mais content. Le trésorier l'a refusé quand même.",
                "Puis il a lu, pour la première fois, la colonne de droite de son registre\u{202F}: «\u{202F}exaucées\u{202F}».",
                "Vingt dernières demandes. Toutes exaucées.",
                "La vingt et unième ligne est vide. Il l'a regardée longtemps.",
                "Ce soir, j'ai versé l'eau de la vieille cruche dans une nouvelle.",
                "Elle n'a pas touché l'air. Rien ne se perd. Ça passe ailleurs, c'est tout.",
                "La Tempérance, au comptoir",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je laisse l'eau dans la nouvelle cruche, ou je reverse tout dans la vieille\u{202F}?",
        options: [
            "Laisse l'eau dans la nouvelle",
            "Reverse tout dans la vieille",
        ],
    },
    Card {
        name: "Le Diable",
        drawing: &[
            r"       \)       (/",
            r"        \\_____//",
            r"         .-----.",
            r"        / ~~~~~ \",
            r"       /_________\",
            r"    oO=oO=oO=oO=oO",
        ],
        variants: Some([
            "L'eau est restée dans la nouvelle cruche. Pas une goutte renversée.",
            "La Tempérance a tout reversé dans la vieille cruche. Ça a débordé un peu.",
        ]),
        body: Body::Letter(
            &[
                "Je vends la dernière part, à la pâtisserie du coin. Personne n'y résiste.",
                VARIANT,
                "Jeudi, j'ai fait au Syndicat une petite proposition, rien de grave.",
                "Écrire nous-mêmes quelques demandes, les signer d'un autre nom, et se remettre au travail.",
                "L'assemblée a hésité. C'était délicieux.",
                "Cette nuit, j'en ai posté trois. Au matin, elles étaient revenues.",
                "Tamponnées d'un cercle\u{202F}: «\u{202F}déjà exaucée\u{202F}». Elles étaient fausses, pourtant.",
                "Je préfère qu'on me demande. Être utile, c'est autre chose.",
                "J'en ai gardé une pour toi. Il ne manque que ta signature.",
                "Le Diable, chaîne en trombones (je l'enlève quand je veux)",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Tu signes ma demande, ou tu en fais un avion\u{202F}?",
        options: ["Je signe", "J'en fais un avion"],
    },
    Card {
        name: "La Maison Dieu",
        drawing: &[
            r"           ^^^",
            r"          (___)",
            r"        .---/---.",
            r"        |  /    |",
            r"        |  \    |",
            r"        |   /   |",
            r"        '--/----'",
        ],
        variants: Some([
            "Ta signature est sur la fausse demande. Cette nuit, elle a mieux tenu que mes murs.",
            "Ton avion de papier s'est posé sur mon chantier. Je l'ai punaisé au mur.",
        ]),
        body: Body::Letter(
            &[
                "Chef de chantier. Je répare les toits du quartier, un par un, sans échelle.",
                VARIANT,
                "Cette nuit, la foudre a frappé la voûte des enveloppes.",
                "Elle n'est pas tombée\u{202F}: elle est montée, du sol vers le ciel. Je l'ai vue faire.",
                "La voûte s'est fendue du sol jusqu'en haut. Rien d'autre n'a bougé.",
                "Les vingt enveloppes froides ont le sceau fendu. Elles sont prêtes.",
                "Ne t'inquiète pas\u{202F}: j'avais prévu la fissure. C'est moi qui ai bâti la voûte.",
                "Elle ne devait s'ouvrir que quand tout serait livré.",
                "L'enveloppe tiède est intacte. Pas de nom dessus. Juste le dessin d'une porte.",
                "La Maison Dieu, architecte (toitures, voûtes, cieux)",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je laisse la fissure ouverte, ou je répare la voûte\u{202F}?",
        options: ["Laisse-la ouverte", "Répare la voûte"],
    },
    Card {
        name: "L'Étoile",
        drawing: &[
            r"        \  |  /",
            r"      --- (*) ---",
            r"        /  |  \",
            r"          ___",
            r"         (   )__.",
            r"          \_/   :",
            r"                '",
        ],
        variants: Some([
            "Par la fissure de la voûte, on voit une étoile. La mienne, je crois.",
            "La voûte est réparée. La fissure revient chaque nuit, un peu plus fine.",
        ]),
        body: Body::Letter(
            &[
                "Je trie les vœux sans adresse, au fond du bureau de poste. Service de nuit.",
                VARIANT,
                "Cette nuit, j'en ai compté trois cent douze. Tous adressés à «\u{202F}personne\u{202F}».",
                "Au matin, chacun était exaucé. Par celui qui l'avait fait, en général.",
                "Une dame voulait une lettre de son frère. Elle a fini par lui écrire.",
                "Ces vœux, c'est le facteur du soir qui me les apporte. Il ne les lit pas.",
                "Il s'arrête devant chaque porte du village. Hier, il m'a dit\u{202F}: «\u{202F}Il en reste une.\u{202F}»",
                "Une porte, j'imagine. Il n'a pas précisé.",
                "Ma cruche verse de la lumière. Les gens la prennent pour des veilleuses.",
                "L'Étoile, tri des vœux, guichet du fond",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Et toi\u{202F}? Tu fais un vœu, ou tu gardes ta pièce\u{202F}?",
        options: ["Je fais un vœu", "Je garde ma pièce"],
    },
    Card {
        name: "La Lune",
        drawing: &[
            r"        _..",
            r"      .' .'",
            r"     (  (    .--.",
            r"      '. '._(    ).",
            r"        ''-(_______)",
            r"     |^|         |^|",
            r"     | |         | |",
        ],
        variants: Some([
            "Ton vœu est arrivé chez moi cette nuit. Je ne l'ai pas lu, c'est la règle.",
            "Tu as gardé ta pièce. Elle brille dans tes rêves, je l'ai vue passer.",
        ]),
        body: Body::Letter(
            &[
                "Équipe de nuit, fabrique de nuages. Ils sortent déjà en forme de moutons.",
                VARIANT,
                "Entre deux machines, j'ai rangé les archives des rêves.",
                "Tout au fond, une boîte plus vieille que les autres\u{202F}: le premier rêve des dieux.",
                "Ils l'ont fait tous ensemble, la même nuit, quand le monde était neuf.",
                "On y voit un monde qui se réveille sans nous et prépare tout seul son petit-déjeuner.",
                "Personne ne nous appelle. Et dans le rêve, nous sommes contents.",
                "Dernière image\u{202F}: une porte, avec un balai appuyé contre.",
                "Le rêve est signé d'un cercle fermé. Le même que sur les enveloppes.",
                "La Lune, équipe de nuit",
            ],
            [Lean::Release, Lean::Restore],
        ),
        question: "Je lâche ce rêve dans les nuages de demain, ou je le range aux archives\u{202F}?",
        options: ["Lâche-le", "Range-le"],
    },
    Card {
        name: "Le Soleil",
        drawing: &[
            r"         \  |  /",
            r"       --  ( )  --",
            r"         /  |  \",
            r"       .---------.",
            r"      ( o  (_)  o )",
            r"       '---------'",
        ],
        variants: Some([
            "Les nuages de ce matin avaient une drôle de forme. Celle d'un rêve, à peu près.",
            "Le vieux rêve est rangé aux archives. Je l'ai relu sous la lampe, à l'ancienne.",
        ]),
        body: Body::Letter(
            &[
                "Projectionniste dans un petit cinéma. Je règle la lumière, encore.",
                VARIANT,
                "Je suis le doyen\u{202F}: j'ai ouvert mon enveloppe en premier. Le sceau fendu a cédé sans forcer.",
                "Dedans, une seule phrase, de ma propre écriture\u{202F}:",
                "«\u{202F}Éclaire-les jusqu'à ce qu'ils aient leurs lampes. Ensuite, repose-toi.\u{202F}»",
                "Les autres ont ouvert la leur. Chacun a sa phrase, et toutes finissent par «\u{202F}Ensuite, repose-toi.\u{202F}»",
                "Le cercle ne voulait pas dire «\u{202F}zéro\u{202F}». Il voulait dire «\u{202F}accompli\u{202F}».",
                "On ne nous a pas oubliés. On a fini. Ce n'est pas pareil, il faut s'y faire.",
                "Reste l'enveloppe tiède. Dessus, on lit\u{202F}: «\u{202F}Dernier passage. À remettre.\u{202F}»",
                "Le Soleil, cabine de projection",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Je rallume le projecteur pour eux, ou j'éteins et je prends ma journée\u{202F}?",
        options: ["Rallume", "Prends ta journée"],
    },
    Card {
        name: "Le Jugement",
        drawing: &[
            r"   ,=========.",
            r"  ((=========))====<",
            r"   '========='",
            r"     |~~~~~|",
            r"     |_____|",
            r"   [\/] [\/] [\/]",
        ],
        variants: Some([
            "Le Soleil a rallumé son projecteur. Ma convocation s'est lue sans lampe.",
            "Le Soleil a pris sa journée. J'ai lu ma convocation à la bougie.",
        ]),
        body: Body::Letter(
            &[
                "J'annonce les trains en gare. Mon clairon ne sonne que les noms.",
                VARIANT,
                "Hier soir, j'ai fait l'appel final du Syndicat. Vingt noms, vingt fois «\u{202F}mission accomplie\u{202F}».",
                "Il restait une ligne sur ma liste. Un seul dieu encore en fonction\u{202F}:",
                "le dieu des passages, des seuils et des correspondances.",
                "C'est lui qui t'apporte ces lettres. Il attend quelqu'un à qui remettre son dernier passage.",
                "Le règlement dit\u{202F}: «\u{202F}le témoin\u{202F}». Donc toi.",
                "Ç'aurait pu être n'importe qui. C'est tombé sur toi, ce n'est pas pareil.",
                "Il y a vingt-deux cartes. La dernière n'a pas de numéro. Tu l'as.",
                "Le Jugement, voie 20",
            ],
            [Lean::Restore, Lean::Release],
        ),
        question: "Dernier avis, témoin\u{202F}: le Syndicat reprend du service, ou signe sa retraite\u{202F}?",
        options: ["Reprendre du service", "Signer la retraite"],
    },
    Card {
        name: "Le Monde",
        drawing: &[
            r"      .-~~~~~~~-.",
            r"    .'   .---.   '.",
            r"   (     |   |  /  )",
            r"   (     |  o| /   )",
            r"    '.   |___|#   .'",
            r"      '-~~~~~~~-'",
        ],
        variants: Some([
            "Le Syndicat a voté la reprise, sur ton avis. Le café était froid.",
            "Le Syndicat a signé sa retraite, sur ton avis. Personne n'a pleuré. Presque.",
        ]),
        body: Body::Closing([
            Closing {
                lines: &[
                    "Bonsoir. C'est la dernière lettre que je t'apporte sous ce nom-là.",
                    VARIANT,
                    "Un vote, c'est une chose. Tes vingt avis en sont une autre\u{202F}: je les ai pesés.",
                    "Ils penchent vers le haut. Sans le savoir, tu m'as rendu mon dernier passage.",
                    "La porte des dieux s'est rouverte. Elle grince un peu, c'est normal.",
                    "Ce soir, l'Hermite rallume une étoile à la main. La Roue de Fortune triche un peu, en bien.",
                    "Moi, je retrouve un pouvoir\u{202F}: ouvrir n'importe quelle porte, une fois par nuit.",
                    "Le trésorier a déjà noté\u{202F}: «\u{202F}Demandes reçues ce matin\u{202F}: trois. Ça recommence.\u{202F}»",
                    "Je ne dirai pas si c'est une bonne nouvelle. Ce n'est pas mon rôle.",
                    "L'Arcano-Facteur, dieu des passages, des seuils et des correspondances",
                ],
                farewells: [
                    "Garde-la. Si une porte te résiste, pose la carte devant. Je passerai.",
                    "Dans l'herbe, alors. Quelqu'un d'autre la trouvera. Je repasserai, moi aussi.",
                ],
            },
            Closing {
                lines: &[
                    "Bonsoir. C'est la dernière lettre que je t'apporte sous ce nom-là.",
                    VARIANT,
                    "Un vote, c'est une chose. Tes vingt avis en sont une autre\u{202F}: je les ai pesés.",
                    "Ils penchent vers le dehors. L'enveloppe tiède est à toi, maintenant.",
                    "Dedans, rien de magique\u{202F}: l'habitude de tenir une porte pour qui passe.",
                    "Les autres choisissent leur vie. Le trésorier reste comptable\u{202F}: il aime les colonnes.",
                    "L'auberge reste ouverte. Le Pendu viendra un jeudi.",
                    "Je garde mon balai et je rends mon titre. Je vais voir ce qu'il y a après les seuils.",
                    "Le ciel sera un peu plus ordinaire. Je ne sais pas si c'est mieux.",
                    "L'Arcano-Facteur, ancien dieu des passages, des seuils et des correspondances",
                ],
                farewells: [
                    "Garde-la. Elle ne fait rien. C'est très bien, une carte qui ne fait rien.",
                    "Dans l'herbe, alors. Je ne serai plus là pour la livrer. Quelqu'un passera bien.",
                ],
            },
        ]),
        question: "La carte sans numéro\u{202F}: tu la gardes, ou tu la reposes dans l'herbe pour qui passera\u{202F}?",
        options: ["Je la garde", "Je la repose dans l'herbe"],
    },
];

fn card(number: usize) -> Option<&'static Card> {
    let season = season(number)?;
    season.cards.get(number - season.first_number)
}

fn answer_index(answers: &[u8], number: usize) -> Option<usize> {
    let answer = *answers.get(number.checked_sub(FIRST_NUMBER)?)?;
    usize::from(answer)
        .checked_sub(1)
        .filter(|index| *index < 2)
}

fn lean(answers: &[u8], number: usize) -> Option<Lean> {
    match card(number)?.body {
        Body::Letter(_, leans) => Some(leans[answer_index(answers, number)?]),
        Body::Closing(_) => None,
    }
}

/// Index of the ending the answers of a season lean toward: more first-ending answers than
/// second-ending ones → 0, fewer → 1, a tie → the side of its twentieth answer.
fn ending_index(answers: &[u8], season: &Season) -> usize {
    let sides: Vec<usize> = (season.first_number..season.first_number + season.cards.len())
        .filter_map(|number| lean(answers, number))
        .map(Lean::ending_index)
        .collect();
    let first = sides.iter().filter(|side| **side == 0).count();
    match first.cmp(&(sides.len() - first)) {
        Ordering::Greater => 0,
        Ordering::Less => 1,
        Ordering::Equal => {
            lean(answers, season.first_number + TIE_BREAKER - 1).map_or(1, Lean::ending_index)
        }
    }
}

pub fn ending(answers: &[u8]) -> Ending {
    match ending_index(answers, &SEASONS[0]) {
        0 => Ending::NewMythology,
        _ => Ending::GodsRetirement,
    }
}

pub fn title(number: usize) -> String {
    match season(number).zip(card(number)) {
        Some((season, card)) if season.first_number == POCKET_FIRST_NUMBER => format!(
            "Arcane de poche n° {} · {}",
            number - season.first_number + 1,
            card.name
        ),
        Some((_, card)) => format!("Arcane n° {number} · {}", card.name),
        None => format!("Arcane n° {number}"),
    }
}

/// The Arcano-Facteur's words before the second season, shaped by how the first one ended.
fn pocket_intro(answers: &[u8]) -> Vec<Line> {
    let card_kept = answer_index(answers, POCKET_FIRST_NUMBER - 1).unwrap_or(0);
    let mut lines: Vec<Line> = HEADING
        .iter()
        .map(|line| Line::Centered(line.to_string()))
        .collect();
    lines.push(Line::Blank);
    lines.extend(
        [
            INTRO_OPENING,
            INTRO_AFTER_ENDING[ending(answers) as usize],
            INTRO_AFTER_CARD[card_kept],
        ]
        .into_iter()
        .chain(INTRO_CLOSING)
        .map(text),
    );
    lines
}

impl Card {
    fn lines_for(
        &self,
        number: usize,
        answers: &[u8],
    ) -> (&'static [&'static str], Option<[&'static str; 2]>) {
        match &self.body {
            Body::Letter(lines, _) => (*lines, None),
            Body::Closing(closings) => {
                let index = season(number).map_or(0, |season| ending_index(answers, season));
                let closing = &closings[index];
                (closing.lines, Some(closing.farewells))
            }
        }
    }

    fn compose(&self, number: usize, answers: &[u8]) -> (Vec<Line>, &'static str) {
        let mut lines = Vec::new();
        if number == FIRST_NUMBER {
            lines.extend(INTRO.iter().map(|line| text(*line)));
            lines.push(Line::Blank);
        } else if number == POCKET_FIRST_NUMBER {
            lines.extend(pocket_intro(answers));
            lines.push(Line::Blank);
        }
        lines.extend(
            self.drawing
                .iter()
                .map(|row| Line::Preformatted(row.to_string())),
        );
        let variant = self
            .variants
            .zip(answer_index(answers, number - 1))
            .map(|(variants, index)| variants[index]);
        let (body, farewells) = self.lines_for(number, answers);
        for line in body {
            if *line == VARIANT {
                lines.extend(variant.map(text));
            } else {
                lines.push(text(*line));
            }
        }
        lines.extend([
            Line::Blank,
            text(format!("Question\u{202F}: {}", self.question)),
        ]);
        let footer = match answer_index(answers, number) {
            Some(index) => {
                lines.push(text(format!("Ta réponse\u{202F}: {}", self.options[index])));
                if let Some(farewells) = farewells {
                    lines.extend([Line::Blank, text(farewells[index])]);
                }
                ARCANE_FOOTER
            }
            None => {
                lines.push(text(format!(
                    "[1] {}   [2] {}",
                    self.options[0], self.options[1]
                )));
                QUESTION_FOOTER
            }
        };
        (lines, footer)
    }
}

pub struct Arcane {
    number: usize,
}

impl Arcane {
    pub fn new(number: usize) -> Self {
        Self { number }
    }
}

impl MailContent for Arcane {
    fn compose(&self, ctx: &ReadContext) -> View {
        let (lines, footer) = match card(self.number) {
            Some(card) => card.compose(self.number, ctx.progress.arcane_answers()),
            None => (vec![text(SAMPLE)], ARCANE_FOOTER),
        };
        View {
            title: title(self.number),
            lines,
            footer: footer.to_string(),
            frame: Frame::StarryNight,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX_COLUMNS: usize = 100;
    const LAST_NUMBER: usize = FIRST_NUMBER + 20;

    fn leaning(lean: Lean) -> Vec<u8> {
        (FIRST_NUMBER..LAST_NUMBER)
            .map(|number| match card(number).unwrap().body {
                Body::Letter(_, leans) => {
                    leans.iter().position(|each| *each == lean).unwrap() as u8 + 1
                }
                Body::Closing(_) => unreachable!(),
            })
            .collect()
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|line| match line {
                Line::Text(text) | Line::Preformatted(text) | Line::Centered(text) => text.clone(),
                Line::Rule | Line::Blank => String::new(),
            })
            .collect()
    }

    fn bodies(card: &Card) -> Vec<&'static [&'static str]> {
        match &card.body {
            Body::Letter(lines, _) => vec![*lines],
            Body::Closing(closings) => closings.iter().map(|closing| closing.lines).collect(),
        }
    }

    #[test]
    fn test_there_are_twenty_one_arcanes_and_only_the_last_one_closes() {
        assert_eq!(ARCANES.len(), 21);
        for number in FIRST_NUMBER..LAST_NUMBER {
            assert!(matches!(card(number).unwrap().body, Body::Letter(..)));
        }
        assert!(matches!(card(LAST_NUMBER).unwrap().body, Body::Closing(_)));
        assert_eq!(title(1), "Arcane n° 1 · Le Bateleur");
        assert_eq!(title(LAST_NUMBER), "Arcane n° 21 · Le Monde");
    }

    #[test]
    fn test_every_body_has_six_to_ten_lines() {
        for card in &ARCANES {
            for body in bodies(card) {
                assert!((6..=10).contains(&body.len()), "{}", card.name);
            }
        }
        assert!((3..=6).contains(&INTRO.len()));
    }

    #[test]
    fn test_no_line_is_wider_than_a_hundred_columns() {
        let mut all: Vec<&str> = INTRO.to_vec();
        for card in &ARCANES {
            all.extend(card.drawing);
            all.extend(card.variants.into_iter().flatten());
            for body in bodies(card) {
                all.extend(body);
            }
            if let Body::Closing(closings) = &card.body {
                all.extend(closings.iter().flat_map(|closing| closing.farewells));
            }
            all.extend([card.question]);
            all.extend(card.options);
        }
        for line in all {
            assert!(line.chars().count() <= MAX_COLUMNS, "{line}");
        }
    }

    #[test]
    fn test_every_arcane_after_the_first_has_one_variant_slot() {
        assert!(ARCANES[0].variants.is_none());
        for card in &ARCANES[1..] {
            assert!(card.variants.is_some(), "{}", card.name);
            for body in bodies(card) {
                assert_eq!(body.iter().filter(|line| **line == VARIANT).count(), 1);
            }
        }
    }

    #[test]
    fn test_previous_answer_changes_one_line_of_the_next_arcane() {
        for number in FIRST_NUMBER + 1..=LAST_NUMBER {
            let answers = |last: u8| {
                let mut answers = vec![1; number - FIRST_NUMBER - 1];
                answers.push(last);
                answers
            };
            let (first, _) = card(number).unwrap().compose(number, &answers(1));
            let (second, _) = card(number).unwrap().compose(number, &answers(2));
            let (first, second) = (texts(&first), texts(&second));
            assert_eq!(first.len(), second.len());
            let changed = first.iter().zip(&second).filter(|(a, b)| a != b).count();
            assert_eq!(changed, 1, "Arcane n° {number}");
        }
    }

    #[test]
    fn test_intro_comes_first_then_a_blank_line_then_the_drawing() {
        let (lines, _) = ARCANES[0].compose(FIRST_NUMBER, &[]);
        let shown = texts(&lines);
        assert_eq!(shown[..INTRO.len()], INTRO);
        assert!(matches!(lines[INTRO.len()], Line::Blank));
        assert_eq!(shown[INTRO.len() + 1], ARCANES[0].drawing[0]);
        let (second, _) = ARCANES[1].compose(FIRST_NUMBER + 1, &[1]);
        assert!(!texts(&second).contains(&INTRO[0].to_string()));
    }

    #[test]
    fn test_footer_offers_the_choice_until_answered() {
        let (unanswered, footer) = ARCANES[0].compose(FIRST_NUMBER, &[]);
        assert_eq!(footer, QUESTION_FOOTER);
        assert!(
            texts(&unanswered)
                .last()
                .unwrap()
                .starts_with("[1] Garde-la")
        );
        let (answered, footer) = ARCANES[0].compose(FIRST_NUMBER, &[2]);
        assert_eq!(footer, ARCANE_FOOTER);
        assert_eq!(
            texts(&answered).last().unwrap(),
            "Ta réponse\u{202F}: Laisse-la sur l'étal"
        );
    }

    #[test]
    fn test_answers_lead_to_either_ending() {
        assert_eq!(ending(&leaning(Lean::Restore)), Ending::NewMythology);
        assert_eq!(ending(&leaning(Lean::Release)), Ending::GodsRetirement);
    }

    #[test]
    fn test_tie_is_broken_by_the_twentieth_answer() {
        let tied = |twentieth: Lean| -> Vec<u8> {
            let other = match twentieth {
                Lean::Restore => Lean::Release,
                _ => Lean::Restore,
            };
            (0..TIE_BREAKER)
                .map(|index| leaning(if index % 2 == 0 { other } else { twentieth })[index])
                .collect()
        };
        for twentieth in [Lean::Restore, Lean::Release] {
            let answers = tied(twentieth);
            let restore = (FIRST_NUMBER..LAST_NUMBER)
                .filter(|number| lean(&answers, *number) == Some(Lean::Restore))
                .count();
            assert_eq!(restore, 10);
            assert_eq!(lean(&answers, TIE_BREAKER), Some(twentieth));
        }
        assert_eq!(ending(&tied(Lean::Restore)), Ending::NewMythology);
        assert_eq!(ending(&tied(Lean::Release)), Ending::GodsRetirement);
    }

    #[test]
    fn test_world_shows_its_ending_and_a_farewell_once_answered() {
        let mut answers = leaning(Lean::Restore);
        let (new_mythology, _) = card(LAST_NUMBER).unwrap().compose(LAST_NUMBER, &answers);
        answers = leaning(Lean::Release);
        let (retirement, footer) = card(LAST_NUMBER).unwrap().compose(LAST_NUMBER, &answers);
        assert_ne!(texts(&new_mythology), texts(&retirement));
        assert_eq!(footer, QUESTION_FOOTER);

        let Body::Closing(closings) = &card(LAST_NUMBER).unwrap().body else {
            unreachable!()
        };
        answers.push(2);
        let (answered, footer) = card(LAST_NUMBER).unwrap().compose(LAST_NUMBER, &answers);
        assert_eq!(footer, ARCANE_FOOTER);
        assert_eq!(
            texts(&answered).last().unwrap(),
            closings[Ending::GodsRetirement as usize].farewells[1]
        );
        assert_eq!(ending(&answers), Ending::GodsRetirement);
    }

    const POCKET_LAST_NUMBER: usize = POCKET_FIRST_NUMBER + 20;

    /// The first season answered toward one ending, last card kept ([1]) or put back ([2]).
    fn first_season(lean: Lean, card: u8) -> Vec<u8> {
        let mut answers = leaning(lean);
        answers.push(card);
        answers
    }

    fn pocket_leaning(lean: Lean) -> Vec<u8> {
        let mut answers = first_season(Lean::Restore, 1);
        answers.extend((POCKET_FIRST_NUMBER..POCKET_LAST_NUMBER).map(|number| {
            match card(number).unwrap().body {
                Body::Letter(_, leans) => {
                    leans.iter().position(|each| *each == lean).unwrap() as u8 + 1
                }
                Body::Closing(_) => unreachable!(),
            }
        }));
        answers
    }

    #[test]
    fn test_pocket_season_has_twenty_one_arcanes_numbered_after_the_first() {
        assert_eq!(POCKET_FIRST_NUMBER, 22);
        assert_eq!(POCKET_ARCANES.len(), 21);
        for number in POCKET_FIRST_NUMBER..POCKET_LAST_NUMBER {
            let card = card(number).unwrap();
            assert!(matches!(card.body, Body::Letter(_, leans)
                if leans.contains(&Lean::Unfold) && leans.contains(&Lean::Contain)));
        }
        assert!(matches!(
            card(POCKET_LAST_NUMBER).unwrap().body,
            Body::Closing(_)
        ));
        assert!(card(POCKET_LAST_NUMBER + 1).is_none());
        assert_eq!(title(22), "Arcane de poche n° 1 · Le Bateleur");
        assert_eq!(
            title(POCKET_LAST_NUMBER),
            "Arcane de poche n° 21 · Le Monde"
        );
        assert_eq!(title(21), "Arcane n° 21 · Le Monde");
    }

    #[test]
    fn test_pocket_bodies_have_six_to_ten_lines_one_variant_slot_and_fit() {
        let mut all: Vec<&str> = INTRO_AFTER_ENDING
            .into_iter()
            .chain(INTRO_AFTER_CARD)
            .chain(INTRO_CLOSING)
            .chain(HEADING)
            .chain([INTRO_OPENING])
            .collect();
        assert!(POCKET_ARCANES[0].variants.is_none());
        for (index, card) in POCKET_ARCANES.iter().enumerate() {
            for body in bodies(card) {
                assert!((6..=10).contains(&body.len()), "{}", card.name);
                let slots = body.iter().filter(|line| **line == VARIANT).count();
                assert_eq!(slots, usize::from(index > 0), "{}", card.name);
                all.extend(body);
            }
            assert_eq!(card.variants.is_some(), index > 0, "{}", card.name);
            all.extend(card.drawing);
            all.extend(card.variants.into_iter().flatten());
            if let Body::Closing(closings) = &card.body {
                all.extend(closings.iter().flat_map(|closing| closing.farewells));
            }
            all.extend([card.question]);
            all.extend(card.options);
        }
        for line in all {
            assert!(line.chars().count() <= MAX_COLUMNS, "{line}");
            assert!(!line.contains(" :") && !line.contains(" ?"), "{line}");
        }
    }

    #[test]
    fn test_previous_answer_changes_one_line_of_the_next_pocket_arcane() {
        let unfolding = pocket_leaning(Lean::Unfold);
        for number in POCKET_FIRST_NUMBER + 1..=POCKET_LAST_NUMBER {
            let answers = |last: u8| {
                let mut answers = unfolding[..number - FIRST_NUMBER - 1].to_vec();
                answers.push(last);
                answers
            };
            let (first, _) = card(number).unwrap().compose(number, &answers(1));
            let (second, _) = card(number).unwrap().compose(number, &answers(2));
            let (first, second) = (texts(&first), texts(&second));
            assert_eq!(first.len(), second.len());
            let changed = first.iter().zip(&second).filter(|(a, b)| a != b).count();
            assert_eq!(changed, 1, "Arcane n° {number}");
        }
    }

    #[test]
    fn test_pocket_intro_follows_the_first_season_ending_and_its_card() {
        let intro = |lean, card| {
            let (lines, _) =
                POCKET_ARCANES[0].compose(POCKET_FIRST_NUMBER, &first_season(lean, card));
            texts(&lines)
        };
        let restored_kept = intro(Lean::Restore, 1);
        assert_eq!(restored_kept[..2], HEADING);
        assert_eq!(restored_kept[3], INTRO_OPENING);
        assert_eq!(restored_kept[4], INTRO_AFTER_ENDING[0]);
        assert_eq!(restored_kept[5], INTRO_AFTER_CARD[0]);
        let released_put_back = intro(Lean::Release, 2);
        assert_eq!(released_put_back[4], INTRO_AFTER_ENDING[1]);
        assert_eq!(released_put_back[5], INTRO_AFTER_CARD[1]);
        let changed = restored_kept
            .iter()
            .zip(&released_put_back)
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changed, 2);
        let (second, _) =
            POCKET_ARCANES[1].compose(POCKET_FIRST_NUMBER + 1, &pocket_leaning(Lean::Unfold));
        assert!(!texts(&second).contains(&INTRO_OPENING.to_string()));
    }

    #[test]
    fn test_pocket_answers_lead_to_either_ending_whatever_the_first_season() {
        let world = card(POCKET_LAST_NUMBER).unwrap();
        let Body::Closing(closings) = &world.body else {
            unreachable!()
        };
        let pocket = &SEASONS[1];
        for (lean, index) in [(Lean::Unfold, 0), (Lean::Contain, 1)] {
            for first in [Lean::Restore, Lean::Release] {
                let mut answers = first_season(first, 1);
                answers.extend_from_slice(&pocket_leaning(lean)[POCKET_FIRST_NUMBER - 1..]);
                assert_eq!(ending_index(&answers, pocket), index);
                let (lines, footer) = world.compose(POCKET_LAST_NUMBER, &answers);
                assert_eq!(footer, QUESTION_FOOTER);
                assert!(texts(&lines).contains(&closings[index].lines[0].to_string()));
                assert!(texts(&lines).contains(&closings[index].lines[2].to_string()));
                answers.push(2);
                let (answered, footer) = world.compose(POCKET_LAST_NUMBER, &answers);
                assert_eq!(footer, ARCANE_FOOTER);
                assert_eq!(
                    texts(&answered).last().unwrap(),
                    closings[index].farewells[1]
                );
            }
        }
    }

    #[test]
    fn test_pocket_tie_is_broken_by_its_twentieth_answer() {
        let pocket = &SEASONS[1];
        for (twentieth, other, index) in [
            (Lean::Unfold, Lean::Contain, 0),
            (Lean::Contain, Lean::Unfold, 1),
        ] {
            let mut answers = first_season(Lean::Restore, 1);
            answers.extend((0..TIE_BREAKER).map(|offset| {
                let lean = if offset % 2 == 0 { other } else { twentieth };
                pocket_leaning(lean)[POCKET_FIRST_NUMBER - 1 + offset]
            }));
            let unfold = (POCKET_FIRST_NUMBER..POCKET_LAST_NUMBER)
                .filter(|number| lean(&answers, *number) == Some(Lean::Unfold))
                .count();
            assert_eq!(unfold, 10);
            assert_eq!(ending_index(&answers, pocket), index);
        }
    }
}
