---
title: MCP server s testovacími daty pro AI asistenty
url: /cs/mcp-server/
linkTitle: AI asistenti (MCP)
seoTitle: MCP server s testovacími daty pro Claude Code a Codex
description: Nechte Claude Code, VS Code, Codex nebo jiného AI asistenta brát z Naughty Keyboard hodnoty, které rozbijí formulář, když vám píše testy.
lead: Nechte AI asistenta, který vám píše testy, brát hodnoty z Naughty Keyboard, každou s tím, co rozbije a co udělá správná aplikace.
source: "91a3ee53c583"
---

## Co asistent dostane?

Požádejte ho o testy pole formuláře a hodnoty si může vzít z balíčků, místo aby si je vymýšlel. Každá přijde s tím, co obvykle rozbije a co s ní udělá správná aplikace, takže test může ověřit víc než to, že nic nespadlo. Znak, který nikdo nevidí, přijde jako escapovaná sekvence, například `\u200b`, a cestou do vašeho kódu se neztratí.

Spojení zajišťuje Model Context Protocol, MCP, kterým mluví většina aplikací s asistenty. Aplikace spustí `nkb mcp` na vašem počítači, když ho potřebuje, a po skončení ho zastaví.

## Jak ho přidám?

Potřebujete verzi Naughty Keyboard novější než 0.7.0.

1. [Stáhněte](/download/) `nkb`, program pro příkazový řádek, a uložte ho tam, kde může zůstat, protože si aplikace pamatuje, kde je.
2. Spusťte `nkb mcp allow`. Dokud to neuděláte, asistenti nedostanou nic, a stačí to jednou pro všechny aplikace. Stejně funguje přepínač pro AI asistenty v nastavení palety.
3. Spusťte `nkb mcp config` a uvidíte aplikace, které zná, a pak ještě jednou s názvem té vaší:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Udělejte, co říká první řádek. U většiny aplikací je odpovědí kousek textu a název souboru s nastavením, do kterého patří. `nkb` sám žádné nastavení nemění.

Zná Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code a Qwen Code. Pro jakoukoli jinou aplikaci, která na vašem počítači spouští MCP servery, vypíše příkaz a jeho argument `nkb mcp config other`.

## Na co se můžu ptát?

Pište jako člověku. Několik příkladů:

- „Napiš testy pro pole e-mailu v registračním formuláři. Hodnoty vezmi z Naughty Keyboard.“
- „Komentář může mít až 255 znaků. Co do něj mám napsat?“
- „Tahle dvě jména vypadají stejně a porovnání selže. Proč?“
- „Je v tomhle textu něco skrytého?“

Asistent si pak vybere jeden ze sedmi nástrojů. Jejich názvy uvidíte, když se aplikace zeptá, jestli smí některý použít:

| Nástroj | Na co odpovídá |
|---|---|
| `list_packs` | Jaké balíčky existují, k čemu který je a pro jaké druhy polí se hodí |
| `get_values` | Hodnoty pro jeden druh pole, například `email` nebo `date`, nebo hodnoty jednoho balíčku |
| `find_values` | Hodnoty, které odpovídají anglickým slovům, například „leap year“ |
| `boundary_values` | Hodnoty těsně před limitem, přesně na něm a těsně za ním: délka, rozsah čísel nebo rozsah dat |
| `inspect_text` | Co v textu je, včetně znaků, které nikdo nevidí |
| `compare_texts` | Proč dva stejně vypadající texty nejsou stejné |
| `check_pack` | Jestli balíček, který píšete, dodržuje pravidla, jak to říká [`nkb lint`](/docs/cli/lint/) |

V aplikacích, které je umí zobrazit, jsou i tři připravené konverzace: `test_a_field`, `write_field_tests` a `why_not_equal`. Každá se zeptá na to, co potřebuje, třeba na pole a jeho limit.

Než si necháte, co asistent napsal, přečtěte si to. Model může hodnotu cestou pořád změnit. Stránka [Neviditelné znaky v textu](/tools/hidden-characters/) ukáže, co na řádku jeho kódu doopravdy je.

Totéž se může stát s textem, který mu dáte vy. Když model opisuje, co jste vložili, snadno změní neobvyklou mezeru na běžnou a pak řekne, že jsou dva texty stejné, i když ty vaše nejsou. Pro jistotu [je porovnejte na tomto webu](/tools/compare-two-texts/): ta stránka vezme oba přesně tak, jak jsou.

## Co vidí a kam to jde?

- **Dokud ho nepovolíte, je vypnutý.** `nkb mcp deny` ho zase vypne, i pro aplikaci, která už běží.
- **Běží na vašem počítači** a neotevírá žádné síťové připojení. Nezapisuje soubory a neotevírá žádné, které asistent jmenuje.
- **Nikdy nepíše do okna a nesahá na schránku.** Příkaz, který píše, [`nkb send`](/docs/cli/send/), mezi nástroji není, takže žádný text, který si asistent někde přečte, ho nedonutí psát za vás.
- **Asistent dostane jen vestavěné balíčky.** Vaše vlastní a balíčky vašeho týmu zůstávají u vás.
- **Co asistentovi řeknete, jde k jeho poskytovateli**, a tedy i text, který necháte tady prozkoumat nebo porovnat. Naughty Keyboard na tom nic nemění.

Aplikace si obvykle vede protokol o svých serverech. `nkb` do něj zapíše jeden řádek pokaždé, když asistent použije nástroj: který a jestli odpověděl. Text, který jste nechali prozkoumat, tam nikdy není.

## A co hodnoty, které vypadají jako útoky?

Několik balíčků obsahuje klasické kontroly escapování, v paletě označené jako `offensive`. Asistent je dostane se stejným označením a s pokynem používat je jen na systémech, které jsou vaše nebo které smíte testovat. To platí i pro vás.
