---
title: Porovnání dvou textů
url: /cs/nastroje/porovnani-textu/
seoTitle: Porovnání textů online - najděte skrytý rozdíl
description: "Dva texty vypadají stejně a nejsou? Vložte oba a uvidíte každý znak, který se liší, i s názvem v Unicode: podobná písmena, skryté mezery, diakritika."
lead: Pro dva texty, které vypadají stejně, a přesto se s nimi zachází jako s různými. Vložte oba a uvidíte, jestli jsou stejné, a každý znak, který se liší, i s jeho názvem.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Kdy to pomůže?

Když oči říkají „stejné“ a program říká „ne“: přihlášení selže se správně napsaným jménem, hledání nenajde slovo, které tam zjevně je, dva řádky tabulky se odmítají spárovat, kontrola pustí stejné jméno dvakrát. Běžné porovnání označí řádek. Tohle řekne, o který znak jde, i když není vidět.

## Proč dva stejně vypadající texty nejsou stejné?

Obvyklých důvodů je pět a nástroj řekne, který to je:

- **Diakritika zapsaná dvěma způsoby.** `é` může být jeden znak, nebo `e` a za ním samostatná čárka. macOS ukládá názvy souborů druhým způsobem, většina klávesnic píše tím prvním.
- **Skrytý znak**, třeba mezera nulové šířky nebo pevná mezera, která přišla se zkopírovaným textem. Stránka [Neviditelné znaky v textu](/tools/hidden-characters/) je najde v jednom textu a odstraní.
- **Mezera nebo konec řádku na začátku nebo na konci**, který s sebou často přinese zkopírovaná buňka nebo řádek.
- **Písmeno z jiné abecedy, které vypadá stejně.** Písmeno azbuky `U+0430` vypadá jako latinské `a`. Takhle vzniká falešná adresa banky.
- **Jiná podoba téhož znaku**: široké `Ａ` z japonské klávesnice nebo `ﬁ` jako jeden znak zkopírovaný z PDF.

## Záleží na velikosti písmen?

Ano. Počítá se každý znak, takže `Anna` a `anna` jsou různé a nástroj ukáže obě písmena.

## Jak dlouhé můžou texty být?

Každý až 200 000 znaků. Když mají ty dva málo společného, užitečný seznam rozdílů neexistuje a nástroj to řekne, místo aby nějaký kreslil.

## Jde to i z příkazového řádku?

Ano. `nkb tool compare` dá stejnou odpověď o dvou souborech a jeho návratový kód říká, jestli je mezi nimi rozdíl, takže se na něj může ptát skript. Viz [nkb tool compare](/docs/cli/tool/compare/). Jak s takovými dvojicemi zachází váš vlastní systém, otestujete balíčkem [look-alike-pairs](/packs/look-alike-pairs/).
