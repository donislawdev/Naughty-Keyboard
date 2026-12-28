---
title: Character counter
url: /tools/character-counter/
seoTitle: Character counter - with and without spaces, words, bytes
description: Count the characters of a text with and without spaces, its words, lines and bytes, and see whether it fits a limit. In your browser, nothing is sent.
lead: "Type or paste a text to see how many characters, words and lines it has. Give a limit, and you also see whether the text fits it the way a browser, a database or a person counts."
webTool: character-counter
---

{{< web-tool >}}

## What does each number count?

- **Characters** are what you see as one: a letter, a digit, a space, a line end. An emoji made of several parts is one, and so is a letter with its accent.
- **Without spaces** leaves out spaces, tabs and line ends.
- **Words** are the pieces between spaces, so "well-known" is one word, and a dash that stands alone is one too.
- **Lines** are the ones you make with the Enter key. A long line that wraps to fit the box is still one.

The numbers change as you type. A text can have up to about a million characters.

## Why does another counter give a different number?

Because programs count what they store, not what you see. One character on the screen can be several inside:

| Looks like one character | Code points | UTF-16 units | Bytes |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, a letter and a separate accent | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

And each program picks one of the ways:

| Counted in | By |
|---|---|
| characters as a person sees them | the person who wrote "at most 50 characters" in a specification |
| code points | `varchar(n)` in PostgreSQL, `len()` in Python |
| UTF-16 units | `maxlength` in a browser, `length` in JavaScript and Java, `nvarchar(n)` in SQL Server |
| bytes | `varchar(n)` in SQL Server, `strlen()` in PHP, `len()` in Go |

This is why a form can take a text that the database behind it then cuts. A line end is a trap of its own: it is one character for `maxlength`, and two when the form is sent.

## How do I count characters in Excel and Word?

- **In Excel**, type **=LEN(A1)** in an empty cell to get the length of the text in cell A1, with its spaces. Many emoji count as two, or as one in a workbook of [compatibility version 2](https://support.microsoft.com/excel/compatibility-versions).
- **In Word**, click the number of words in the bar at the bottom of the window. A small window opens with the characters, with and without spaces, and the lines.

## How do I test a limit in a form?

This page tells you how long a text is. To see where a field cuts, you need the opposite, a text of an exact length: one under the limit, at it and one over it. [Make one here](/character-limit-test-text/), in the same four ways of counting. If your text came from a web page or a chatbot and the number looks too high, look for [invisible characters](/tools/hidden-characters/) in it.
