---
title: Invisible character detector
url: /tools/invisible-character-detector/
seoTitle: Invisible character detector and remover
description: Paste a text to find zero width spaces, no-break spaces and other hidden characters, see where they are and copy the text without them. In your browser.
lead: "Paste a text to see every character in it that you cannot see: where it is, what it is called, and the text without it."
webTool: hidden-characters
---

{{< web-tool >}}

## What is an invisible character?

A character that takes a place in the text and shows nothing on screen, or shows only a gap. Computers use most of them for a reason: one says where a long word may break, another joins several emoji into one, a third holds a number and its unit on the same line. They become a problem when they travel with a copied text to a place that does not expect them. A password with a zero width space at the end is a different password. A name with a no-break space in it is not found by a search with an ordinary one.

The ones met most often:

| Character | Name | Where it usually comes from |
|---|---|---|
| `U+00A0` | no-break space | web pages, word processors, French punctuation |
| `U+200B` | zero width space | web pages that let a long word or an address break |
| `U+FEFF` | byte order mark | the start of a file saved by a Windows program |
| `U+00AD` | soft hyphen | e-books and web pages that divide words |
| `U+202F` | narrow no-break space | numbers with spaces, French punctuation, some chatbots |
| `U+200E`, `U+200F` | direction marks | text mixed with Arabic or Hebrew, dates copied from Windows |
| `U+2800` | braille blank | an "empty" name in a game or a messenger |

## What does the clean text change?

- A character that only hides is **taken out**: a zero width space, a soft hyphen, a direction mark, a control character.
- A space of another kind becomes an **ordinary space**, and a line end of another kind an ordinary line end, so words do not run together.
- A character the text needs **stays**. A family emoji is three emoji held together by two zero width joiners, and without them it falls apart into three people. Persian and Hindi write some words with the same characters.

Ordinary spaces, tabs and line ends are left as they are, also at the ends of the text. If the text starts or ends with a space, the tool says so.

## Does ChatGPT put hidden characters in its text?

Sometimes there are unusual spaces in it. In 2025 people found the narrow no-break space, `U+202F`, in long answers of some ChatGPT models. Paste the text above and you will see whether yours has any.

They prove nothing about who wrote the text. The same spaces come from word processors and web pages, and text from a chatbot often has none. Taking them out does not change a word, and it does not get a text past a program that judges the way it is written.

## Can hidden characters carry a message?

Yes. Unicode has a set of tag characters, one for each letter, that show nothing, and a run of variation selectors after a single emoji can hold a whole text. A person sees nothing. A program that reads the text, a chatbot included, can read all of it, which is why such messages are used to slip instructions to a chatbot and words past a mail filter. When the tool finds one, it shows what it says.

## What does it not find?

- **Letters that look like others**, such as the Cyrillic letter `U+0430` in place of the Latin `a`. They are visible, so nothing is hidden. [Comparing two texts](/tools/compare-two-texts/) finds them.
- **Text hidden by its look**: white letters on a white page, or a font size of zero. Pasted here as plain text, it is simply visible.
- **Line ends, in Firefox on Windows and macOS.** That browser turns Windows line ends into plain ones before any page sees the paste.

A text can have up to 200,000 characters.

## How do I test my own form with them?

Type them into it and look at what it keeps. The pack [whitespace](/packs/whitespace/) has these characters as ready values, each with what it breaks, and [Unicode test strings](/unicode-test-strings/) covers the rest of the difficult text. In a terminal, `nkb tool inspect` says the same about a file: [nkb tool inspect](/docs/cli/tool/inspect/).
