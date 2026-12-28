---
title: Tekens tellen
url: /nl/tools/tekens-tellen/
seoTitle: Tekens tellen online - met en zonder spaties, woorden
description: Tel de tekens van een tekst met en zonder spaties, de woorden, regels en bytes, en zie of de tekst binnen een limiet past. Er wordt niets verstuurd.
lead: Typ of plak een tekst en zie hoeveel tekens, woorden en regels erin staan. Geef een limiet op en je ziet ook of de tekst erbinnen past, zoals een browser, een database of een mens telt.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Wat telt elk getal?

- **Tekens** zijn wat je als één ziet: een letter, een cijfer, een spatie, een regeleinde. Een emoji die uit meerdere delen bestaat is er één, en een letter met zijn accent ook.
- **Zonder spaties** laat spaties, tabs en regeleinden weg.
- **Woorden** zijn de stukken tussen spaties, dus ‘e-mailadres’ is één woord, en een los streepje ook.
- **Regels** zijn de regels die je met de Enter-toets maakt. Een lange regel die wordt afgebroken om in het vak te passen, blijft er één.

De getallen veranderen terwijl je typt. Een tekst mag tot ongeveer een miljoen tekens lang zijn.

## Waarom geeft een andere teller een ander getal?

Omdat programma's tellen wat ze opslaan, niet wat je ziet. Eén teken op het scherm kan er vanbinnen meerdere zijn:

| Ziet eruit als één teken | Codepunten | UTF-16-eenheden | Bytes |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, een letter en een los accent | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

En elk programma kiest een van de manieren:

| Geteld in | Wie zo telt |
|---|---|
| tekens zoals een mens ze ziet | degene die ‘maximaal 50 tekens’ in een specificatie schreef |
| codepunten | `varchar(n)` in PostgreSQL, `len()` in Python |
| UTF-16-eenheden | `maxlength` in een browser, `length` in JavaScript en Java, `nvarchar(n)` in SQL Server |
| bytes | `varchar(n)` in SQL Server, `strlen()` in PHP, `len()` in Go |

Daarom kan een formulier een tekst aannemen die de database erachter vervolgens afkapt. Een regeleinde is een valkuil apart: het is één teken voor `maxlength`, en twee als het formulier wordt verstuurd.

## Hoe tel ik tekens in Excel en Word?

- **In Excel** typ je **=LENGTE(A1)** in een lege cel en je krijgt de lengte van de tekst in cel A1, met spaties. Veel emoji's tellen voor twee, of voor één in een werkmap met [compatibiliteitsversie 2](https://support.microsoft.com/excel/compatibility-versions).
- **In Word** klik je op het aantal woorden in de balk onder aan het venster. Er gaat een klein venster open met de tekens, met en zonder spaties, en de regels.

## Hoe test ik een limiet in een formulier?

Deze pagina vertelt hoe lang een tekst is. Om te zien waar een veld afkapt heb je het omgekeerde nodig, een tekst van een exacte lengte: een net onder de limiet, een precies op de limiet en een erboven. [Maak er hier een](/character-limit-test-text/), met dezelfde vier manieren van tellen. Komt je tekst van een webpagina of uit een chatbot en lijkt het getal te hoog, zoek er dan [onzichtbare tekens](/tools/hidden-characters/) in.
