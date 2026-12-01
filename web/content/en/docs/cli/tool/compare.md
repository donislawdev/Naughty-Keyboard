---
title: nkb tool compare
command: tool
tool: compare
layout: command
seoTitle: nkb tool compare - are two texts really the same?
description: nkb tool compare says if two texts are identical, the same after Unicode normalization, or differ only in white space or invisible characters, and where.
lead: "One sentence on whether two texts are the same, then every character that differs, with its position, code point and name."
---

## When is it useful?

When two texts look the same and a system treats them as two: a login that fails for a name typed correctly, a search that does not find a word that is right there, a check for duplicates that lets the same name in twice. The verdict says what kind of difference it is, and the exit code says whether there is one at all: 0 when the texts are identical, 1 when they are not.

## What can the verdict be?

One of six:

- **identical**: the same code points in the same order.
- **the same after NFC**: the same characters, written with different code points, such as `é` as one code point or as `e` and a combining accent. A system that normalizes to NFC or NFD keeps them as one text, and one that does not keeps two.
- **the same after NFKC**: one text has compatibility characters, such as fullwidth letters, ligatures or superscripts, where the other has plain ones.
- **white space at the start or the end**, and nothing else.
- **characters that cannot be seen**, and nothing else: a zero-width space, a soft hyphen, a control that changes the direction of text.
- **different**.

Two kinds of difference at once, such as an accent written another way and a space at the end, make the texts different, and the list below the verdict shows both.

## Examples

A zero and a capital O, which many typefaces draw almost alike:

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

The same word, once with `é` as one code point and once as `e` and a combining accent:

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

## How is the list made?

It holds the fewest characters to take out of the first text and to put in from the second that turn one into the other, the way `diff` does it for lines. Each position is counted in its own text. Texts that differ in more than 1000 characters get the verdict and no list.

## What does the JSON hold?

`--json` writes the same answer for a script, and nothing else:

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

`verdict` is one word: `identical`, `same-after-nfc`, `same-after-nfkc`, `white-space-at-ends`, `invisible-characters` or `different`. `first` and `second` hold the lengths of each text, and `same_start` how many characters the two share at the start. `changes` lists the differences in the order of the text, each with the characters taken out of the first text and those put in from the second, described as in [nkb tool inspect](/docs/cli/tool/inspect/). It is `[]` for identical texts and `null` when there are too many differences to list. A script should ignore a field it does not know: new fields may come, and `schema` goes up only when a field is taken away or changes its meaning.
