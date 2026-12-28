---
title: Compteur de caractères
url: /fr/outils/compteur-de-caracteres/
seoTitle: Compteur de caractères en ligne - avec et sans espaces
description: Comptez les caractères d'un texte avec et sans espaces, ses mots, ses lignes et ses octets, et voyez s'il tient dans une limite. Rien n'est envoyé.
lead: Tapez ou collez un texte pour voir combien de caractères, de mots et de lignes il contient. Indiquez une limite et vous verrez aussi si le texte y tient quand c'est un navigateur, une base de données ou une personne qui compte.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Que compte chaque nombre&nbsp;?

- **Les caractères** sont ce que vous voyez comme un seul signe&nbsp;: une lettre, un chiffre, un espace, une fin de ligne. Un emoji fait de plusieurs parties en est un, une lettre avec son accent aussi.
- **Sans espaces** laisse de côté les espaces, les tabulations et les fins de ligne.
- **Les mots** sont les morceaux entre les espaces. «&nbsp;Rendez-vous&nbsp;» est donc un seul mot, et un tiret isolé aussi.
- **Les lignes** sont celles que vous faites avec la touche Entrée. Une longue ligne qui se replie pour tenir dans le cadre reste une seule ligne.

Les nombres changent pendant la frappe. Un texte peut avoir jusqu'à un million de caractères environ.

## Pourquoi un autre compteur donne-t-il un nombre différent&nbsp;?

Parce que les programmes comptent ce qu'ils enregistrent, pas ce que vous voyez. Un caractère à l'écran peut en contenir plusieurs&nbsp;:

| Ressemble à un caractère | Points de code | Unités UTF-16 | Octets |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, une lettre et un accent séparé | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Et chaque programme choisit l'une des façons de compter&nbsp;:

| Compté en | Qui compte ainsi |
|---|---|
| caractères tels qu'une personne les voit | la personne qui a écrit «&nbsp;50 caractères au maximum&nbsp;» dans une spécification |
| points de code | `varchar(n)` dans PostgreSQL, `len()` en Python |
| unités UTF-16 | `maxlength` dans un navigateur, `length` en JavaScript et en Java, `nvarchar(n)` dans SQL Server |
| octets | `varchar(n)` dans SQL Server, `strlen()` en PHP, `len()` en Go |

C'est pourquoi un formulaire peut accepter un texte que la base de données coupe ensuite. La fin de ligne est un piège à part&nbsp;: elle vaut un caractère pour `maxlength`, et deux quand le formulaire est envoyé.

## Comment compter les caractères dans Excel et Word&nbsp;?

- **Dans Excel**, tapez **=NBCAR(A1)** dans une cellule vide pour obtenir la longueur du texte de la cellule A1, espaces compris. Beaucoup d'emojis comptent pour deux, ou pour un dans un classeur en [version de compatibilité 2](https://support.microsoft.com/excel/compatibility-versions).
- **Dans Word**, cliquez sur le nombre de mots dans la barre en bas de la fenêtre. Une petite fenêtre s'ouvre avec les caractères, avec et sans espaces, et les lignes.

## Comment tester une limite dans un formulaire&nbsp;?

Cette page vous dit quelle est la longueur d'un texte. Pour voir où un champ coupe, il faut l'inverse, un texte de longueur exacte&nbsp;: un juste en dessous de la limite, un exactement à la limite et un au-dessus. [Créez-le ici](/character-limit-test-text/), avec les quatre mêmes façons de compter. Si votre texte vient d'une page web ou d'un chatbot et que le nombre semble trop élevé, cherchez-y des [caractères invisibles](/tools/hidden-characters/).
