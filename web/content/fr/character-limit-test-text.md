---
title: Texte de 1000 caractères ou de toute longueur exacte
url: /fr/guides/texte-de-1000-caracteres/
linkTitle: Texte de longueur exacte
seoTitle: Texte de 1000 caractères pour tester un champ
description: "Copiez un texte de 10, 50, 100, 255, 500 ou 1000 caractères exactement, ou créez-en un jusqu'à 100\u00A0000 pour voir où un champ coupe la saisie."
lead: "Pour tester une limite de caractères, il faut des textes de longueur exacte\u00A0: un juste en dessous, un exactement à la limite et un qui la dépasse d'un caractère. Créez ici la longueur voulue ou copiez un texte pour les limites les plus courantes."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Comment tester une limite de caractères&nbsp;?

Avec trois longueurs&nbsp;: une de moins que la limite, exactement la limite et une de plus. C'est l'analyse des valeurs limites appliquée à la longueur, et le défaut se cache au bord&nbsp;: un champ qui garde 49 et 50 caractères et en coupe 51 sans rien dire semble correct avec tout texte plus court. Le champ doit garder les deux premiers en entier. Il peut refuser le troisième avec un message, ou bloquer la saisie à la limite de façon visible, mais jamais garder une valeur coupée sans le dire.

## Qu'est-ce qu'un counterstring&nbsp;?

Un texte fait de nombres et d'astérisques, comme `*3*5*7*10*`, où chaque nombre donne la position de l'astérisque qui le suit. Quand un champ coupe le texte, le dernier nombre dit où&nbsp;: une valeur enregistrée qui finit par `*48*` signifie que le champ a gardé 48 caractères. Chaque texte ci-dessous est un counterstring de la longueur exacte annoncée.

## 10 caractères

{{< limit-text 10 >}}

## 50 caractères

{{< limit-text 50 >}}

## 100 caractères

{{< limit-text 100 >}}

## 255 caractères

{{< limit-text 255 >}}

## 500 caractères

{{< limit-text 500 >}}

## 1000 caractères

{{< limit-text 1000 >}}

## 50 caractères font-ils toujours 50&nbsp;?

Non. «&nbsp;50 caractères&nbsp;» est un nombre différent pour chaque partie d'une application. Le `maxlength` d'un navigateur compte des unités UTF-16, un emoji en vaut donc deux. Une colonne de base de données peut compter des caractères ou des octets, et une lettre hors ASCII, comme é, fait deux octets ou plus. Une personne compte ce qu'elle voit. Les mêmes 50 caractères, faits de lettres différentes&nbsp;:

{{< limit-fills >}}

Un champ qui garde cinquante lettres `a` et coupe l'un des autres textes vous a dit ce qu'il compte vraiment. [nkb boundary](/docs/cli/boundary/) explique quelle partie d'une application compte quoi.

## Comment obtenir un texte pour une autre limite&nbsp;?

Dans la palette, **Length limit**, dans la fenêtre des valeurs, accepte n'importe quelle limite, comptée en caractères, en points de code, en unités UTF-16 ou en octets. Les raccourcis tapent ensuite ses valeurs une à une&nbsp;: lettres, caractères de plusieurs octets, emojis et counterstrings. En ligne de commande&nbsp;:

```console
$ nkb boundary --max-length 72 --format lines
```

Les textes de cette page viennent de la même fonction, ce sont donc exactement ceux que tape la palette. Pour les autres valeurs à essayer dans un champ de texte, voir les [cas de test pour un champ de texte](/test-cases-for-a-text-field/).
