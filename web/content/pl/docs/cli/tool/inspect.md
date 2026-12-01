---
title: nkb tool inspect
command: tool
tool: inspect
layout: command
seoTitle: nkb tool inspect - każdy znak tekstu z nazwą
description: "nkb tool inspect wypisuje każdy znak tekstu z punktem kodowym, nazwą Unicode, kategorią i bajtami oraz nazywa spacje i znaki sterujące ukryte w tekście."
lead: "Jeden wiersz na każdy znak tekstu: punkt kodowy, nazwa, kategoria i rozmiar, a nad nimi cztery długości tekstu i to, czego w nim trudno się dopatrzyć."
---

## Kiedy się przydaje?

Gdy tekst wygląda dobrze, a dobry nie jest. Imię, które formularz odrzuca bez widocznego powodu, może zawierać twardą spację, literę z innego alfabetu, która wygląda tak samo, albo akcent zapisany jako osobny punkt kodowy. Wartość skopiowana z dokumentu może zaczynać się od znacznika kolejności bajtów. W tabeli każda z tych rzeczy ma swój wiersz i swoją nazwę.

## Przykład

Słowo café z akcentem zapisanym jako znak łączący i ze spacją na końcu:

```console
$ printf 'cafe\xcc\x81 ' | nkb tool inspect
Names and categories from Unicode 17.0.0.
5 graphemes, 6 code points, 7 bytes, 6 UTF-16 units
Shape: trailing space
Normalization: NFC and NFKC change it to 5 code points, NFD and NFKD leave it as it is.

grapheme  shown       code point  category  UTF-8        UTF-16     name
1         c           U+0063      Ll        63           0063       LATIN SMALL LETTER C
2         a           U+0061      Ll        61           0061       LATIN SMALL LETTER A
3         f           U+0066      Ll        66           0066       LATIN SMALL LETTER F
4         e           U+0065      Ll        65           0065       LATIN SMALL LETTER E
4         ◌́           U+0301      Mn        CC 81        0301       COMBINING ACUTE ACCENT
5         \u0020      U+0020      Zs        20           0020       SPACE
```

Czwarty grafem to dwa punkty kodowe, `e` i łączący akcent ostry, narysowany na kropkowanym kółku, żeby było go widać osobno. NFC łączy je w jeden, więc system, który normalizuje do NFC, zapisuje krótszy tekst niż ten, który dostał. Spacja na końcu jest pokazana jako `\u0020`, tak jak plik paczki zapisuje znak, którego w danym miejscu nie widać.

## Co zawiera JSON?

`--json` zapisuje tę samą odpowiedź dla skryptu i nic poza nią. Każdy znak, każdy bajt, który nie jest UTF-8, i każdy samotny surogat to obiekt z tymi samymi polami, z `null` tam, gdzie nie ma nic do powiedzenia:

```console
$ nkb tool inspect --json "ﬁ"
{
  "schema": 1,
  "unicode": "17.0.0",
  "graphemes": 1,
  "code_points": 1,
  "utf16_units": 1,
  "bytes": 3,
  "bad_bytes": 0,
  "lone_surrogates": 0,
  "shape": [],
  "normalization": [
    {
      "form": "NFC",
      "changes": false,
      "code_points": 1
    },
    {
      "form": "NFD",
      "changes": false,
      "code_points": 1
    },
    {
      "form": "NFKC",
      "changes": true,
      "code_points": 2
    },
    {
      "form": "NFKD",
      "changes": true,
      "code_points": 2
    }
  ],
  "items": [
    {
      "position": 1,
      "kind": "character",
      "grapheme": 1,
      "code_point": "U+FB01",
      "character": "ﬁ",
      "escaped": "ﬁ",
      "category": "Ll",
      "name": "LATIN SMALL LIGATURE FI",
      "label": null,
      "unicode_1_name": null,
      "utf8": "EF AC 81",
      "utf16": "FB01"
    }
  ]
}
```

`kind` to `character`, `bad-byte` albo `lone-surrogate`. `character` to sam znak, a `escaped` to jego zapis w pliku paczki. Punkt kodowy bez nazwy ma zamiast niej `label`, na przykład `<control-000A>`, a znak sterujący ma też dawną nazwę w `unicode_1_name`, na przykład `LINE FEED (LF)`. `shape` nazywa to, czego trudno się dopatrzyć: `zero-width`, `bidi-control`, `soft-hyphen`, `unusual-space`, `tab`, `line-break`, `other-control`, `leading-space` i `trailing-space`. Skrypt powinien pomijać pola, których nie zna: nowe pola mogą dojść, a `schema` rośnie tylko wtedy, gdy pole znika albo zmienia znaczenie.

## Która wersja Unicode?

17.0.0, i mówi o tym pierwszy wiersz odpowiedzi. Znak nowszy jest pokazany jako nieprzydzielony, z kategorią `Cn` i etykietą w rodzaju `<reserved-1FAE9>`, a nie jako błąd.
