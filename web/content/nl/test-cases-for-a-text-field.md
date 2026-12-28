---
title: Testcases voor een tekstveld
url: /nl/handleidingen/testcases-voor-een-tekstveld/
seoTitle: Testcases voor een tekstveld - voorbeelden met waarden
description: "Voorbeelden van testcases voor een tekstveld, waarde voor waarde: leeg en onzichtbaar, lengtelimieten, Unicode, getallen, datums en export."
lead: Een tekstveld test je met de waarden die het echt gaat krijgen, niet alleen met de waarde waarvoor het formulier is ontworpen. Dit zijn de gevallen, elk met een echte waarde en wat die meestal stukmaakt.
source: "aa22de773741"
---

## Waarmee moet je een tekstveld testen?

Met wat gebruikers en gegevens er echt in zetten, naast de naam waarvoor het formulier is bedacht: helemaal niets, spaties die niemand ziet, een waarde precies op de lengtelimiet en een net erover, letters buiten ASCII, getallen en datums die anders zijn geschreven, woorden die een parser als iets anders leest, en tekens die pas bij de export problemen geven. De onderdelen hieronder nemen ze een voor een door. Elke waarde komt uit de [catalogus](/packs/), met wat die meestal stukmaakt, en leidt naar wat een goede applicatie in plaats daarvan doet.

## Wat controleer ik na elke waarde?

Elke keer dezelfde vijf dingen:

1. **Is de waarde opgeslagen zoals getypt?** Open het record opnieuw en vergelijk.
2. **Zijn browser en server het eens?** Een waarde die het formulier accepteert en de server weigert, of andersom, is een van de meest voorkomende vondsten.
3. **Noemt de melding het probleem?** ‘Ongeldige invoer’ bij een waarde die één teken te lang is, is zelf al een defect.
4. **Overleeft de waarde de hele route?** Zoek hem op, bewerk hem, bekijk hem in een lijst.
5. **Overleeft de waarde de export?** Open de CSV of de spreadsheet die de applicatie maakt.

## Leeg, spaties en onzichtbare tekens

Test de grens tussen leeg en ingevuld. Een veld dat spaties aan de ene kant weghaalt en aan de andere niet, houdt een waarde over die voor de ene laag leeg is en voor de volgende gevuld.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Of zo'n teken in een tekst zit die je al hebt, laat [Onzichtbare tekens vinden](/tools/hidden-characters/) zien.

## Lengte en limieten

Test één teken onder de limiet, de limiet zelf en één erboven, en daarna een waarde ver eroverheen. Controleer of de limiet tekens of bytes telt: in UTF-8 is een letter buiten ASCII één teken en twee bytes of meer. Op de pagina [Tekst van exacte lengte](/character-limit-test-text/) staan teksten klaar om te kopiëren.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Letters buiten ASCII en Unicode

Test de letters die je gebruikers in hun naam hebben, en tekens die veranderen hoe tekst wordt geteld, vergeleken of getekend.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Woorden die een parser als iets anders leest

Test de woorden die ‘geen waarde’, ‘onwaar’ of ‘geen getal’ betekenen voor een programma ergens tussen het veld en de database.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Getallen

Test de kleinste en de grootste waarde die het veld accepteert en de getallen net daarbuiten, de uitersten van het getaltype, een negatieve waarde waar niemand die verwachtte, en getallen geschreven zoals in een ander land. Voor de grenzen van je eigen veld maakt [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) de waarden.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Datums

Test de eerste en de laatste dag die het veld accepteert en de dagen net daarbuiten, datums die niet bestaan, datums die je op twee manieren kunt lezen, en jaren buiten het gebruikelijke bereik. Voor het bereik van je eigen veld maakt [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) de waarden.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Waarden die pas bij de export stukgaan

Test wat er na het formulier gebeurt. Een waarde die door de validatie komt, kan nog steeds het bestand breken dat de applicatie exporteert, en de spreadsheet van wie het opent.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Bestandsnamen

Test een veld waarvan de waarde een bestandsnaam wordt met namen die een bestandssysteem weigert of anders leest.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Hoe ga ik ze allemaal snel langs?

Met het palet, één sneltoets per waarde: klik in het veld, druk op {{< kbd "Alt+Shift+N" >}}, bekijk het resultaat en druk opnieuw voor de volgende. Maakt een waarde iets stuk, dan kopieert {{< kbd "Alt+Shift+B" >}} een meldingsblok voor het ticket. De [eerste stappen](/docs/getting-started/) kosten ongeveer twee minuten.

Voor een geautomatiseerde test geeft `nkb emit` elk pakket als JSON, CSV of één waarde per regel:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

De catalogus bevat {{< count "value" >}} waarden in {{< count "pack" >}} pakketten, en [de pagina's van de pakketten](/packs/) tonen ze allemaal.
