---
title: Détecteur de caractères invisibles
url: /fr/outils/detecteur-de-caracteres-invisibles/
seoTitle: Détecteur de caractères invisibles - trouver et supprimer
description: "Collez un texte pour trouver chaque caractère invisible\u00A0: espace sans chasse, espace insécable et autres. Voyez où il est et copiez le texte nettoyé."
lead: "Collez un texte pour voir chaque caractère qui ne se voit pas\u00A0: où il se trouve, comment il s'appelle, et le texte sans lui."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Qu'est-ce qu'un caractère invisible&nbsp;?

Un caractère qui occupe une place dans le texte et n'affiche rien à l'écran, ou seulement un vide. La plupart ont leur raison d'être&nbsp;: l'un dit où un long mot peut être coupé, un autre réunit plusieurs emojis en un seul, un troisième garde un nombre et son unité sur la même ligne. Ils posent problème quand ils voyagent avec un texte copié vers un endroit qui ne les attend pas. Un mot de passe avec une espace sans chasse à la fin est un autre mot de passe. Un nom qui contient une espace insécable reste introuvable quand on le cherche avec une espace ordinaire.

Les plus fréquents&nbsp;:

| Caractère | Nom | D'où il vient en général |
|---|---|---|
| `U+00A0` | espace insécable | pages web, traitements de texte, ponctuation française |
| `U+200B` | espace sans chasse | pages web qui laissent couper un long mot ou une adresse |
| `U+FEFF` | marque d'ordre des octets (BOM) | début d'un fichier enregistré par un programme Windows |
| `U+00AD` | trait d'union conditionnel | livres numériques et pages web qui coupent les mots |
| `U+202F` | espace fine insécable | nombres avec des espaces, ponctuation française, certains chatbots |
| `U+200E`, `U+200F` | marques de sens d'écriture | texte mêlé d'arabe ou d'hébreu, dates copiées depuis Windows |
| `U+2800` | braille vide | un nom «&nbsp;vide&nbsp;» dans un jeu ou une messagerie |

## Que change le texte nettoyé&nbsp;?

- Un caractère qui ne fait que se cacher est **retiré**&nbsp;: une espace sans chasse, un trait d'union conditionnel, une marque de sens d'écriture, un caractère de contrôle.
- Une espace d'un autre type devient une **espace ordinaire**, et une fin de ligne d'un autre type une fin de ligne ordinaire, pour que les mots ne se collent pas.
- Un caractère dont le texte a besoin **reste**. Un emoji famille est fait de trois emojis tenus par deux liants invisibles, et sans eux il se sépare en trois personnes. Le persan et le hindi écrivent certains mots avec les mêmes caractères.

Les espaces, tabulations et fins de ligne ordinaires restent en place, y compris aux extrémités du texte. Si le texte commence ou se termine par une espace, l'outil le dit.

## ChatGPT met-il des caractères cachés dans ses textes&nbsp;?

On y trouve parfois des espaces inhabituelles. En 2025, on a repéré l'espace fine insécable, `U+202F`, dans de longues réponses de certains modèles de ChatGPT. Collez le texte ci-dessus et vous verrez si le vôtre en contient.

Elles ne prouvent rien sur l'auteur du texte. Les mêmes espaces viennent des traitements de texte et des pages web, elles sont même normales dans un texte français, et le texte d'un chatbot n'en contient souvent aucune. Les retirer ne change pas un mot et ne fait pas passer un texte devant un programme qui juge la façon d'écrire.

## Des caractères cachés peuvent-ils porter un message&nbsp;?

Oui. Unicode possède un jeu de caractères d'étiquette, un pour chaque lettre, qui n'affichent rien, et une suite de sélecteurs de variante après un seul emoji peut contenir un texte entier. Une personne ne voit rien. Un programme qui lit le texte, chatbot compris, peut tout lire. C'est pourquoi on s'en sert pour glisser des consignes à un chatbot ou des mots à travers un filtre de messagerie. Quand l'outil en trouve un, il montre ce qu'il dit.

## Que ne trouve-t-il pas&nbsp;?

- **Les lettres qui ressemblent à d'autres**, comme la lettre cyrillique `U+0430` à la place du `a` latin. Elles sont visibles, rien n'est donc caché. [Comparer deux textes](/tools/compare-two-texts/) les trouve.
- **Le texte caché par son apparence**&nbsp;: des lettres blanches sur fond blanc, ou une taille de police nulle. Collé ici en texte brut, il se voit tout simplement.
- **Les fins de ligne, dans Firefox sous Windows et macOS.** Ce navigateur transforme les fins de ligne de Windows en fins de ligne simples avant qu'une page ne voie le texte collé.

Un texte peut avoir jusqu'à 200&nbsp;000 caractères.

## Comment tester mon propre formulaire avec eux&nbsp;?

Tapez-les dedans et regardez ce qu'il garde. Le paquet [whitespace](/packs/whitespace/) contient ces caractères comme valeurs prêtes à l'emploi, chacune avec ce qu'elle casse, et les [chaînes de test Unicode](/unicode-test-strings/) couvrent le reste des textes difficiles. Dans un terminal, `nkb tool inspect` dit la même chose d'un fichier&nbsp;: [nkb tool inspect](/docs/cli/tool/inspect/).
