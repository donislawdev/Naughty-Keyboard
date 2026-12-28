---
title: Neviditelné znaky v textu
url: /cs/nastroje/neviditelne-znaky/
seoTitle: Neviditelné znaky v textu - najít a odstranit
description: "Vložte text a najděte každý neviditelný znak: mezery nulové šířky, pevné mezery a další. Uvidíte, kde jsou, a zkopírujete si čistý text bez nich."
lead: "Vložte text a uvidíte každý znak, který jinak nevidíte: kde je, jak se jmenuje a jak text vypadá bez něj."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Co je neviditelný znak?

Znak, který v textu zabírá místo a na obrazovce neukazuje nic, nebo jen mezeru. Většina má svůj důvod: jeden říká, kde se smí dlouhé slovo zalomit, jiný spojuje několik emoji do jednoho, třetí drží číslo a jednotku na stejném řádku. Potíže nastanou, když se dostanou se zkopírovaným textem tam, kde je nikdo nečeká. Heslo s mezerou nulové šířky na konci je jiné heslo. Jméno s pevnou mezerou uvnitř nenajdete, když ho hledáte s mezerou běžnou.

Nejčastější jsou tyto:

| Znak | Název | Odkud obvykle pochází |
|---|---|---|
| `U+00A0` | pevná mezera | webové stránky, textové editory, česká i francouzská sazba |
| `U+200B` | mezera nulové šířky | webové stránky, které dovolují zalomit dlouhé slovo nebo adresu |
| `U+FEFF` | značka pořadí bajtů (BOM) | začátek souboru uloženého programem ve Windows |
| `U+00AD` | podmíněné rozdělení slova | e-knihy a webové stránky, které dělí slova |
| `U+202F` | úzká pevná mezera | čísla s mezerami, francouzská interpunkce, někteří chatboti |
| `U+200E`, `U+200F` | značky směru | text s arabštinou nebo hebrejštinou, data zkopírovaná z Windows |
| `U+2800` | prázdný znak Braillova písma | „prázdné“ jméno ve hře nebo v komunikátoru |

## Co se v čistém textu změní?

- Znak, který se jen skrývá, **se odstraní**: mezera nulové šířky, podmíněné rozdělení slova, značka směru, řídicí znak.
- Mezera jiného druhu se změní na **běžnou mezeru** a konec řádku jiného druhu na běžný konec řádku, aby se slova neslila.
- Znak, který text potřebuje, **zůstane**. Emoji rodiny jsou tři emoji spojená dvěma neviditelnými znaky a bez nich se rozpadne na tři lidi. Perština a hindština píší některá slova se stejnými znaky.

Běžné mezery, tabulátory a konce řádků zůstávají, jak jsou, i na začátku a na konci. Pokud text mezerou začíná nebo končí, nástroj to řekne.

## Dává ChatGPT do textu skryté znaky?

Občas v něm bývají neobvyklé mezery. V roce 2025 se v dlouhých odpovědích některých modelů ChatGPT našla úzká pevná mezera, `U+202F`. Vložte text nahoru a uvidíte, jestli nějakou máte i vy.

O autorovi textu nedokazují nic. Stejné mezery pocházejí z textových editorů a webových stránek a text od chatbota často nemá žádnou. Jejich odstranění nezmění ani slovo a nepomůže textu projít přes program, který posuzuje způsob psaní.

## Můžou skryté znaky nést zprávu?

Ano. Unicode má sadu značkovacích znaků, jeden pro každé písmeno, které nic neukazují, a řada selektorů varianty za jediným emoji dokáže nést celý text. Člověk nevidí nic. Program, který text čte, včetně chatbota, přečte všechno, a proto se používají k podstrčení pokynů chatbotovi nebo slov přes poštovní filtr. Když nástroj takovou zprávu najde, ukáže, co říká.

## Co nenajde?

- **Písmena, která se podobají jiným**, jako písmeno azbuky `U+0430` místo latinského `a`. Jsou vidět, takže nic skrytého. Najde je [porovnání dvou textů](/tools/compare-two-texts/).
- **Text skrytý svým vzhledem**: bílá písmena na bílém pozadí nebo nulová velikost písma. Když ho sem vložíte jako prostý text, je prostě vidět.
- **Konce řádků ve Firefoxu ve Windows a macOS.** Tento prohlížeč změní konce řádků z Windows na běžné dřív, než vložený text uvidí jakákoli stránka.

Text může mít až 200 000 znaků.

## Jak s nimi otestuji vlastní formulář?

Napište je do něj a podívejte se, co si nechá. Balíček [whitespace](/packs/whitespace/) má tyto znaky jako hotové hodnoty, u každé je, co rozbije, a [testovací řetězce Unicode](/unicode-test-strings/) pokrývají zbytek obtížného textu. V terminálu řekne o souboru totéž `nkb tool inspect`: [nkb tool inspect](/docs/cli/tool/inspect/).
