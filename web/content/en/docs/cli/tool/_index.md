---
title: nkb tool
command: tool
layout: command
seoTitle: nkb tool - look closely at a text from the command line
description: nkb tool runs the tools of the Tools window in a terminal or a script. inspect names every character of a text, compare says if two texts are the same.
lead: "The tools of the Tools window, for a terminal, a script or a CI pipeline: give a tool a text as a word, a file or a pipe, and read its answer as a table or as JSON."
---

`nkb tool` on its own lists the tools, and each one has a help of its own, for example `nkb tool inspect --help`. A tool looks at a text and changes nothing, on the screen or anywhere else.

## How does a tool take a text?

The same way in every tool: as a word after the name of the tool, from a file with `--file`, or from standard input when you give neither. A file and standard input hold at most 1 MiB. The text arrives as it is. A byte order mark is a character, so is the line ending a pipe adds, and bytes that are not UTF-8 are shown where they stand rather than replaced.

A text that starts with `-` comes after `--`, as in `nkb tool inspect -- -1`.

Windows PowerShell 5.1 sends a pipe to a program in ASCII, so every other character arrives as a question mark before the tool sees it. Use `--file` there, or PowerShell 7.

## Where else are they?

In the palette. **Tools** in the header of the value window opens the [Tools window](/docs/tools/), which gives the same answers while you type or paste. And on this website: the [invisible character detector](/tools/hidden-characters/) and [comparing two texts](/tools/compare-two-texts/) need no installation.
