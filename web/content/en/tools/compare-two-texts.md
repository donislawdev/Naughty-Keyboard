---
title: Compare two texts
url: /tools/compare-two-texts/
seoTitle: Compare two texts online - find the hidden difference
description: Two texts look the same and are not? Paste both to see every character that differs, with its Unicode name - look-alike letters, hidden spaces, accents.
lead: "For two texts that look the same and are treated as two. Paste both to see whether they are the same, and every character that differs, by its name."
webTool: two-texts
---

{{< web-tool >}}

## When does this help?

When your eyes say "the same" and a program says "no": a login that fails for a name typed correctly, a search that does not find a word that is right there, two rows of a sheet that will not match, a check that lets the same name in twice. An ordinary comparison marks the line. This one says which character it is, even when it cannot be seen.

## Why are two texts that look the same not the same?

There are five usual reasons, and the tool says which one it is:

- **An accent written in two ways.** `é` can be one character, or an `e` followed by a separate accent. macOS keeps file names in the second way, most keyboards type the first.
- **A hidden character**, such as a zero width space or a no-break space that came along with a copied text. The [invisible character detector](/tools/hidden-characters/) finds them in one text and takes them out.
- **A space or a line end at the start or at the end**, which a copied cell or line often brings.
- **A letter from another alphabet that looks the same.** The Cyrillic letter `U+0430` looks like the Latin `a`. That is how a fake address of a bank is made.
- **Another form of the same character**: a full-width `Ａ` typed on a Japanese keyboard, or `ﬁ` as one sign, copied from a PDF.

## Is upper case different from lower case?

Yes. Every character counts, so `Anna` and `anna` are different, and the tool shows the two letters.

## How long can the texts be?

Up to 200,000 characters each. When the two have little in common, there is no useful list of differences, and the tool says so instead of drawing one.

## Can I do this from the command line?

Yes. `nkb tool compare` gives the same answer about two files, and its exit code says whether there is a difference, so a script can ask it. See [nkb tool compare](/docs/cli/tool/compare/). To test how your own system treats such pairs, use the pack [look-alike-pairs](/packs/look-alike-pairs/).
