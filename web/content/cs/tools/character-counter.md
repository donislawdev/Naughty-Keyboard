---
title: Počítadlo znaků
url: /cs/nastroje/pocitadlo-znaku/
seoTitle: Počítadlo znaků online - s mezerami i bez, slova, bajty
description: Spočítejte znaky v textu s mezerami i bez nich, slova, řádky a bajty a zjistěte, zda se text vejde do limitu. Ve vašem prohlížeči, nic se neposílá.
lead: Napište nebo vložte text a uvidíte, kolik má znaků, slov a řádků. Zadejte limit a uvidíte také, zda se do něj text vejde, když ho počítá prohlížeč, databáze nebo člověk.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Co které číslo počítá?

- **Znaky** jsou to, co vidíte jako jeden celek: písmeno, číslice, mezera, konec řádku. Emoji složené z několika částí je jeden znak a písmeno s diakritikou také.
- **Bez mezer** vynechává mezery, tabulátory a konce řádků.
- **Slova** jsou části textu mezi mezerami, takže „česko-polský“ je jedno slovo a samostatná pomlčka také.
- **Řádky** jsou ty, které vytvoříte klávesou Enter. Dlouhý řádek, který se zalomí, aby se vešel do pole, je pořád jeden.

Čísla se mění, jak píšete. Text může mít až přibližně milion znaků.

## Proč jiné počítadlo ukazuje jiné číslo?

Protože programy počítají to, co ukládají, ne to, co vidíte. Jeden znak na obrazovce se uvnitř může skládat z několika:

| Vypadá jako jeden znak | Kódové body | Jednotky UTF-16 | Bajty |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, písmeno a samostatný akcent | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

A každý program si vybírá jeden ze způsobů:

| Počítá se v | Kdo tak počítá |
|---|---|
| znaky, jak je vidí člověk | člověk, který do zadání napsal „nejvýše 50 znaků“ |
| kódové body | `varchar(n)` v PostgreSQL, `len()` v Pythonu |
| jednotky UTF-16 | `maxlength` v prohlížeči, `length` v JavaScriptu a Javě, `nvarchar(n)` v SQL Serveru |
| bajty | `varchar(n)` v SQL Serveru, `strlen()` v PHP, `len()` v Go |

Proto může formulář přijmout text, který databáze za ním zkrátí. Samostatnou pastí je konec řádku: pro `maxlength` je to jeden znak, při odeslání formuláře dva.

## Jak spočítat znaky v Excelu a Wordu?

- **V Excelu** napište do prázdné buňky **=DÉLKA(A1)** a dostanete délku textu v buňce A1 včetně mezer. Mnoho emoji se počítá jako dva znaky, v sešitu s [verzí kompatibility 2](https://support.microsoft.com/excel/compatibility-versions) jako jeden.
- **Ve Wordu** klikněte na počet slov na liště u dolního okraje okna. Otevře se malé okno s počtem znaků, s mezerami i bez nich, a s počtem řádků.

## Jak otestovat limit ve formuláři?

Tato stránka říká, jak dlouhý text je. Abyste viděli, kde ho pole uřízne, potřebujete opak, text přesné délky: jeden těsně pod limitem, jeden přesně na něm a jeden nad ním. [Vytvořte si ho tady](/character-limit-test-text/), stejnými čtyřmi způsoby počítání. Pokud text pochází z webové stránky nebo od chatbota a číslo vypadá příliš vysoké, hledejte v něm [neviditelné znaky](/tools/hidden-characters/).
