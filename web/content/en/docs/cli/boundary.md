---
title: nkb boundary
command: boundary
layout: command
seoTitle: nkb boundary - boundary values for length, numbers, dates
description: nkb boundary makes boundary values for the rule a field states - a length limit, a range of numbers or a range of dates - just under, at and just over it.
lead: "Give the rule a field states and get the values that test it: nothing, just under, exactly at and just over each bound. The rule is how long a text may be, which numbers the field takes or which days."
---

## What does it make?

The values for one rule at a time, whichever of the three the field states:

- **How long a text may be**, with `--max-length`, `--min-length` or both. For at most 50 characters: the empty value, and then values of 49, 50 and 51 in each of six fills. A length that two bounds share comes once.
- **Which numbers it takes**, with `--min-number`, `--max-number` or both. For 1 to 100: 0, 1, 2, 99, 100 and 101, and then one number written in other ways.
- **Which days it takes**, with `--min-date`, `--max-date` or both. The first and the last day, the days beside them, a day that is in no calendar, and one day written in other ways.

The packs hold lists of odd values. This command answers the one sentence a specification gives you about a field.

To type one of the values into a field, give [nkb send](/docs/cli/send/) the same rule and the place of the value in this order: `nkb send --max-length 50 --index 4` types `letters-51`.

## Why six fills?

Because "50 characters" is one of four numbers, and you rarely know which one the application counts:

- A browser's `maxlength` is measured the way [JavaScript measures a string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length), in UTF-16 units. An emoji is two.
- PostgreSQL's `varchar(n)` holds [n characters, not bytes](https://www.postgresql.org/docs/current/datatype-character.html).
- SQL Server's `varchar(n)` [counts bytes](https://learn.microsoft.com/sql/t-sql/data-types/char-and-varchar-transact-sql), and its `nvarchar(n)` counts pairs of bytes.
- The person who wrote the specification counts what they can see.

Fifty letters `a` are fifty in every unit, so they cannot tell these apart. Fifty of a two-byte letter are fifty characters and a hundred bytes, fifty emoji are a hundred UTF-16 units, and fifty family emoji are fifty characters to the eye and two hundred and fifty code points. A field that takes fifty letters `a` and refuses or cuts one of the others has told you what it counts.

None of the characters changes under a Unicode normal form, so a field that normalises its text still gets the length you asked for.

## Length limit examples

One value per line, to paste from or to feed a test:

```console
$ nkb boundary --max-length 50 --format lines > limit-50.txt
nkb boundary: 19 values, 1500 code points, 4350 bytes
```

CSV, with the four sizes of every value side by side:

```console
$ nkb boundary --max-length 50 --format csv
nkb boundary: 19 values, 1500 code points, 4350 bytes
id,name,value,fill,length,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,0,true,0,0,0,0
letters-49,49 x a,aaaaa...,letters,49,true,49,49,49,49
letters-50,50 x a,aaaaa...,letters,50,true,50,50,50,50
letters-51,51 x a,aaaaa...,letters,51,false,51,51,51,51
...
two-byte-50,50 x U+0142,...,two-byte,50,true,50,50,50,100
four-byte-50,50 x U+1F600,...,four-byte,50,true,50,50,100,200
cluster-50,50 x U+1F468 U+200D U+1F469 U+200D U+1F467,...,cluster,50,true,50,250,400,900
```

A limit counted in bytes. Every value has exactly the bytes its row says, with the letter `a` in front where whole characters do not add up:

```console
$ nkb boundary --max-length 50 --unit bytes --format csv
...
two-byte-49,1 x a + 24 x U+0142,...,two-byte,49,true,25,25,25,49
two-byte-50,25 x U+0142,...,two-byte,50,true,25,25,25,50
two-byte-51,1 x a + 25 x U+0142,...,two-byte,51,false,26,26,26,51
```

## Which unit should I ask for?

Start without `--unit`. The values are then counted the way a person counts, and the application's answer to the heavier fills shows what it counts instead.

Then run again in that unit. A value of 51 bytes made of a two-byte letter is one `a` and twenty-five letters, so a field that cuts at 50 bytes cuts through the middle of the last letter. In `utf16` the same happens to an emoji, and what is left is half a character: text that no longer displays, a save that fails, or an error far from the field. A value made of whole characters up to the limit never provokes this, which is why the padding stands in front.

## How do I read a counterstring?

Every star is preceded by the number of its own place. This is the counterstring of 51:

```text
*3*5*7*9*12*15*18*21*24*27*30*33*36*39*42*45*48*51*
```

If the field kept `...42*45*48*51`, the last star stands at 48 and two characters follow it, so 50 arrived. You read the cut from the field itself, without counting and without a second tool.

A counterstring is digits and stars. A field that takes letters only refuses it for that reason, and that is what the `letters` fill is for. A field that renders Markdown may swallow the stars.

## What if the field takes only email or web addresses?

Fifty letters `a` say nothing about the limit of an email field, because it refuses them for not being an address. `--content email` makes whole addresses of exactly those lengths, and `--content url` whole web addresses:

```console
$ nkb boundary --max-length 50 --content email --format lines
nkb boundary: 4 values, 150 code points, 150 bytes

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
```

The empty line is the empty value, and the addresses are 49, 50 and 51 characters long. Every one is at `example.com`, a name [reserved for examples](https://www.rfc-editor.org/rfc/rfc2606#section-3). Where the limit has room for them, two more addresses have 64 and 65 characters before the at sign, because [the standard allows 64](https://www.rfc-editor.org/rfc/rfc5321#section-4.5.3.1.1). Web addresses come a second time with a letter of two bytes in the path, for a field that counts bytes.

## How do I test a range of numbers?

Give the bounds the field states, with a dot as the decimal sign:

```console
$ nkb boundary --min-number 1 --max-number 100 --format csv
nkb boundary: 14 values, 40 code points, 40 bytes
id,name,value,number,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,,0,0,0,0
below-min,Just under the least,0,0,false,1,1,1,1
min,The least,1,1,true,1,1,1,1
above-min,Just over the least,2,2,true,1,1,1,1
below-max,Just under the most,99,99,true,2,2,2,2
max,The most,100,100,true,3,3,3,3
above-max,Just over the most,101,101,false,3,3,3,3
negated,The other sign,\u002D100,-100,false,4,4,4,4
...
exponent,With a power of ten,1e2,100,,3,3,3,3
```

How far "just under" is depends on the bounds. For 1 to 100 it is one whole number, and for 0.01 to 999.99 it is 0.01. Where the field states a step, give it, for example `--step 5`. The numbers beside a bound are then one step away from it, and the one between two steps is a value the field should refuse, not round.

The last five values are one number, here 100, written with zeros in front, with a plus, with a power of ten, with one more zero after the decimal sign and with the other decimal sign. A field may take them or refuse them. What it must not do is keep a different number, such as 1000 for `100,0`.

For a field that writes 0,01 rather than 0.01, add `--decimal-separator comma`. The bounds you type keep the dot.

## How do I test a range of dates?

Give the first and the last day, always as year, month and day, and say how the field writes a date:

```console
$ nkb boundary --min-date 2026-01-01 --max-date 2028-12-31 --date-format dotted --format csv
nkb boundary: 15 values, 145 code points, 145 bytes
id,name,value,day,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,,0,0,0,0
before-first,The day before the first,31.12.2025,2025-12-31,false,10,10,10,10
first,The first day,01.01.2026,2026-01-01,true,10,10,10,10
after-first,The day after the first,02.01.2026,2026-01-02,true,10,10,10,10
before-last,The day before the last,30.12.2028,2028-12-30,true,10,10,10,10
last,The last day,31.12.2028,2028-12-31,true,10,10,10,10
after-last,The day after the last,01.01.2029,2029-01-01,false,10,10,10,10
leap-day,29 February,29.02.2028,2028-02-29,true,10,10,10,10
no-such-day,A day in no calendar,29.02.2027,,false,10,10,10,10
...
end-of-day,The last second of the last day,31.12.2028 23:59:59,2028-12-31,,19,19,19,19
```

29 February comes only when the range has one. The rows left out here are one day written in other ways: year first, with slashes, with two digits of the year and without zeros in front. It is a day like 8 September, whose day and month can each be read as the other, so a field that swaps them keeps 9 August and gives itself away.

`--date-format` takes `iso` for 2026-12-31, which is also what you get without the option, `dotted` for 31.12.2026, `day-first` for 31/12/2026 and `month-first` for 12/31/2026.

## What does "within" promise?

What the rule you gave decides, and nothing more: `true` is a value the field should take, and `false` one it should refuse. The cell is empty, and `null` in JSON, where the rule does not say. Whether a field reads `1e2` as 100, or takes a date written another way, is up to the application.

For a length limit it says that the length of the value is inside the limit, in the unit you gave. A required field still refuses the empty value, and a field that takes letters only still refuses an emoji. When a value that is within the limit is refused for its length, either the application counts in another unit or the limit is not the one the specification states. Both are worth a report.
