---
title: Asystenci AI
slug: asystenci-ai
seoTitle: Dane testowe dla asystentów AI - serwer MCP w nkb
description: Niech Claude Code, VS Code, Codex albo inny asystent AI bierze z Naughty Keyboard wartości, które psują formularze, gdy pisze Twoje testy.
lead: "Niech asystent, który pisze Twoje testy, bierze wartości z Naughty Keyboard - każdą z opisem, co psuje i co robi z nią poprawna aplikacja."
---

## Co dostaje asystent?

Poproś go o testy pola formularza, a weźmie wartości z paczek, zamiast je wymyślać. Przy każdej dostaje opis, co zwykle psuje i co robi z nią poprawna aplikacja, więc test może sprawdzić coś więcej niż to, że nic się nie wywróciło. Znak, którego nikt nie zobaczy, przychodzi w postaci escapowanej, na przykład `\u200b`, więc nie ginie po drodze do Twojego kodu.

Połączenie to Model Context Protocol, w skrócie MCP, który zna większość aplikacji z asystentem. Aplikacja uruchamia `nkb mcp` na Twoim komputerze, gdy go potrzebuje, i zamyka, gdy skończy.

## Jak go dodać?

Potrzebna jest wersja Naughty Keyboard nowsza niż 0.7.0.

1. [Pobierz](/download/) `nkb`, czyli program wiersza poleceń, i połóż go tam, gdzie może zostać, bo aplikacja zapamiętuje jego miejsce.
2. Uruchom `nkb mcp allow`. Dopóki tego nie zrobisz, asystenci nie dostaną niczego, a jeden raz wystarczy dla wszystkich aplikacji. To samo robi przełącznik asystentów AI w ustawieniach palety.
3. Uruchom `nkb mcp config`, żeby zobaczyć aplikacje, które zna, a potem jeszcze raz z nazwą swojej:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Zrób to, co mówi pierwsze zdanie. Dla większości aplikacji odpowiedzią jest fragment tekstu i nazwa pliku ustawień, do którego trafia. Samo `nkb` nie zmienia żadnych ustawień.

Zna Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code i Qwen Code. Dla każdej innej aplikacji, która uruchamia serwery MCP na Twoim komputerze, `nkb mcp config other` podaje polecenie i jego argument.

## O co można pytać?

Pisz tak, jak do człowieka. Kilka przykładów:

- „Napisz testy pola e-mail w formularzu rejestracji. Weź wartości z Naughty Keyboard”.
- „Komentarz może mieć do 255 znaków. Co w niego wpisać?”
- „Te dwa nazwiska wyglądają tak samo, a porównanie się nie udaje. Dlaczego?”
- „Czy w tym tekście jest coś ukrytego?”

Asystent wybiera wtedy jedno z siedmiu narzędzi. Ich nazwy zobaczysz, gdy aplikacja zapyta, czy może go użyć:

| Narzędzie | Na co odpowiada |
|---|---|
| `list_packs` | Jakie są paczki, do czego służy każda i do jakich pól pasuje |
| `get_values` | Jakie wartości pasują do rodzaju pola, na przykład `email` albo `date`, albo co jest w jednej paczce |
| `find_values` | Jakie wartości pasują do kilku słów, na przykład „leap year” |
| `boundary_values` | Jakie wartości leżą tuż przed granicą, na niej i tuż za nią: długości, zakresu liczb albo zakresu dat |
| `inspect_text` | Co jest w tekście, razem ze znakami, których nie widać |
| `compare_texts` | Dlaczego dwa teksty, które wyglądają tak samo, nie są równe |
| `check_pack` | Czy paczka, którą piszesz, trzyma się reguł, tak jak mówi [`nkb lint`](/docs/cli/lint/) |

Są też trzy gotowe rozmowy, w aplikacjach, które je pokazują: `test_a_field`, `write_field_tests` i `why_not_equal`. Każda pyta o to, czego potrzebuje, na przykład o pole i jego limit.

Przeczytaj to, co napisał asystent, zanim to zostawisz. Model wciąż może zmienić wartość po drodze. [Wykrywacz niewidocznych znaków](/tools/hidden-characters/) pokaże, co naprawdę jest w wierszu jego kodu.

To samo może spotkać tekst, który dajesz asystentowi. Model, przepisując to, co wklejasz, łatwo zamienia nietypową spację na zwykłą i wtedy mówi, że dwa teksty są równe, choć Twoje nie są. Żeby mieć pewność, [porównaj je samodzielnie](/tools/compare-two-texts/): tamta strona bierze oba takie, jakie są.

## Co widzi i dokąd to trafia?

- **Jest wyłączony, dopóki na niego nie pozwolisz.** `nkb mcp deny` wyłącza go z powrotem, także dla aplikacji, która już działa.
- **Działa na Twoim komputerze** i nie otwiera żadnego połączenia sieciowego. Nie zapisuje plików i nie otwiera pliku, który wskaże asystent.
- **Nigdy nie wpisuje niczego w okna i nie dotyka schowka.** Polecenia, które wpisuje, czyli [`nkb send`](/docs/cli/send/), nie ma wśród narzędzi, więc żaden tekst, który asystent gdzieś przeczyta, nie sprawi, że zacznie pisać za Ciebie.
- **Asystent dostaje tylko paczki wbudowane.** Twoje własne paczki i paczki zespołu zostają u Ciebie.
- **To, co mówisz asystentowi, trafia do jego dostawcy**, a razem z tym tekst, który każesz mu tu obejrzeć albo porównać. Naughty Keyboard niczego w tym nie zmienia.

Aplikacja zwykle prowadzi dziennik swoich serwerów. `nkb` dopisuje tam jeden wiersz za każdym razem, gdy asystent użyje narzędzia: którego i czy odpowiedziało. Tekstu, który miało obejrzeć, nigdy tam nie ma.

## A wartości, które wyglądają jak atak?

W części paczek są klasyczne sprawdziany escapowania, oznaczone w palecie słowem `offensive`. Asystent dostaje je z tym samym oznaczeniem i z zaleceniem, żeby używać ich tylko w systemach, które należą do Ciebie albo które wolno Ci testować. Ciebie też to dotyczy.
