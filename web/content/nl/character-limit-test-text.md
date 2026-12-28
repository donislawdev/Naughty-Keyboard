---
title: Tekst van 1000 tekens of elke andere exacte lengte
url: /nl/handleidingen/tekst-van-1000-tekens/
linkTitle: Tekst van exacte lengte
seoTitle: Tekst van 1000 tekens om de limiet van een veld te testen
description: Kopieer een tekst van precies 10, 50, 100, 255, 500 of 1000 tekens, of maak er een tot 100.000, om een tekenlimiet te testen en te zien waar een veld afkapt.
lead: "Om een tekenlimiet te testen heb je teksten van een exacte lengte nodig: een net onder de limiet, een precies op de limiet en een die er één teken overheen gaat. Maak hier een tekst van elke lengte, of kopieer er een voor de gebruikelijkste limieten."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Hoe test ik een tekenlimiet?

Met drie lengtes: één onder de limiet, precies de limiet en één erboven. Dat is grenswaardeanalyse toegepast op lengte, en het defect zit op de rand: een veld dat 49 en 50 tekens bewaart en 51 stilletjes afkapt, lijkt goed met elke kortere tekst. Het veld moet de eerste twee helemaal bewaren. De derde mag het weigeren met een melding, of het mag bij de limiet zichtbaar stoppen met tekst aannemen, maar het mag nooit een afgekapte waarde bewaren zonder dat te zeggen.

## Wat is een counterstring?

Een tekst van getallen en sterretjes, zoals `*3*5*7*10*`, waarin elk getal de positie is van het sterretje erna. Kapt een veld de tekst af, dan zegt het laatste getal waar: eindigt de opgeslagen waarde op `*48*`, dan heeft het veld 48 tekens bewaard. Elke tekst hieronder is een counterstring van precies de aangegeven lengte.

## 10 tekens

{{< limit-text 10 >}}

## 50 tekens

{{< limit-text 50 >}}

## 100 tekens

{{< limit-text 100 >}}

## 255 tekens

{{< limit-text 255 >}}

## 500 tekens

{{< limit-text 500 >}}

## 1000 tekens

{{< limit-text 1000 >}}

## Zijn 50 tekens altijd 50?

Nee. ‘50 tekens’ is voor elk deel van een applicatie een ander getal. De `maxlength` van een browser telt UTF-16-eenheden, dus een emoji telt voor twee. Een databasekolom kan tekens of bytes tellen, en een letter buiten ASCII, zoals ë, is twee bytes of meer. Een mens telt wat hij ziet. Dezelfde 50 tekens, van verschillende letters gemaakt:

{{< limit-fills >}}

Een veld dat vijftig letters `a` bewaart en een van de andere teksten afkapt, heeft je verteld wat het echt telt. [nkb boundary](/docs/cli/boundary/) legt uit welk deel van een applicatie wat telt.

## Hoe krijg ik tekst voor een andere limiet?

In het palet neemt **Length limit**, in het venster met waarden, elke limiet aan, geteld in tekens, codepunten, UTF-16-eenheden of bytes. Daarna typen de sneltoetsen de waarden een voor een: letters, tekens van meerdere bytes, emoji en counterstrings. Op de opdrachtregel:

```console
$ nkb boundary --max-length 72 --format lines
```

De teksten op deze pagina komen uit dezelfde functie, dus het zijn precies de teksten die het palet typt. Voor de andere waarden die je in een tekstveld wilt proberen, zie de [testcases voor een tekstveld](/test-cases-for-a-text-field/).
