---
title: Testovací případy pro textové pole
url: /cs/navody/testovaci-pripady-textove-pole/
seoTitle: Testovací případy pro textové pole - příklady hodnot
description: "Příklady testovacích případů pro textové pole, hodnotu po hodnotě: prázdné a neviditelné vstupy, limity délky, Unicode, čísla, data a export."
lead: Textové pole se testuje hodnotami, které doopravdy dostane, ne jen tou, pro kterou byl formulář navržen. Tady jsou případy, každý se skutečnou hodnotou a s tím, co obvykle rozbije.
source: "aa22de773741"
---

## Čím se má textové pole testovat?

Tím, co do něj uživatelé a data opravdu dávají, kromě jména, pro které byl formulář vymyšlen: ničím, mezerami, které nikdo nevidí, hodnotou přesně na limitu délky a jednou těsně za ním, písmeny mimo ASCII, čísly a daty zapsanými jinak, slovy, která parser čte jako něco jiného, a znaky, které dělají potíže až při exportu. Oddíly níže je berou jeden po druhém. Každá hodnota pochází z [katalogu](/packs/) i s tím, co obvykle rozbije, a vede k tomu, co místo toho udělá správná aplikace.

## Co po každé hodnotě zkontrolovat?

Pokaždé stejných pět věcí:

1. **Uložila se tak, jak byla napsaná?** Otevřete záznam znovu a porovnejte.
2. **Shodnou se prohlížeč a server?** Hodnota, kterou formulář přijme a server odmítne, nebo naopak, je jeden z nejčastějších nálezů.
3. **Říká zpráva, v čem je problém?** „Neplatný vstup“ u hodnoty o znak delší je vada sama o sobě.
4. **Přežije celou cestu?** Vyhledejte ji, upravte, podívejte se na ni v seznamu.
5. **Přežije export?** Otevřete CSV nebo tabulku, kterou aplikace vytvoří.

## Prázdné pole, mezery a neviditelné znaky

Otestujte hranici mezi prázdným a vyplněným. Pole, které na jedné straně mezery odstraňuje a na druhé ne, skončí s hodnotou, která je pro jednu vrstvu prázdná a pro další vyplněná.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Jestli takový znak skrývá text, který už máte, ukáže stránka [Neviditelné znaky v textu](/tools/hidden-characters/).

## Délka a limity

Otestujte o znak méně než limit, samotný limit a o znak více a pak hodnotu daleko za ním. Zkontrolujte, jestli limit počítá znaky nebo bajty: v UTF-8 je písmeno mimo ASCII jeden znak a dva bajty nebo víc. Hotové texty ke zkopírování má stránka [Text přesné délky](/character-limit-test-text/).

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Písmena mimo ASCII a Unicode

Otestujte písmena, která mají vaši uživatelé ve jménech, a znaky, které mění, jak se text počítá, porovnává nebo kreslí.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Slova, která parser čte jako něco jiného

Otestujte slova, která pro nějaký program mezi polem a databází znamenají „žádná hodnota“, „nepravda“ nebo „není číslo“.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Čísla

Otestujte nejmenší a největší hodnotu, kterou pole přijme, a čísla těsně za nimi, krajní hodnoty číselného typu, zápornou hodnotu tam, kde ji nikdo nečekal, a čísla zapsaná jako v jiné zemi. Hodnoty pro meze vašeho vlastního pole vytvoří [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers).

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Data

Otestujte první a poslední den, který pole přijme, a dny těsně za nimi, data, která neexistují, data, která jdou přečíst dvěma způsoby, a roky mimo obvyklý rozsah. Hodnoty pro rozsah vašeho vlastního pole vytvoří [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates).

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Hodnoty, které selžou až při exportu

Otestujte, co se děje za formulářem. Hodnota, která projde kontrolou, může pořád rozbít soubor, který aplikace exportuje, i tabulku toho, kdo ho otevře.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Názvy souborů

Pole, jehož hodnota se stane názvem souboru, otestujte názvy, které souborový systém odmítne nebo přečte jinak.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Jak je všechny projít rychle?

S paletou, jedna zkratka na hodnotu: klikněte do pole, stiskněte {{< kbd "Alt+Shift+N" >}}, podívejte se na výsledek a stiskněte ji znovu pro další. Když hodnota něco rozbije, {{< kbd "Alt+Shift+B" >}} zkopíruje blok hlášení do ticketu. [První kroky](/docs/getting-started/) zaberou asi dvě minuty.

Pro automatický test vypíše `nkb emit` jakýkoli balíček jako JSON, CSV nebo jednu hodnotu na řádek:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Katalog obsahuje {{< count "value" >}} hodnot ve {{< count "pack" >}} balíčcích a [stránky balíčků](/packs/) je ukazují všechny.
