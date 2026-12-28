---
title: Twee teksten vergelijken
url: /nl/tools/teksten-vergelijken/
seoTitle: Teksten vergelijken online - vind het verborgen verschil
description: "Lijken twee teksten gelijk en zijn ze het niet? Plak ze allebei en zie elk teken dat verschilt, met de Unicode-naam: dubbelgangers, spaties, accenten."
lead: Voor twee teksten die er hetzelfde uitzien en als verschillend worden behandeld. Plak ze allebei en zie of ze gelijk zijn, en elk teken dat verschilt, met zijn naam.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Wanneer helpt dit?

Als je ogen ‘gelijk’ zeggen en een programma ‘nee’: inloggen mislukt met een goed getypte naam, een zoekopdracht vindt een woord niet dat er gewoon staat, twee rijen van een spreadsheet willen niet overeenkomen, een controle laat dezelfde naam twee keer toe. Een gewone vergelijking markeert de regel. Deze zegt om welk teken het gaat, ook als je het niet kunt zien.

## Waarom zijn twee teksten die er gelijk uitzien niet gelijk?

Er zijn vijf gewone redenen, en de tool zegt welke het is:

- **Een accent op twee manieren geschreven.** `é` kan één teken zijn, of een `e` gevolgd door een los accent. macOS bewaart bestandsnamen op de tweede manier, de meeste toetsenborden typen de eerste.
- **Een verborgen teken**, zoals een spatie zonder breedte of een vaste spatie die met een gekopieerde tekst is meegekomen. [Onzichtbare tekens vinden](/tools/hidden-characters/) spoort ze op in één tekst en haalt ze eruit.
- **Een spatie of regeleinde aan het begin of het einde**, vaak meegekomen met een gekopieerde cel of regel.
- **Een letter uit een ander alfabet die er hetzelfde uitziet.** De cyrillische letter `U+0430` lijkt op de Latijnse `a`. Zo wordt een vals adres van een bank gemaakt.
- **Een andere vorm van hetzelfde teken**: een brede `Ａ` van een Japans toetsenbord, of `ﬁ` als één teken, gekopieerd uit een pdf.

## Maken hoofdletters verschil?

Ja. Elk teken telt, dus `Anna` en `anna` zijn verschillend, en de tool toont de twee letters.

## Hoe lang mogen de teksten zijn?

Tot 200.000 tekens per tekst. Hebben de twee weinig gemeen, dan bestaat er geen bruikbare lijst met verschillen, en dat zegt de tool in plaats van er een te tekenen.

## Kan het ook vanaf de opdrachtregel?

Ja. `nkb tool compare` geeft hetzelfde antwoord over twee bestanden, en de exitcode zegt of er een verschil is, dus een script kan het vragen. Zie [nkb tool compare](/docs/cli/tool/compare/). Wil je testen hoe je eigen systeem met zulke paren omgaat, gebruik dan het pakket [look-alike-pairs](/packs/look-alike-pairs/).
