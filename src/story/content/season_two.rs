use super::chronicles::{City, city};
use super::letters::{Choice, choice};

pub const LETTERS: [(&str, &str); 60] = [
    (
        "Gaston, le facteur",
        "Premier matin sans fanions dans ton jardin. Odile les a décrochés hier, un par un, en faisant l'inventaire à voix haute. Moi j'ai fait ma tournée comme d'habitude, sauf que tout le monde voulait encore parler de la fête. Rose m'a retenu vingt minutes, Paulo trois secondes, c'est son record. Bref. La saison continue, le courrier aussi. Y a même du nouveau qui se prépare derrière le verger, mais j'ai promis de rien dire.",
    ),
    (
        "Minouche, la chatte du toit",
        "Mes chatons ont trois mois et des avis sur tout. Le petit à l'étoile prétend lire le ciel mieux que moi. Il confond Vénus avec le lampadaire de la mairie. Cette nuit, les astres ont été formels, évidemment\u{202F}: la saison qui vient sera sucrée. Je ne sais pas encore pourquoi. Les astres non plus, mais ils ne l'avouent pas.",
    ),
    (
        "Odile, la maire",
        "Communiqué de la mairie. Nadia et Claire ont déposé une demande en bonne et due forme, sur papier à en-tête de ruche\u{202F}: organiser une fête du miel chez elles, à la fin de la saison. Le conseil a délibéré quatre minutes, dont trois de dégustation. Adopté. En somme, le village a une nouvelle fête, et toi une nouvelle raison de passer derrière le verger.",
    ),
    (
        "Jeanne, l'encre bleue",
        "Il faut que je te parle de l'arrière de la maison. Derrière la cuisine, il y avait mon potager. Neuf carrés bordés de planches, avec des tomates qui montaient jusqu'à la gouttière. Les ronces ont tout pris depuis. J'ai demandé à Paulo de les arracher. Il a dit oui avant que je finisse ma phrase, comme Rose.",
    ),
    (
        "Biscuit, le chien",
        "Paulo creuse derrière la maison. Depuis ce matin. Il creuse MIEUX que moi. Pas juste. J'ai voulu aider. Il a dit non. J'ai trouvé une racine, une vieille cuillère et un caillou rond. Trop bien, le caillou. Paulo a gardé la cuillère. Wouf.",
    ),
    (
        "Jeanne, l'encre bleue",
        "Paulo a fini. Les neuf carrés sont propres, la terre est noire et elle sent bon. Il a retrouvé ma vieille cuillère à semis, celle au manche cassé\u{202F}: je croyais l'avoir perdue en 1987. Pour le premier carré, je te laisse choisir, mon petit. C'est ton potager, maintenant.",
    ),
    (
        "Coin-Coin, le canard",
        "Les abeilles de Nadia et Claire viennent boire à ta mare. Sans demander. Elles se posent sur les nénuphars comme si c'était chez elles. Moi, j'ai toujours été accueillant, tout le monde le sait. Mais il y en avait trente-deux ce matin, j'ai compté. La grenouille les laisse faire, elle trouve qu'elles bourdonnent juste. Elle n'a jamais rien compris à la musique.",
    ),
    (
        "Léo, le petit voisin",
        "Je me suis fait piquer par une abeille\u{202F}!! Sur le doigt, là où on met la bague. Et ça a gonflé et Claire m'a mis du vinaigre et Nadia a dit que c'était un honneur parce que l'abeille m'avait choisi. Franchement je sais pas si c'est un honneur. Mais plus tard je serai apiculteur. Mamie dit oui si je range ma chambre.",
    ),
    (
        "Rose, la boulangère",
        "Pour la fête du miel, Nadia et Claire m'ont commandé des gâteaux. Beaucoup. Du pain d'épices, et une tarte au miel grande comme une roue de vélo. Il me faut des œufs, hein, des frais. Ceux de l'épicerie ont l'air fatigués. Chez toi, y a de la place derrière le potager. J'ai une idée. Tu verras.\nP.-S. La pâte à pain d'épices doit reposer trois jours. Moi aussi.",
    ),
    (
        "Hulotte, le hibou",
        "Cette nuit, Paulo a cloué des planches derrière ton potager. À la lanterne, sans faire de bruit, ou presque. Il s'est tapé sur le doigt deux fois. Il n'a rien dit. Les humains construisent des maisons pour des oiseaux qui ne volent pas. Je n'ai pas encore compris pour qui.",
    ),
    (
        "Rose, la boulangère",
        "Surprise\u{202F}! Paulo a monté un poulailler derrière le potager, et Gaston a fait le toit, en tôle, ça fait du bruit quand il pleut. Paraît. Demain, je t'amène trois poules. Elles pondront pour mes gâteaux, et pour toi le dimanche. Reste à peindre la cabane, hein. J'ai deux pots de peinture dans ma réserve.",
    ),
    (
        "Cocotte, la poule",
        "Bonjour, ici Cocotte. Je parle pour les trois, parce que les deux autres caquettent trop. Il y a Pépite, la rousse, qui pond la première et le fait savoir. Et Gisèle, qui a peur de son ombre. On est arrivées ce matin dans le panier de Rose. Ton jardin, entre nous, c'est un peu petit. Mais les vers sont excellents.",
    ),
    (
        "Paulo, le pêcheur",
        "Le banc a pris la pluie tout lhiver. Le bois est gris. Je peux le poncer. Après je sais pas. Tu choisis, voilà.",
    ),
    (
        "Rainette, la grenouille",
        "La fête du miel aura besoin d'une voix. La mienne, naturellement. J'ai commencé à répéter un air sur les fleurs de tilleul. Le canard dit que ça fait fuir les abeilles. Les abeilles sont restées. Elles ont du goût, elles. Sept vocalises par jour, au bord de la mare. CROA.",
    ),
    (
        "Léo, le petit voisin",
        "Nadia et Claire vont te donner une RUCHE\u{202F}!! C'est un secret mais je le dis rien qu'à toi. Elles l'ont fabriquée dans leur garage et c'est moi qui tenais les clous. Et elles veulent savoir la couleur. Moi franchement je dirais jaune, mais c'est toi qui décides.",
    ),
    (
        "Jeanne, l'encre bleue",
        "Paulo m'a emmenée voir le potager, hier. Je me suis assise au bord du premier carré, sur un seau retourné, et j'ai regardé la terre longtemps. Il a cru que j'étais fatiguée. Je me souvenais, c'est tout. Et puis j'ai vu ce qui sortait.",
    ),
    (
        "Gaston, le facteur",
        "Tu connais la ferme des Rivière, après le pont\u{202F}? Leur chèvre s'est encore sauvée. Troisième fois ce mois-ci. La dernière fois, on l'a retrouvée sur le toit de l'abribus, je te jure, en train de manger l'affiche du loto. Ça me rappelle le bouc de mon oncle Firmin, qui avait mangé le permis de ma tante. Bref. Si tu vois une chèvre, c'est elle. Elle s'appelle Capucine, et elle mange le courrier.",
    ),
    (
        "Noisette, l'écureuil",
        "Y a des abeilles dans MON arbre. Tchic. Enfin pas dedans. Autour. Elles cherchent des fleurs, moi je cherche mes noisettes, on se gêne. J'en ai caché une dans un trou, je crois que c'était le leur. Ou le mien. Personne ne me dit rien, ici.",
    ),
    (
        "Odile, la maire",
        "Procès-verbal de livraison. Ce matin à 10 h, Nadia et Claire ont installé ta ruche entre le sapin et la mare, à l'abri du vent. Le conseil était présent, c'est-à-dire moi, avec un voile et des gants de jardinage. Une abeille s'est posée sur mon écharpe. Je l'ai considérée comme une électrice. La ruche est désormais habitée.",
    ),
    (
        "Cocotte, la poule",
        "Pépite a pondu son premier œuf chez toi. Elle l'a annoncé à tout le jardin pendant une heure. Le chien a aboyé, le canard a fait semblant de dormir. Gisèle a pondu le sien en silence, dans le bac à fleurs. Entre nous, elle a toujours été discrète. Rose est venue chercher les œufs avec son panier, elle a regardé notre maison et elle a souri.",
    ),
    (
        "Biscuit, le chien",
        "Il y a une CHÈVRE dans le jardin. Avec des cornes. Elle a mangé le coin de ma niche. Et ma balle. Et presque mon oreille. J'ai aboyé très fort. Elle a mâché plus fort. Je suis pas d'accord.",
    ),
    (
        "Capucine, la chèvre",
        "Bonjour. Capucine, chèvre, quatre ans, évadée trois fois. Ici, c'est la quatrième. J'ai goûté ton jardin. La haie\u{202F}: pas mauvais. La niche du chien\u{202F}: un peu sec. Les géraniums d'Odile, en passant\u{202F}: exceptionnels. Je reste. Les Rivière sont d'accord, ils ont dit «\u{202F}bon débarras\u{202F}» avec beaucoup d'affection.",
    ),
    (
        "Paulo, le pêcheur",
        "Jai poncé le banc. Deux jours. Jeanne venait sasseoir le soir. Elle disait que ça sentait la sciure. Elle aimait ça. Le banc est fini.",
    ),
    (
        "Gaston, le facteur",
        "Ta chèvre m'attend tous les matins au portail. Elle a déjà mangé deux enveloppes et la moitié d'un catalogue de graines. Le catalogue, passe encore. Mais elle arrive sans bruit, et à mon âge, une chèvre qui surgit dans le dos, ça fait un choc. Ma grand-tante Lucienne en avait une qui portait un chapeau, mais c'est une autre histoire. Bref, faudrait lui mettre quelque chose au cou.",
    ),
    (
        "Minouche, la chatte du toit",
        "Une chèvre. Dans MON jardin. Les astres ne l'avaient pas annoncée\u{202F}: ils ont du goût. Elle a voulu goûter ma queue. Je l'ai regardée jusqu'à ce qu'elle s'excuse. Ça a pris une heure. Mes chatons, eux, dorment sur son dos. Je ne commenterai pas.",
    ),
    (
        "Léo, le petit voisin",
        "Avec Paulo on a fait un mât pour la cabane, avec un vieux manche d'épuisette. Et maintenant il faut un drapeau. Mamie coud le tissu et moi je dessine dessus. J'hésite trop. Franchement les deux idées sont bien.",
    ),
    (
        "Biscuit, le chien",
        "La chèvre a mangé MA niche. Encore. Un autre coin. Bientôt y a plus de coins. Je dors où, moi\u{202F}? Paulo a apporté une corde. Il la tient. Il regarde la chèvre. La chèvre regarde la corde. Personne décide. Toi, décide.",
    ),
    (
        "Jeanne, l'encre bleue",
        "Mon petit, les poules ont découvert le potager. Pépite gratte dans les carrés comme si elle cherchait un trésor, et Gisèle la suit en s'excusant. Paulo veut monter une barrière en bois. Moi, j'aimerais une haie de lavande\u{202F}: ça sent bon, et les abeilles de Nadia et Claire en raffolent. On se dispute gentiment depuis mardi.",
    ),
    (
        "Coin-Coin, le canard",
        "Les poules sont venues à ma mare. Pour boire, elles disent. Elles ont surtout parlé. Trois poules, ça parle autant que dix canards. Mes canetons ont appris à caqueter, maintenant. Merci bien. Je dis ça, je dis rien, mais la mare était plus calme avant. La grenouille a ri jusqu'au soir.",
    ),
    (
        "Gaston, le facteur",
        "Matin de brouillard, on voyait pas le bout du guidon. J'ai bien failli finir dans ta mare, comme l'hiver 98, sauf que cette fois c'est le canard qui m'a prévenu, en criant. Ta chèvre a mangé un bulletin municipal d'Odile, faudra le lui dire doucement.",
    ),
    (
        "Cocotte, la poule",
        "Entre nous, il y a un débat au poulailler. Rose dit qu'il nous faudrait un coq. Pépite est pour, elle trouve que ça ferait sérieux. Gisèle est contre\u{202F}: un coq, ça crie à cinq heures. Moi je m'abstiens, mais je regarde ailleurs quand on en parle. C'est ta maison, c'est toi qui tranches.",
    ),
    (
        "Odile, la maire",
        "Réunion du conseil, deuxième séance sur la fête du miel. Ordre du jour\u{202F}: les stands. Rose tiendra celui des gâteaux, Paulo celui du poisson fumé, malgré mes réserves sur le mélange. Léo a demandé un stand de piqûres d'abeille. Refusé. Marcel a demandé qu'on compte les stands à voix haute. Il y en aura douze. Il a eu l'air rassuré.",
    ),
    (
        "Léo, le petit voisin",
        "Hier il y avait du vent et le drapeau claquait tellement fort qu'on l'entendait depuis la rivière. Paulo dit que c'est le plus beau drapeau du village. C'est le seul drapeau du village mais quand même.",
    ),
    (
        "Capucine, la chèvre",
        "Nouvelles du jardin. Le chapeau de Paulo, oublié sur le banc\u{202F}: correct. Le potager\u{202F}: hors d'atteinte, pour l'instant. Le chien me tourne autour en grognant, il croit que je ne le vois pas. Je le vois. Il sent le biscuit. C'est son nom, je suppose.",
    ),
    (
        "Hulotte, le hibou",
        "Cette nuit, il y avait de la lumière au vieux moulin, de l'autre côté de la rivière. Une seule fenêtre, une heure à peine. Puis plus rien. Le moulin est vide depuis que Sam est parti. Hou. Je l'ai dit aux chauves-souris. Elles ne m'ont pas crue. Elles ne croient que ce qu'elles entendent.",
    ),
    (
        "Rose, la boulangère",
        "La guirlande de ton porche, je l'ai décrochée pour la laver. Elle avait pris la poussière de toute la saison, hein, et une toile d'araignée avec l'araignée dedans. Je veux la rebrancher pour la fête du miel. Léo dit qu'il faut changer les ampoules. Moi je l'aime comme elle est.",
    ),
    (
        "Jeanne, l'encre bleue",
        "J'ai passé l'après-midi au potager avec Léo. Il arrachait les mauvaises herbes et me demandait à chaque fois si c'en était une. Neuf fois sur dix, c'était une carotte. Je lui ai dit que c'était très bien. Paulo est passé avec un arrosoir et il a fait semblant de rien. Tu verrais ça, mon petit\u{202F}: le potager se porte bien.",
    ),
    (
        "Gustave, l'escargot",
        "Parti pour la fête du miel. C'est derrière le verger, paraît-il. J'y serai pour la fête. Celle-ci ou une autre, rien ne presse.",
    ),
    (
        "Noisette, l'écureuil",
        "Claire m'a donné une cuillère de miel. Je l'ai cachée. Mauvaise idée. Maintenant y a une branche qui colle, et des fourmis, et je sais plus laquelle. Si tu touches ton arbre et que ça colle, c'est pas moi.",
    ),
    (
        "Gaston, le facteur",
        "Orage cette nuit, t'as entendu\u{202F}? Ça m'a rappelé la tempête de 99, j'avais livré les journaux en volant presque, le vélo d'un côté, moi de l'autre. Bref. Ta girouette a perdu sa flèche. Je l'ai retrouvée dans le potager, plantée comme une carotte. J'en remonte une neuve samedi, mais faut choisir ce qu'on met dessus.",
    ),
    (
        "Cocotte, la poule",
        "Rose a pris quarante-deux œufs cette semaine pour ses gâteaux. Pépite en revendique trente. Gisèle n'a rien dit, mais c'est elle qui a pondu le double jaune. Ça change tout. Au poulailler, sinon, la vie a repris.",
    ),
    (
        "Paulo, le pêcheur",
        "Les merles mangent les semis. Tous les matins. Jai une idée. Jeanne en a une autre. On sest pas disputés. Presque pas.",
    ),
    (
        "Rainette, la grenouille",
        "Odile a décidé que je chanterais à la fête du miel. Avec le canard. En duo. Elle appelle ça «\u{202F}l'union du village\u{202F}». J'appelle ça un sacrifice. On répète tous les soirs. Il chante faux, mais avec conviction. PLOUF\u{202F}: c'est moi qui pars en colère. Je reviens toujours.",
    ),
    (
        "Rose, la boulangère",
        "J'ai fait un essai de nonnettes au miel. Trente-six. Il en reste dix-neuf. Léo est passé, et Gaston, et Léo encore une fois. Hier soir, j'ai raccroché ta guirlande.",
    ),
    (
        "Biscuit, le chien",
        "Wouf. La chèvre et moi, on est amis. Depuis hier. Elle m'a laissé un bout de ma niche. Je l'ai remerciée. On a couru autour du sapin. Trop bien. Elle gagne toujours. Je la laisse gagner. Presque.",
    ),
    (
        "Minouche, la chatte du toit",
        "Mon pendule tourne vers la rivière depuis trois nuits. Il ne tourne jamais vers la rivière. L'étoile du Voyageur est revenue au-dessus du moulin, évidemment, ce qui n'arrive qu'une fois tous les douze ans. Je n'en dirai pas plus. Une astrologue ne gâche pas les surprises. Elle les laisse arriver, et ensuite elle dit qu'elle savait.",
    ),
    (
        "Gaston, le facteur",
        "Je l'ai remontée samedi, la girouette, comme promis. Le cousin d'Odile était pas là pour tenir l'échelle, alors c'est ta chèvre qui s'en est chargée. Enfin, elle a mangé le bas de l'échelle, mais elle était présente. Tout est d'aplomb.",
    ),
    (
        "Odile, la maire",
        "Dernières décisions avant la fête du miel, votées ce matin. Chaque maison apporte quelque chose. Toi, tu apportes un pot de miel de ta ruche, que Nadia et Claire récolteront avec toi. Léo porte le panneau. Marcel surveille l'entrée, ce qu'il fait déjà de toute façon. En somme, plus personne ne pourra dire qu'il n'était pas prévenu.",
    ),
    (
        "Léo, le petit voisin",
        "Mamie a dit que Paulo lui a appris à pêcher et qu'elle a attrapé un poisson plus gros que lui. Plus gros que le poisson de Paulo, pas que Paulo. Et Paulo a dit que c'était de la chance et Mamie a dit que non. Franchement ils se disputent comme moi et ma cousine. Mamie rit tout le temps maintenant.",
    ),
    (
        "Paulo, le pêcheur",
        "Les semis ont levé. Jeanne compte les pousses chaque soir. Moi je compte les merles.",
    ),
    (
        "Capucine, la chèvre",
        "Odile a collé une affiche pour la fête du miel sur ta boîte aux lettres. Papier glacé, encre noire. Pas mauvais, un peu salé. J'ai laissé le haut, il n'y avait que le titre. Odile en a collé une deuxième. J'attends la troisième.",
    ),
    (
        "Hulotte, le hibou",
        "Cette nuit, de la fumée sortait de la cheminée du moulin. Fine, droite, comme quand on chauffe une bouilloire. Au matin, plus rien. La porte du bas était fermée. Hou. Les chauves-souris disent que j'ai rêvé. Je ne rêve pas. Je ne dors que le jour.",
    ),
    (
        "Jeanne, l'encre bleue",
        "Mon petit, j'ai connu le grand-père de Sam. Il venait acheter mes tomates en parlant de pays où il n'irait jamais. Il traçait des croix sur une carte, au crayon, à la table de ma cuisine. Ta cuisine. Il disait qu'un jour, quelqu'un de la famille les suivrait toutes et reviendrait raconter. Il avait de beaux yeux, et pas de chance aux cartes.",
    ),
    (
        "Coin-Coin, le canard",
        "Duo avec la grenouille, quatrième répétition. Elle exige le côté gauche de la mare, la lumière y est meilleure. Il n'y a pas de lumière, c'est une mare. Odile veut qu'on sourie en chantant. Un canard qui sourit, je te laisse imaginer. Mes canetons chantent déjà mieux qu'elle, je dis ça, je dis rien. Ils ont de qui tenir.",
    ),
    (
        "Cocotte, la poule",
        "Grande nouvelle au poulailler. Rose nous invite à la fête du miel. Pas pour nous manger, elle a juré. Entre nous, on a vérifié dans son carnet. Pépite veut un nœud. Gisèle veut rester à la maison. Moi je viendrai, mais je ne promets pas de pondre devant tout le monde.",
    ),
    (
        "Rose, la boulangère",
        "Tout est prêt, hein. Quarante pains d'épices, cent nonnettes, et la grande tarte qui repose sous un torchon, à l'abri de Léo. Nadia et Claire ont goûté. Claire a dit «\u{202F}parfait\u{202F}», Nadia a dit «\u{202F}presque parfait\u{202F}». Je n'ai pas lu la fin sur ses lèvres. C'est pratique, d'être sourde.\nP.-S. Une nonnette t'attend sur ta boîte aux lettres. Ta chèvre ne doit pas la trouver.",
    ),
    (
        "Gaston, le facteur",
        "Je vais te dire un truc bizarre. Ce matin, en passant devant le moulin de Sam, la porte du bas était bien fermée. Celle qui ferme mal, qu'il faut soulever. Quelqu'un l'a soulevée, et refermée. Ça m'a rappelé le facteur de Saint-Prix qui trouvait ses lettres déjà ouvertes, mais c'est une autre histoire. Bref. J'ai rien dit à Marcel, il compte déjà assez comme ça.",
    ),
    (
        "Odile, la maire",
        "Dernière séance du conseil avant la fête du miel. Lieu\u{202F}: le verger de Nadia et Claire. Heure\u{202F}: dès demain matin. Tenue\u{202F}: correcte, voile d'apiculteur conseillé. Gaston a demandé s'il pouvait venir à vélo. Il le peut. En somme, on n'attend plus que toi.",
    ),
    (
        "Rose, la boulangère",
        "C'est aujourd'hui\u{202F}! Debout depuis quatre heures, la tarte est dans la charrette et Paulo pousse la charrette. Nadia a mis des lampions dans tout le verger, Claire en voulait deux fois plus. Viens vite chez elles, hein. Je t'ai gardé une place à côté de mon stand.\nP.-S. Goûte le pain d'épices avant Léo. Je dis ça pour toi.",
    ),
    (
        "Paulo, le pêcheur",
        "Hier soir, pendant la fête. Le car du soir sest arrêté au pont. Un homme est descendu. Une valise marron. Les coins en cuir. Personne a parlé. Moi non plus. Cest Sam, voilà. Il est revenu.",
    ),
];

pub const CREEPY_LETTERS: [&str; 14] = [
    "Tu as un potager, maintenant. Neuf carrés. Je les ai comptés depuis ma fenêtre. Il en manque quatre pour faire treize. Ce n'est pas un reproche.",
    "Les deux dames derrière le verger ont des abeilles. Les abeilles ne viennent jamais chez moi. Elles font un détour. C'est normal.",
    "Tes poules dorment mal. Je le sais, je les entends. Elles s'agitent toutes les trois vers 3 h 13, quand je passe le long du poulailler. Dis-leur de ne pas s'inquiéter. Je ne fais que passer.",
    "Il y avait une cuillère dans ton potager. Une vieille cuillère au manche cassé. Paulo l'a ramassée. C'est moi qui l'avais posée là, il y a longtemps. Je voulais qu'on la retrouve.",
    "Ta ruche est entre le sapin et la mare. J'aurais choisi la même place. On y voit très bien la fenêtre de ta cuisine.",
    "La chèvre m'a vu. Les chèvres voient ce qui n'existe pas. Elle a mangé l'enveloppe de ma dernière lettre avant que tu la lises. Je t'en ai écrit une autre. Celle-ci.",
    "Je ne suis pas invité à la fête du miel. Odile a fait une liste. Elle a écrit douze maisons. Elle a recompté deux fois. Elle n'a pas vu la treizième ligne, en bas, au crayon.",
    "Ton potager pousse bien. Je viens l'arroser, les nuits où il ne pleut pas. Tu as dû remarquer que la terre est mouillée le matin. Tu as cru que c'était la rosée.",
    "Marcel a compté treize lumières, l'autre soir. Il a raison de dire qu'il s'est trompé. Il dort mieux comme ça.",
    "Il y a quelqu'un au moulin. Ce n'est pas moi. Je tenais à te le dire, pour une fois que ce n'est pas moi.",
    "J'ai goûté ton miel. Une cuillère, pas plus, directement dans la ruche. Les abeilles ne m'ont pas piqué. Elles ne savent pas où piquer.",
    "La lanterne bleue s'est rallumée une nuit, la semaine dernière. Jeanne ne l'a pas allumée. Paulo non plus. Ne leur demande pas. Ils seraient tristes de savoir que c'était moi.",
    "Il reste six jours avant la fête du miel. J'ai compté les pots de Nadia et Claire. Cent treize. Elles en ont compté cent douze.",
    "Je ne viendrai pas à la fête du miel. Les abeilles n'aiment pas les gens comme moi. Je resterai ici, dans ton jardin, à garder la maison pendant que tout le monde est là-bas. Tu peux laisser la lumière de la cuisine allumée. Je ne l'éteindrai pas.",
];

pub const SAM_LETTERS: [&str; 5] = [
    "Vingt-trois croix barrées au crayon rouge, tu savais\u{202F}? Il en reste dix-sept sur la carte de mon grand-père. Je l'ai pliée tant de fois qu'elle se déchire au niveau de l'Atlantique. J'ai acheté du scotch à Montréal. Gaston m'écrit qu'il y a des abeilles chez toi, maintenant. Sur mes plans, il n'y a pas d'abeilles. Je vais devoir les ajouter.",
    "J'ai dormi dans un train de nuit, couchette du haut, sous un monsieur qui ronflait en portugais. Au matin, une vallée entière de ruches, des centaines, peintes de toutes les couleurs. J'ai pensé à Nadia et Claire. Claire en veut toujours six\u{202F}? Ou soixante, maintenant\u{202F}?",
    "Mon grand-père avait mis une croix sur une île minuscule, sans nom. J'y suis allé en barque. Il y avait un phare, un chien, et un gardien qui n'avait parlé à personne depuis trois mois. Il m'a tout raconté en une soirée. Tu savais qu'on peut s'ennuyer d'une voix\u{202F}? Il m'a dit ça en me raccompagnant.",
    "Ici, il fait nuit à quatre heures de l'après-midi. Les gens posent des bougies aux fenêtres pour que les voisins sachent qu'ils vont bien. J'aime beaucoup cette idée. La porte du bas de mon moulin ferme toujours aussi mal\u{202F}? Ne la répare pas. Je l'aime comme ça.",
    "Il reste une croix sur la carte. La plus petite, presque effacée. Mon grand-père l'a tracée en dernier, je crois, avec un crayon presque sans mine. Je ne sais pas encore où elle mène. Tu savais que les cartes ont un envers\u{202F}? Je ne l'avais jamais regardé.",
];

pub const NEIGHBOURS_LETTERS: [&str; 5] = [
    "Coucou\u{202F}! Grande nouvelle\u{202F}: on organise une fête du miel, chez nous, au verger. Claire voulait la faire demain. Nadia a fait remarquer qu'il fallait d'abord du miel. On a donc toute la saison pour se préparer, et Claire trouve que c'est beaucoup trop long. Ton nom est en haut de la liste des invités.",
    "On te prépare quelque chose. Claire dit que c'est une surprise. Nadia dit que Léo est au courant, donc que ce n'en est plus une. Indice\u{202F}: ça bourdonne. Si tu croises Léo, fais semblant de rien.",
    "Première récolte de la saison\u{202F}! Onze kilos de miel de tilleul, couleur d'ambre. Claire voulait tout mettre en pots tout de suite, Nadia voulait goûter chaque cadre pour être sûre. On a fait les deux, et on a mal au ventre. Ta ruche s'est mise au travail, elle aussi\u{202F}: on viendra récolter avec toi.",
    "On a commandé deux cents lampions pour le verger. Claire en voulait trois cents. Nadia a demandé où on accrocherait les trois cents. Claire a dit\u{202F}: partout. Nadia a dit\u{202F}: justement. Il y en aura deux cents, et Claire en a caché cinquante dans la grange.",
    "Plus que quelques jours. Le verger est fauché, les tables sont montées, Odile a fait un plan de table en couleurs. Claire dit qu'on est prêtes, Nadia dit qu'on ne l'est jamais. Une seule chose nous tracasse\u{202F}: Marcel a recompté les chaises, et il dit qu'il y en a une de trop. Nous, on en compte le bon nombre.",
];

pub const MARCEL_LETTERS: [&str; 5] = [
    "Ronde de 23 h 40. Ronces arrachées derrière ta maison. Terre retournée. Neuf carrés. Compté deux fois. Neuf. Rien à signaler.",
    "Ronde de 0 h 10. Chèvre sur la route du pont. M'a suivi jusqu'à ton portail. A mangé une page de mon registre. Celle de mardi. Mardi, il ne s'était rien passé. Donc, rien à signaler.",
    "Ronde de 22 h 50. Ruche\u{202F}: bourdonnement normal. Poules couchées. Chèvre debout. Au retour, une silhouette près du poulailler. Approché. Plus personne. Sûrement le sapin. Le sapin bouge pas, je sais.",
    "Ronde de 1 h 05. Lumière au moulin de Sam. Une fenêtre. Frappé à la porte du bas. Personne. Elle s'est ouverte toute seule, elle ferme mal. Une tasse sur la table. Froide. Rien à signaler.",
    "La fête du miel approche. Odile m'a donné la liste des invités. Douze maisons. J'ai compté. Douze. Je garderai l'entrée. Un conseil, comme l'autre fois\u{202F}: si quelqu'un arrive sans être sur la liste, laisse faire. Moi aussi, je laisserai faire.",
];

pub const CHOICES: [Choice; 12] = [
    choice(
        "seeds",
        66,
        "Dans le premier carré, on sème quoi\u{202F}?",
        ["Des radis", "Des fraises"],
        76,
        [
            "Les radis pointent déjà, tout roses, comme tu l'as voulu.",
            "Les fraisiers ont déjà leurs premières fleurs, comme tu l'as voulu.",
        ],
    ),
    choice(
        "coop",
        71,
        "Le poulailler, on le peint de quelle couleur\u{202F}?",
        ["Rouge", "Vert"],
        80,
        [
            "Notre poulailler est rouge comme une crête, merci pour la couleur.",
            "Notre poulailler est vert pomme, merci pour la couleur.",
        ],
    ),
    choice(
        "bench",
        73,
        "Le banc, je le peins en vert ou je laisse le bois\u{202F}?",
        ["Peins-le en vert", "Laisse le bois"],
        83,
        [
            "Il est vert maintenant. Comme tu voulais.",
            "Jai laissé le bois. Il brille un peu. Comme tu voulais.",
        ],
    ),
    choice(
        "hive",
        75,
        "La ruche, elle sera de quelle couleur\u{202F}?",
        ["Jaune", "Bleue"],
        79,
        [
            "Couleur retenue\u{202F}: jaune, conformément à ton choix.",
            "Couleur retenue\u{202F}: bleu, conformément à ton choix.",
        ],
    ),
    choice(
        "goat_bell",
        84,
        "Au cou de Capucine, une clochette ou un ruban\u{202F}?",
        ["Une clochette", "Un ruban"],
        90,
        [
            "Maintenant, avec sa clochette, je l'entends venir depuis le pont.",
            "Avec son ruban, elle est très élégante. Je l'entends toujours pas venir.",
        ],
    ),
    choice(
        "flag",
        86,
        "Sur le drapeau de la cabane, je dessine quoi\u{202F}?",
        ["Une tête de mort", "Une abeille"],
        93,
        [
            "Le drapeau pirate flotte sur la cabane et Biscuit a peur de la tête de mort\u{202F}!!",
            "Le drapeau à l'abeille flotte sur la cabane et Nadia dit qu'il est trop beau\u{202F}!!",
        ],
    ),
    choice(
        "goat_rope",
        87,
        "La chèvre, on l'attache\u{202F}?",
        ["Oui, attache-la", "Non, laisse-la libre"],
        94,
        [
            "Me voilà attachée au sapin, avec une corde de trois mètres. J'ai goûté la corde.",
            "Me voilà libre dans tout le jardin. J'ai goûté tout le jardin.",
        ],
    ),
    choice(
        "fence",
        88,
        "Autour du potager, une barrière ou une haie\u{202F}?",
        ["Une barrière en bois", "Une haie de lavande"],
        97,
        [
            "La barrière de Paulo tient bon, et les poules restent dehors.",
            "La lavande a pris, et les abeilles ne la quittent plus.",
        ],
    ),
    choice(
        "rooster",
        91,
        "Un coq au poulailler\u{202F}?",
        ["Oui, un coq", "Non, pas de coq"],
        101,
        [
            "Le coq s'appelle Gaspard. Il chante à cinq heures, et Gisèle avait raison.",
            "Toujours pas de coq. Pépite boude, Gisèle dort jusqu'à huit heures.",
        ],
    ),
    choice(
        "garland",
        96,
        "Pour la guirlande, des ampoules jaunes ou de toutes les couleurs\u{202F}?",
        ["Jaunes", "De toutes les couleurs"],
        104,
        [
            "Elle brille en jaune sous ton porche, comme du miel.",
            "Elle brille de toutes les couleurs sous ton porche, Léo est fier.",
        ],
    ),
    choice(
        "vane",
        100,
        "Sur la girouette, je mets un coq ou une abeille\u{202F}?",
        ["Un coq", "Une abeille"],
        107,
        [
            "Le coq de la girouette brille au soleil. La nuit, il tourne toujours vers le puits.",
            "L'abeille de la girouette brille au soleil. La nuit, elle tourne toujours vers le puits.",
        ],
    ),
    choice(
        "scarecrow",
        102,
        "Contre les merles, un épouvantail ou des moulinets\u{202F}?",
        ["Un épouvantail", "Des moulinets"],
        110,
        [
            "Lépouvantail porte ma vieille veste. Les merles ont peur. Moi aussi un peu.",
            "Les moulinets tournent au vent. Les merles sont partis. Léo est resté.",
        ],
    ),
];

/// Sam's season 2 Cartes postales, in order; one line of text per line on the card.
pub const ROUTE: [City; 8] = [
    city(
        "Mestia",
        "Géorgie",
        43.05,
        42.73,
        "Des tours de pierre partout dans le village, une par famille, tu savais\u{202F}?\nAutrefois, on s'y enfermait quand ça tournait mal. Maintenant, on y range le foin.\nLe glacier est juste au-dessus, il craque la nuit.\nJ'ai dormi chez une dame qui sert du fromage à chaque repas, petit déjeuner compris.",
    ),
    city(
        "Erevan",
        "Arménie",
        40.18,
        44.51,
        "La ville est rose. Toute la pierre est rose, même les escaliers.\nLe matin, l'Ararat flotte au-dessus des toits, sans sa base, comme posé sur la brume.\nUn vieux monsieur m'a vendu un abricot sec en me racontant sa vie.\nJe n'ai pas tout compris. L'abricot, oui.",
    ),
    city(
        "Bakou",
        "Azerbaïdjan",
        40.41,
        49.87,
        "Ici, le vent souffle tellement qu'il a un nom. Deux, même.\nAu bord de la Caspienne, on joue au backgammon en claquant les pions.\nJ'ai perdu trois parties contre un garçon de dix ans.\nIl m'a dit que je jouais comme un cartographe\u{202F}: trop lentement, en regardant partout.",
    ),
    city(
        "Ispahan",
        "Iran",
        32.65,
        51.67,
        "Une place si grande qu'on pourrait y poser tout le village, rivière comprise.\nSous les ponts, les gens chantent, parce que l'écho est bon.\nJ'ai essayé. Un monsieur m'a donné une pièce pour que j'arrête.\nLe thé se boit avec un sucre qu'on garde entre les dents.",
    ),
    city(
        "Samarcande",
        "Ouzbékistan",
        39.65,
        66.96,
        "Des coupoles bleues, d'un bleu que je n'avais jamais vu, même sur une carte.\nMon grand-père avait appuyé fort sur cette croix-là.\nJe comprends pourquoi.\nLe pain est rond, avec un dessin au milieu, et on ne le pose jamais à l'envers.",
    ),
    city(
        "Almaty",
        "Kazakhstan",
        43.24,
        76.89,
        "Des pommes partout. Paraît que la pomme vient d'ici, des forêts au-dessus de la ville.\nJ'en ai croqué une sauvage\u{202F}: petite, dure, acide.\nRose n'en ferait rien. Moi, je l'ai finie.\nLes montagnes restent blanches tout l'été et regardent la ville de haut.",
    ),
    city(
        "Lac Issyk-Koul",
        "Kirghizistan",
        42.45,
        77.25,
        "Un lac si grand qu'il a des vagues, en pleine montagne.\nIl ne gèle jamais, tu savais\u{202F}? Il est un peu salé, comme s'il avait pleuré.\nJ'ai dormi sous une yourte, chez une famille qui élève des chevaux.\nLe petit dernier m'a appris à compter jusqu'à dix en kirghiz. Je bloque à sept.",
    ),
    city(
        "Darvaza",
        "Turkménistan",
        40.25,
        58.44,
        "Un trou dans le désert, qui brûle depuis cinquante ans.\nLa nuit, on le voit de très loin, comme une lanterne posée sur le sable.\nJ'ai pensé à la fenêtre du haut de ta maison, je ne sais pas pourquoi.\nIl fait chaud devant, et froid dans le dos.\nLe chauffeur a fait cuire des œufs au bord. Moi, j'ai gardé mes distances.",
    ),
];
