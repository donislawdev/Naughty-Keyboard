+++
source = "e20a421c1dc0"
title = "Naughty Keyboard\u00A0: données qui cassent les formulaires"
description = "Tapez des valeurs de test difficiles dans n'importe quel champ avec un raccourci\u00A0: espaces invisibles, dates impossibles, formules. Gratuit et hors ligne."

[hero]
eyebrow = "GUI + CLI"
title = "Votre formulaire marche."
turn = "Jusqu'à ce que quelqu'un tape ceci."
lead = "**Naughty Keyboard** tape la prochaine valeur difficile dans le champ où vous êtes, avec un seul raccourci. {values} valeurs dans {packs} paquets, et chacune dit ce qu'elle casse d'habitude et ce que fait à la place une application correcte."
facts = [
  "Gratuit et open source, GPL-3.0",
  "Ni télémétrie ni connexion réseau",
  "Tape sous Windows, macOS et Linux",
]
chord_says = "tape la valeur suivante"
rows_label = "Quatre valeurs et ce qu'elles font à un formulaire"
rows = [
  { ref = "magic-values/word-null", says = "revient vide" },
  { ref = "export-breakers/formula-equals", says = "s'exporte comme une formule" },
  { ref = "dates-impossible/feb-30", says = "devient le 2 mars" },
  { ref = "whitespace/trailing-space", says = "compte introuvable" },
]

[tools]
eyebrow = "Outils en ligne"
title = "Vérifiez un texte ici même, sans rien installer"
text = "Trouvez les caractères cachés, comptez ceux que vous voyez, comparez deux textes qui semblent identiques ou créez un texte de longueur exacte. Les outils tournent dans votre navigateur et le texte ne quitte pas la page."

[catalogue]
eyebrow = "Le catalogue"
title = "Des valeurs que votre formulaire n'a jamais vues"
text = "Elles ne sont ni astucieuses ni secrètes. La plupart viennent de vrais utilisateurs et de vraies données, quelques-unes sont des vérifications classiques de l'échappement, et personne ne les tape à la main parce que c'est fastidieux."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Cas de test pour un champ de texte, valeur par valeur" }

[steps]
eyebrow = "Comment ça marche"
title = "Trois étapes, et le curseur ne quitte pas le champ"
items = [
  { title = "Cliquez dans un champ", text = "Dans n'importe quelle application\u00A0: un navigateur, un logiciel de bureau, un terminal." },
  { title = "Appuyez sur", chord = "Alt+Shift+N", text = "La palette vide la ligne et tape la valeur suivante du paquet. Elle ne prend jamais le focus du clavier, le curseur reste donc là où vous l'avez mis." },
  { title = "Regardez le résultat", text = "Quand une valeur casse quelque chose, [[Alt+Shift+B]] copie un bloc de rapport pour le ticket\u00A0: quelle valeur, tapée comment, de quelle taille, et si tout est arrivé." },
]

[packs]
eyebrow = "{packs} paquets, {values} valeurs"
title = "Choisissez un paquet selon ce que vous testez"
text = "Chaque valeur dit ce qu'elle casse d'habitude et ce que fait une application correcte. Les paquets sont utilisables gratuitement sous licence CC BY 4.0."
link = "Tous les paquets et toutes les valeurs"

[cli]
eyebrow = "Ligne de commande"
title = "Fait aussi pour les scripts"
text = "`nkb` affiche n'importe quel paquet en JSON, en CSV ou avec une valeur par ligne, échappée ou brute. Les valeurs vont sur la sortie standard et le bilan sur la sortie d'erreur, un fichier redirigé ne contient donc que des valeurs. Chaque commande a des codes de sortie sur lesquels un pipeline peut réagir."
link = "Toutes les commandes et options"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Ce qu'il ne fait jamais"
title = "Un outil qui tape dans d'autres fenêtres doit mériter la confiance"
text = "Chacun de ces points est une promesse, et la plupart sont gardées par un test du dépôt qui fait échouer la compilation dès qu'une promesse est rompue."
link = "Ce qu'il lit, ce qu'il écrit et comment le vérifier"
items = [
  { title = "Aucune connexion réseau", text = "Pas de télémétrie, pas de recherche de mises à jour, rien de téléchargé pendant qu'il tourne." },
  { title = "Ne lit pas le contenu des fenêtres", text = "Seulement le type de l'élément qui a le focus et le nom de fichier de son programme. Jamais un titre, un texte ou une valeur." },
  { title = "Le presse-papiers, seulement à votre demande", text = "Le bloc de rapport, le mode presse-papiers et les boutons Copy y écrivent, et un champ de la fenêtre Tools le lit quand vous y collez quelque chose, toujours après une touche ou un clic. Il ne colle jamais rien à votre place dans un autre programme." },
  { title = "Aucune interception du clavier", text = "Ses raccourcis sont enregistrés auprès du système, qui ne lui signale que ces combinaisons et aucune autre touche." },
  { title = "Aucun droit d'administrateur", text = "Il n'en demande pas et n'élève pas ses propres privilèges." },
  { title = "Un paquet est accepté en entier ou pas du tout", text = "Un fichier de paquet est vérifié avant d'être lu, et refusé à la moindre erreur." },
]

[cta]
title = "Trouvez le défaut avant vos utilisateurs"
text = "Gratuit, sans compte, sans télémétrie. La palette et la ligne de commande, pour Windows, macOS et Linux."
+++
