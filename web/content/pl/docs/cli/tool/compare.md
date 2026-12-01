---
title: nkb tool compare
command: tool
tool: compare
layout: command
seoTitle: nkb tool compare - czy dwa teksty są naprawdę takie same?
description: "nkb tool compare mówi, czy dwa teksty są identyczne, takie same po normalizacji Unicode, czy różnią się tylko białymi znakami albo niewidocznymi, i gdzie."
lead: "Jedno zdanie o tym, czy dwa teksty są takie same, a potem każdy znak, który się różni, z pozycją, punktem kodowym i nazwą."
---

## Kiedy się przydaje?

Gdy dwa teksty wyglądają tak samo, a system traktuje je jak dwa różne: logowanie, które nie przechodzi, choć nazwa jest wpisana poprawnie, wyszukiwanie, które nie znajduje słowa stojącego na widoku, sprawdzanie duplikatów, które dwa razy wpuszcza to samo imię. Werdykt mówi, jakiego rodzaju jest różnica, a kod wyjścia mówi, czy w ogóle jakaś jest: 0, gdy teksty są identyczne, 1, gdy nie są.

## Jaki może być werdykt?

Jeden z sześciu:

- **identical**: te same punkty kodowe w tej samej kolejności.
- **the same after NFC**: te same znaki zapisane innymi punktami kodowymi, na przykład `é` jako jeden punkt kodowy albo jako `e` i łączący akcent. System, który normalizuje do NFC albo NFD, zapisuje je jako jeden tekst, a system, który nie normalizuje, jako dwa.
- **the same after NFKC**: jeden tekst ma znaki zgodności, takie jak litery pełnej szerokości, ligatury albo indeksy górne, tam, gdzie drugi ma zwykłe.
- **white space at the start or the end**: biały znak na początku albo na końcu i nic więcej.
- **characters that cannot be seen**: znaki, których nie widać, i nic więcej, na przykład spacja o zerowej szerokości, miękki łącznik albo znak zmieniający kierunek tekstu.
- **different**: inne.

Dwie różnice naraz, na przykład akcent zapisany inaczej i spacja na końcu, oznaczają teksty różne, a lista pod werdyktem pokazuje obie.

## Przykłady

Zero i wielkie O, które wiele krojów pisma rysuje prawie tak samo:

```console
$ nkb tool compare "Total: 100" "Total: 1OO"
Names and normalization from Unicode 17.0.0.
The first text: 10 graphemes, 10 code points, 10 bytes, 10 UTF-16 units
The second text: 10 graphemes, 10 code points, 10 bytes, 10 UTF-16 units
The texts are different.

Where they differ:
text    position  shown       code point  UTF-8        name
first   9         0           U+0030      30           DIGIT ZERO
first   10        0           U+0030      30           DIGIT ZERO
second  9         O           U+004F      4F           LATIN CAPITAL LETTER O
second  10        O           U+004F      4F           LATIN CAPITAL LETTER O
```

To samo słowo, raz z `é` jako jednym punktem kodowym, a raz jako `e` i łączącym akcentem:

```console
$ nkb tool compare "$(printf 'caf\xc3\xa9')" "$(printf 'cafe\xcc\x81')"
Names and normalization from Unicode 17.0.0.
The first text: 4 graphemes, 4 code points, 5 bytes, 4 UTF-16 units
The second text: 4 graphemes, 5 code points, 6 bytes, 5 UTF-16 units
The texts differ, but are the same after NFC: the same characters, written with different code points. A system that normalizes to NFC or NFD stores them as one text.

Where they differ:
text    position  shown       code point  UTF-8        name
first   4         é           U+00E9      C3 A9        LATIN SMALL LETTER E WITH ACUTE
second  4         e           U+0065      65           LATIN SMALL LETTER E
second  5         ◌́           U+0301      CC 81        COMBINING ACUTE ACCENT
```

## Jak powstaje lista?

Zawiera najmniej znaków, które trzeba wyjąć z pierwszego tekstu i wstawić z drugiego, żeby jeden zamienić w drugi, tak jak `diff` robi to z wierszami. Każda pozycja jest liczona w swoim tekście. Teksty, które różnią się w więcej niż 1000 znakach, dostają werdykt bez listy.

## Co zawiera JSON?

`--json` zapisuje tę samą odpowiedź dla skryptu i nic poza nią:

```console
$ nkb tool compare --json "$(printf 'caf\xc3\xa9')" "$(printf 'cafe\xcc\x81')"
{
  "schema": 1,
  "unicode": "17.0.0",
  "verdict": "same-after-nfc",
  "first": {
    "graphemes": 4,
    "code_points": 4,
    "utf16_units": 4,
    "bytes": 5,
    "bad_bytes": 0,
    "lone_surrogates": 0
  },
  "second": {
    "graphemes": 4,
    "code_points": 5,
    "utf16_units": 5,
    "bytes": 6,
    "bad_bytes": 0,
    "lone_surrogates": 0
  },
  "same_start": 3,
  "changes": [
    {
      "first": [
        {
          "position": 4,
          "kind": "character",
          "grapheme": 4,
          "code_point": "U+00E9",
          ...
```

`verdict` to jedno słowo: `identical`, `same-after-nfc`, `same-after-nfkc`, `white-space-at-ends`, `invisible-characters` albo `different`. `first` i `second` zawierają długości obu tekstów, a `same_start` mówi, ile znaków oba teksty mają takich samych na początku. `changes` wymienia różnice w kolejności tekstu, każdą ze znakami wyjętymi z pierwszego tekstu i wstawionymi z drugiego, opisanymi tak jak w [nkb tool inspect](/docs/cli/tool/inspect/). Przy tekstach identycznych to `[]`, a `null`, gdy różnic jest za dużo do wypisania. Skrypt powinien pomijać pola, których nie zna: nowe pola mogą dojść, a `schema` rośnie tylko wtedy, gdy pole znika albo zmienia znaczenie.
