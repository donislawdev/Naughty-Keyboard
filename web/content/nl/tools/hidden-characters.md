---
title: Onzichtbare tekens vinden
url: /nl/tools/onzichtbare-tekens/
seoTitle: Onzichtbare tekens in een tekst vinden en verwijderen
description: "Plak een tekst en vind onzichtbare tekens: spaties zonder breedte, vaste spaties en andere. Zie waar ze staan en kopieer de tekst zonder die tekens."
lead: "Plak een tekst en zie elk teken dat je normaal niet ziet: waar het staat, hoe het heet, en de tekst zonder dat teken."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Wat is een onzichtbaar teken?

Een teken dat een plaats in de tekst inneemt en op het scherm niets laat zien, of alleen een gat. De meeste bestaan met een reden: het ene zegt waar een lang woord mag worden afgebroken, een ander voegt meerdere emoji samen tot één, een derde houdt een getal en zijn eenheid op dezelfde regel. Ze worden een probleem als ze met een gekopieerde tekst meereizen naar een plek die ze niet verwacht. Een wachtwoord met een spatie zonder breedte aan het eind is een ander wachtwoord. Een naam met een vaste spatie erin vind je niet als je met een gewone spatie zoekt.

De meest voorkomende:

| Teken | Naam | Waar het meestal vandaan komt |
|---|---|---|
| `U+00A0` | vaste spatie | webpagina's, tekstverwerkers, Franse leestekens |
| `U+200B` | spatie zonder breedte | webpagina's die een lang woord of een adres laten afbreken |
| `U+FEFF` | bytevolgordemarkering (BOM) | het begin van een bestand dat een Windows-programma heeft opgeslagen |
| `U+00AD` | zacht afbreekstreepje | e-books en webpagina's die woorden afbreken |
| `U+202F` | smalle vaste spatie | getallen met spaties, Franse leestekens, sommige chatbots |
| `U+200E`, `U+200F` | richtingstekens | tekst met Arabisch of Hebreeuws, datums uit Windows |
| `U+2800` | leeg brailleteken | een ‘lege’ naam in een spel of een chatapp |

## Wat verandert er in de schone tekst?

- Een teken dat zich alleen verstopt, **wordt verwijderd**: een spatie zonder breedte, een zacht afbreekstreepje, een richtingsteken, een stuurteken.
- Een ander soort spatie wordt een **gewone spatie**, en een ander soort regeleinde een gewoon regeleinde, zodat woorden niet aan elkaar plakken.
- Een teken dat de tekst nodig heeft, **blijft**. Een gezinsemoji bestaat uit drie emoji die door twee onzichtbare tekens bij elkaar worden gehouden, en zonder die tekens valt hij uiteen in drie mensen. Perzisch en Hindi schrijven sommige woorden met dezelfde tekens.

Gewone spaties, tabs en regeleinden blijven zoals ze zijn, ook aan het begin en het einde. Begint of eindigt de tekst met een spatie, dan zegt de tool dat.

## Zet ChatGPT verborgen tekens in zijn teksten?

Soms staan er ongewone spaties in. In 2025 werd de smalle vaste spatie, `U+202F`, gevonden in lange antwoorden van sommige ChatGPT-modellen. Plak de tekst hierboven en je ziet of de jouwe er een heeft.

Ze bewijzen niets over wie de tekst heeft geschreven. Dezelfde spaties komen uit tekstverwerkers en webpagina's, en tekst van een chatbot heeft er vaak geen. Ze verwijderen verandert geen woord, en het helpt een tekst niet langs een programma dat de schrijfstijl beoordeelt.

## Kunnen verborgen tekens een bericht bevatten?

Ja. Unicode heeft een reeks labeltekens, één voor elke letter, die niets laten zien, en een rij variatiekiezers na één emoji kan een hele tekst bevatten. Een mens ziet niets. Een programma dat de tekst leest, ook een chatbot, kan alles lezen, en daarom worden ze gebruikt om een chatbot instructies toe te spelen of woorden langs een mailfilter te krijgen. Vindt de tool er een, dan laat hij zien wat er staat.

## Wat vindt de tool niet?

- **Letters die op andere lijken**, zoals de cyrillische letter `U+0430` in plaats van de Latijnse `a`. Die zijn zichtbaar, dus er is niets verborgen. [Twee teksten vergelijken](/tools/compare-two-texts/) vindt ze.
- **Tekst die door zijn uiterlijk verborgen is**: witte letters op een witte achtergrond of lettergrootte nul. Hier als platte tekst geplakt is die gewoon zichtbaar.
- **Regeleinden, in Firefox op Windows en macOS.** Die browser maakt van Windows-regeleinden gewone voordat een pagina de geplakte tekst ziet.

Een tekst mag tot 200.000 tekens lang zijn.

## Hoe test ik mijn eigen formulier ermee?

Typ ze erin en kijk wat het bewaart. Het pakket [whitespace](/packs/whitespace/) heeft deze tekens als kant-en-klare waarden, elk met wat ze stukmaken, en de [Unicode-teststrings](/unicode-test-strings/) dekken de rest van de lastige tekst. In een terminal zegt `nkb tool inspect` hetzelfde over een bestand: [nkb tool inspect](/docs/cli/tool/inspect/).
