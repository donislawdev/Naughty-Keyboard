---
title: nkb tool inspect
command: tool
tool: inspect
layout: command
seoTitle: nkb tool inspect - every character of a text, by name
description: nkb tool inspect lists every character of a text with its code point, Unicode name, category and bytes, and names the spaces and controls a text hides.
lead: "One line for every character of a text: its code point, name, category and size, under the four lengths of the text and what in it is hard to see."
---

## When is it useful?

When a text looks right and is not. A name that a form refuses for no reason you can see may hold a no-break space, a letter from another alphabet that looks the same, or an accent written as a code point of its own. A value copied from a document may start with a byte order mark. In the table each of them has a row and a name.

## Example

The word café with its accent written as a combining mark, and a space at the end:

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

The fourth grapheme is two code points, `e` and the combining acute accent, which is drawn on a dotted circle so that it can be seen on its own. NFC joins the two into one, so a system that normalizes to NFC keeps a shorter text than the one it was given. The space at the end is shown as `\u0020`, the way a pack file writes a character that cannot be seen where it stands.

## What does the JSON hold?

`--json` writes the same answer for a script, and nothing else. Every character, every byte that is not UTF-8 and every lone surrogate is an object with the same fields, with `null` where there is nothing to say:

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

`kind` is `character`, `bad-byte` or `lone-surrogate`. `character` is the character itself and `escaped` is how a pack file would write it. A code point with no name has a `label` instead, such as `<control-000A>`, and a control also has its old name in `unicode_1_name`, such as `LINE FEED (LF)`. `shape` names what is hard to see: `zero-width`, `bidi-control`, `soft-hyphen`, `unusual-space`, `tab`, `line-break`, `other-control`, `leading-space` and `trailing-space`. A script should ignore a field it does not know: new fields may come, and `schema` goes up only when a field is taken away or changes its meaning.

## Which version of Unicode?

17.0.0, and the first line of the answer says so. A character newer than that is shown as unassigned, with the category `Cn` and a label such as `<reserved-1FAE9>`, not as an error.
