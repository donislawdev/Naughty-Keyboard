---
title: Cas de test pour un champ de texte
url: /fr/guides/cas-de-test-champ-de-texte/
seoTitle: Cas de test pour un champ de texte - exemples réels
description: "Exemples de cas de test pour un champ de saisie, valeur par valeur\u00A0: vide et invisible, limites de longueur, Unicode, nombres, dates et exports."
lead: Un champ de texte se teste avec les valeurs qu'il recevra vraiment, pas seulement avec celle pour laquelle le formulaire a été conçu. Voici les cas, chacun avec une vraie valeur et ce qu'elle casse d'habitude.
source: "aa22de773741"
---

## Avec quoi faut-il tester un champ de texte&nbsp;?

Avec ce que les utilisateurs et les données y mettent vraiment, au-delà du nom pour lequel le formulaire a été pensé&nbsp;: rien du tout, des espaces que personne ne voit, une valeur pile à la limite de longueur et une autre juste au-dessus, des lettres hors ASCII, des nombres et des dates écrits autrement, des mots qu'un analyseur lit comme autre chose, et des caractères qui ne posent problème qu'à l'export. Les sections ci-dessous les prennent un par un. Chaque valeur vient [du catalogue](/packs/), avec ce qu'elle casse d'habitude, et mène à ce que fait à la place une application correcte.

## Que vérifier après chaque valeur&nbsp;?

Les cinq mêmes choses à chaque fois&nbsp;:

1. **Est-elle enregistrée telle quelle&nbsp;?** Rouvrez la fiche et comparez.
2. **Le navigateur et le serveur sont-ils d'accord&nbsp;?** Une valeur que le formulaire accepte et que le serveur refuse, ou l'inverse, est l'une des trouvailles les plus courantes.
3. **Le message nomme-t-il le problème&nbsp;?** «&nbsp;Saisie invalide&nbsp;» pour une valeur trop longue d'un caractère est un défaut en soi.
4. **Survit-elle à l'aller-retour&nbsp;?** Cherchez-la, modifiez-la, regardez-la dans une liste.
5. **Survit-elle à l'export&nbsp;?** Ouvrez le CSV ou le tableau que produit l'application.

## Vide, espaces et caractères invisibles

Testez la frontière entre vide et rempli. Un champ qui retire les espaces d'un côté et pas de l'autre finit avec une valeur vide pour une couche et remplie pour la suivante.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Pour savoir si un texte que vous avez déjà cache un tel caractère, collez-le dans le [détecteur de caractères invisibles](/tools/hidden-characters/).

## Longueur et limites

Testez un caractère de moins que la limite, la limite elle-même et un de plus, puis une valeur bien au-delà. Vérifiez si la limite compte des caractères ou des octets&nbsp;: en UTF-8, une lettre hors ASCII est un caractère et deux octets ou plus. La page [texte de longueur exacte](/character-limit-test-text/) en a de tout prêts à copier.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Lettres hors ASCII et Unicode

Testez les lettres que vos utilisateurs ont dans leur nom, et les caractères qui changent la façon dont le texte est compté, comparé ou affiché.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Des mots qu'un analyseur lit comme autre chose

Testez les mots qui veulent dire «&nbsp;pas de valeur&nbsp;», «&nbsp;faux&nbsp;» ou «&nbsp;pas un nombre&nbsp;» pour un programme quelque part entre le champ et la base de données.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Nombres

Testez la plus petite et la plus grande valeur que le champ accepte et les nombres juste en dehors, les extrêmes du type numérique, une valeur négative là où on n'en attend pas, et des nombres écrits comme dans un autre pays. Pour les bornes de votre propre champ, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) fabrique les valeurs.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Dates

Testez le premier et le dernier jour que le champ accepte et les jours juste en dehors, des dates qui n'existent pas, des dates qui se lisent de deux façons, et des années hors de la plage habituelle. Pour la plage de votre propre champ, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) fabrique les valeurs.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Des valeurs qui ne cassent qu'à l'export

Testez ce qui se passe après le formulaire. Une valeur qui passe la validation peut encore abîmer le fichier que l'application exporte, et le tableur de la personne qui l'ouvre.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Noms de fichiers

Testez un champ dont la valeur devient un nom de fichier avec des noms qu'un système de fichiers refuse ou lit autrement.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Comment les parcourir tous rapidement&nbsp;?

Avec la palette, un raccourci par valeur&nbsp;: cliquez dans le champ, appuyez sur {{< kbd "Alt+Shift+N" >}}, regardez le résultat et appuyez de nouveau pour la suivante. Quand une valeur casse quelque chose, {{< kbd "Alt+Shift+B" >}} copie un bloc de rapport pour le ticket. Le guide pour [bien commencer](/docs/getting-started/) prend environ deux minutes.

Pour un test automatisé, `nkb emit` affiche n'importe quel paquet en JSON, en CSV ou avec une valeur par ligne&nbsp;:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Le catalogue contient {{< count "value" >}} valeurs dans {{< count "pack" >}} paquets, et [les pages des paquets](/packs/) les montrent toutes.
