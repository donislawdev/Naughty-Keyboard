---
title: Comparer deux textes
url: /fr/outils/comparer-deux-textes/
seoTitle: Comparer deux textes en ligne - la différence cachée
description: "Deux textes semblent identiques et ne le sont pas\u00A0? Collez les deux et voyez chaque caractère qui diffère\u00A0: lettres ressemblantes, espaces cachées, accents."
lead: Pour deux textes qui semblent identiques et sont traités comme différents. Collez les deux pour voir s'ils sont identiques, et chaque caractère qui diffère, avec son nom.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Quand est-ce utile&nbsp;?

Quand vos yeux disent «&nbsp;identiques&nbsp;» et qu'un programme dit «&nbsp;non&nbsp;»&nbsp;: une connexion qui échoue avec un nom bien tapé, une recherche qui ne trouve pas un mot pourtant bien là, deux lignes d'un tableau qui refusent de correspondre, un contrôle qui laisse passer deux fois le même nom. Une comparaison ordinaire signale la ligne. Celle-ci dit de quel caractère il s'agit, même s'il ne se voit pas.

## Pourquoi deux textes d'apparence identique diffèrent-ils&nbsp;?

Il y a cinq raisons habituelles, et l'outil dit laquelle&nbsp;:

- **Un accent écrit de deux façons.** `é` peut être un seul caractère, ou un `e` suivi d'un accent séparé. macOS enregistre les noms de fichiers de la seconde façon, la plupart des claviers tapent la première.
- **Un caractère caché**, comme une espace sans chasse ou une espace insécable arrivée avec un texte copié. Le [détecteur de caractères invisibles](/tools/hidden-characters/) les trouve dans un seul texte et les retire.
- **Une espace ou une fin de ligne au début ou à la fin**, qu'une cellule ou une ligne copiée apporte souvent.
- **Une lettre d'un autre alphabet, d'aspect identique.** La lettre cyrillique `U+0430` ressemble au `a` latin. C'est ainsi que l'on fabrique une fausse adresse de banque.
- **Une autre forme du même caractère**&nbsp;: un `Ａ` large tapé sur un clavier japonais, ou `ﬁ` en un seul signe, copié d'un PDF.

## Les majuscules et les minuscules comptent-elles&nbsp;?

Oui. Chaque caractère compte, `Anna` et `anna` sont donc différents, et l'outil montre les deux lettres.

## Quelle longueur peuvent avoir les textes&nbsp;?

Jusqu'à 200&nbsp;000 caractères chacun. Quand les deux ont peu en commun, il n'y a pas de liste de différences utile, et l'outil le dit au lieu d'en dessiner une.

## Peut-on le faire en ligne de commande&nbsp;?

Oui. `nkb tool compare` donne la même réponse pour deux fichiers, et son code de sortie dit s'il y a une différence, un script peut donc l'interroger. Voir [nkb tool compare](/docs/cli/tool/compare/). Pour tester comment votre propre système traite de telles paires, prenez le paquet [look-alike-pairs](/packs/look-alike-pairs/).
