---
title: The Tools window
seoTitle: Inspect and compare text - code points, names and bytes
description: The Tools window shows every character of a text with its code point, Unicode name and bytes, and says if two texts that look the same are the same.
lead: "Paste a text to see every character in it, or paste two to see whether they are the same, the same after normalization, or where they differ."
---

## How do I open it?

In the palette, click **Tools** in the header of the value window. The Tools window opens beside the palette and does not stay on top, so you can click into another application, copy a text there, and come back to paste it. ✕ or {{< kbd "Escape" >}} closes it.

On the left are the two tools, **Inspect a text** and **Compare two texts**. {{< kbd "Ctrl+Tab" >}} moves to the next one and {{< kbd "Ctrl+Shift+Tab" >}} to the one before, on macOS {{< kbd "Control+Tab" >}} and {{< kbd "Control+Shift+Tab" >}}.

The side panel of [the browser extension](/docs/browser-extension/) has the same two tools, under **Tools** at its foot. [What differs there](#is-it-the-same-in-the-browser-extension) stands below.

## How do I put a text in?

Type it, or paste it with {{< kbd "Ctrl+V" >}}, {{< kbd "Command+V" >}} on macOS, or with **Paste** above the box. Both add to the end of the text in the box. {{< kbd "Backspace" >}} takes away the last character as you see it, so a letter with an accent or an emoji made of several code points goes with one press. **Clear** empties the box.

The box shows the start and the end of a long text, with a note of how much of it is shown, and the list below it names every character, also the ones the box cannot show. A box holds at most 65,536 code points. A paste that would go over that adds nothing, and the line at the bottom of the window says why.

The boxes keep their text while the palette runs, so you can close the window and find it again. Nothing in them is written to a file.

## What does Inspect show?

Above the list:

- **Length** in four units: graphemes, which are characters as a person counts them, code points, UTF-16 units and bytes in UTF-8. Bytes that are not UTF-8 and lone surrogates are counted apart.
- **Shape**: what is hard to see, such as a space at either end, a character of no width or a control that changes the direction of text.
- **Normalization**: which of the four Unicode normal forms change the text, and how many code points it has in them. A text that NFC changes is stored differently by a system that normalizes, and may not be equal to what was typed.

The list has a row for each character: the grapheme it belongs to, the character, its code point, its general category, its bytes in UTF-8 and its Unicode name. A combining mark is drawn on a dotted circle, so it can be seen on its own. A byte that is not UTF-8 and a lone surrogate have a row of their own, which says what they are. The arrow keys, {{< kbd "Page Up" >}}, {{< kbd "Page Down" >}}, {{< kbd "Home" >}} and {{< kbd "End" >}} scroll the list.

## What does Compare say?

Put a text in each box. {{< kbd "Tab" >}} moves between them. Once both hold a text, a verdict stands above the list:

- **identical**: the same code points in the same order.
- **same after NFC**: the same characters, written with different code points, such as `é` as one code point or as `e` and a combining accent. A system that normalizes keeps them as one text, and one that does not keeps two.
- **same after NFKC**: one text has compatibility characters, such as fullwidth letters, ligatures or superscripts, where the other has plain ones.
- **white space at the ends**, and nothing else.
- **invisible characters**, and nothing else.
- **different**.

The list below shows where the texts differ: each character taken out of the first text and each put in from the second, with its position, code point, bytes and name.

## Does it read my clipboard?

Only when you paste into a box, with the key or with **Paste**. That is the one place where the palette reads the clipboard, as the [security page](/security/) says. On Windows the text is read the way the clipboard holds it, so a lone surrogate reaches the list as it is, not as a replacement character.

The clipboard is read away from the window, so a program that holds it cannot freeze the window. A paste that takes longer than a tenth of a second says so in the line at the bottom, and when another program holds the clipboard, nothing is pasted and the line asks you to paste again in a moment.

## Is it the same in the browser extension?

The tools, the names and the verdicts are the same. The window opens over the side panel, in one column, and three things differ:

- **You paste with the key only**, {{< kbd "Ctrl+V" >}} or {{< kbd "Command+V" >}}. A **Paste** button would need a permission to read the clipboard, and the extension does not ask for one.
- **The boxes keep their text until the panel closes.** Closing only the window keeps it, as in the palette.
- **In Firefox on Windows and macOS a paste loses the kind of its line ends.** Firefox makes each of them an LF before a page or an extension sees the text, so an LF in the list may have been a CR LF or a CR in the text you copied. The window says so under the box. In Chrome and Edge, and in Firefox on Linux, the list shows the line ends as they were copied, and so does the palette on every system.

## Can I do it without the program?

Yes, on this website. The [invisible character detector](/tools/hidden-characters/) shows the hidden characters of a text and takes them out, and [Compare two texts](/tools/compare-two-texts/) says where two texts differ. Both run in your browser, and the text never leaves the page.

## Can a script do the same?

Yes. [nkb tool inspect](/docs/cli/tool/inspect/) and [nkb tool compare](/docs/cli/tool/compare/) give the same answers for a text given as a word, a file or a pipe, as a table or as JSON. The window and the commands use the same names and the same sentences.
