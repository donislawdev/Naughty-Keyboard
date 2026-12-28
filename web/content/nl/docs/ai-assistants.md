---
title: MCP-server met testdata voor AI-assistenten
url: /nl/mcp-server/
linkTitle: AI-assistenten (MCP)
seoTitle: MCP-server met testdata voor Claude Code en Codex
description: Laat Claude Code, VS Code, Codex of een andere AI-assistent de waarden waarop formulieren stuklopen uit Naughty Keyboard halen als hij je tests schrijft.
lead: Laat de AI-assistent die je tests schrijft zijn waarden uit Naughty Keyboard halen, elk met wat die stukmaakt en wat een goede applicatie doet.
source: "91a3ee53c583"
---

## Wat krijgt de assistent?

Vraag hem om tests voor een veld van een formulier, en hij kan de waarden uit de pakketten halen in plaats van ze te verzinnen. Elke waarde komt met wat die meestal stukmaakt en wat een goede applicatie ermee doet, dus de test kan meer controleren dan of er niets crasht. Een teken dat niemand ziet, komt als escape-reeks aan, bijvoorbeeld `\u200b`, en raakt onderweg naar je code niet kwijt.

De verbinding is het Model Context Protocol, MCP, dat de meeste apps met een assistent spreken. De app start `nkb mcp` op je computer wanneer dat nodig is en stopt het daarna weer.

## Hoe voeg ik het toe?

Je hebt een versie van Naughty Keyboard nodig die nieuwer is dan 0.7.0.

1. [Download](/download/) `nkb`, het programma voor de opdrachtregel, en zet het op een plek waar het kan blijven, want de app onthoudt waar het staat.
2. Voer `nkb mcp allow` uit. Tot dan krijgen assistenten niets, en één keer is genoeg voor alle apps. De schakelaar voor AI-assistenten in de instellingen van het palet doet hetzelfde.
3. Voer `nkb mcp config` uit om te zien welke apps het kent, en nog eens met de naam van de jouwe:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Doe wat de eerste regel zegt. Voor de meeste apps is het antwoord een stukje tekst en de naam van het instellingenbestand waar het in hoort. `nkb` verandert zelf geen instellingen.

Het kent Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code en Qwen Code. Voor elke andere app die MCP-servers op je computer start, geeft `nkb mcp config other` de opdracht en het argument.

## Wat kan ik vragen?

Schrijf zoals aan een mens. Een paar voorbeelden:

- ‘Schrijf tests voor het e-mailveld van het registratieformulier. Haal de waarden uit Naughty Keyboard.’
- ‘De opmerking mag tot 255 tekens lang zijn. Wat moet ik erin typen?’
- ‘Deze twee namen lijken gelijk en de vergelijking mislukt. Waarom?’
- ‘Zit er iets verborgen in deze tekst?’

De assistent kiest dan een van de zeven tools. Je ziet hun namen als de app vraagt of hij er een mag gebruiken:

| Tool | Geeft antwoord op |
|---|---|
| `list_packs` | Welke pakketten er zijn, waar elk voor dient en bij welke soorten velden het past |
| `get_values` | De waarden voor een soort veld, zoals `email` of `date`, of die van één pakket |
| `find_values` | De waarden die bij Engelse woorden horen, zoals ‘leap year’ |
| `boundary_values` | De waarden net binnen, precies op en net buiten een limiet: een lengte, een bereik van getallen of van datums |
| `inspect_text` | Wat er in een tekst zit, ook de tekens die niemand ziet |
| `compare_texts` | Waarom twee teksten die gelijk lijken het niet zijn |
| `check_pack` | Of een pakket dat je schrijft aan de regels voldoet, zoals [`nkb lint`](/docs/cli/lint/) het zegt |

Er zijn ook drie kant-en-klare gesprekken, in apps die ze tonen: `test_a_field`, `write_field_tests` en `why_not_equal`. Elk vraagt je wat het moet weten, zoals het veld en zijn limiet.

Lees wat de assistent heeft geschreven voordat je het bewaart. Een model kan een waarde onderweg nog veranderen. [Onzichtbare tekens vinden](/tools/hidden-characters/) laat zien wat er echt in een regel van zijn code staat.

Hetzelfde kan gebeuren met een tekst die jij hem geeft. Als een model overneemt wat je hebt geplakt, wordt een ongewone spatie al snel een gewone, en dan zegt het dat twee teksten gelijk zijn terwijl de jouwe het niet zijn. Voor zekerheid [vergelijk je ze op deze site](/tools/compare-two-texts/): die pagina neemt beide teksten precies zoals ze zijn.

## Wat ziet het, en waar gaat het heen?

- **Het staat uit tot je het toestaat.** `nkb mcp deny` zet het weer uit, ook voor een app die al draait.
- **Het draait op je computer** en opent geen netwerkverbinding. Het schrijft geen bestanden en opent er geen die de assistent noemt.
- **Het typt nooit in een venster en raakt het klembord nooit aan.** De opdracht die typt, [`nkb send`](/docs/cli/send/), hoort niet bij de tools, dus geen tekst die de assistent ergens leest, kan hem voor jou laten typen.
- **De assistent krijgt alleen de ingebouwde pakketten.** Die van jou en van je team blijven bij jou.
- **Wat je een assistent vertelt, gaat naar zijn aanbieder**, en dus ook een tekst die je hier laat bekijken of vergelijken. Naughty Keyboard verandert daar niets aan.

De app houdt meestal een logboek van zijn servers bij. `nkb` schrijft daar één regel elke keer dat de assistent een tool gebruikt: welke, en of die antwoord gaf. De tekst die je liet bekijken, staat er nooit in.

## En waarden die op aanvallen lijken?

Een paar pakketten bevatten de klassieke controles op escaping, in het palet gemarkeerd als `offensive`. De assistent krijgt ze met dezelfde markering en met de aanwijzing ze alleen te gebruiken op systemen die van jou zijn of die je mag testen. Dat geldt ook voor jou.
