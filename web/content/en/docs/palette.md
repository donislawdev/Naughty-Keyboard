---
title: The palette
seoTitle: The palette - type the next test value into any field
description: How the palette works, what it shows about the next value, how it types without taking the focus, and how to find any value in every pack at once.
lead: "A small window that types the next value of a pack into the field you are in, and never takes the keyboard to do it."
---

## What is the palette?

The palette is `nkb-gui`, a window that stays beside the application you are testing and is driven by shortcuts. You click into a field of the application, press {{< kbd "Alt+Shift+N" >}}, and the next value of the pack arrives in that field. The palette does not take the keyboard focus, so the cursor never leaves the field you are testing, and you can press the same chord a hundred times in a row.

## What does it show?

- **The pack** at the top, with how far through it you are. Clicking its name opens the window for finding a value.
- **The next value**, the one the next press types, drawn so you can see it. A character nobody can see is drawn as a marker, a box open at the top, instead of as nothing. When the value is one half of a pair, `pair 1 of 2` or `pair 2 of 2` stands beside its name. Under it are two lines of what the value breaks, so you know what to look for before you type it, and the values that {{< kbd "Alt+Shift+P" >}} and {{< kbd "Alt+Shift+R" >}} would type.
- **The last value it typed**, folded until you open it, with four counts: graphemes, code points, bytes and UTF-16 units. The four differ exactly for the values most likely to break a field.
- **How each value goes in**: typed from the keyboard, or put on the clipboard for you to paste, and whether the line is cleared first or the value goes in at the cursor.
- **The keys** of every shortcut that works, along the bottom, under a heading that folds them away.

A name or a sentence too long for its place ends in `...`. Rest the pointer on it and the whole text appears beside it. The windows the palette opens, such as the value window and the shortcuts window, open beside it, on the side of the screen that has room for them.

## Can I type the same value into many fields?

Yes. Type it once with {{< kbd "Alt+Shift+N" >}}, then click into each of the other fields and press {{< kbd "Alt+Shift+R" >}}. It types the same value again and the counter stays where it is, so the next {{< kbd "Alt+Shift+N" >}} types the value that comes after it. The line under the next value says which value {{< kbd "Alt+Shift+R" >}} types. Before the first value of a pack there is nothing to repeat, and the palette says so.

## How does a value reach the field?

By default the palette clears the current line of the field with Home, Shift+End and Delete, then types the value the way a keyboard does, one character after another, at the pace the application takes them. A long value shows its progress while it types, and {{< kbd "Escape" >}} stops it, after which the palette says how much of it arrived.

It refuses rather than guesses. It types nothing while Ctrl, Alt, Shift or Win is held down, because the value would turn into shortcuts. It types nothing into a button, a link or a list item that has the focus. It clears nothing it cannot confirm is a text field, and it never clears a terminal, where those keys go to whatever program runs in it.

A window running with higher privileges than the palette, such as a program started as administrator, would drop the keystrokes without a word. For such a window the palette puts the value on the clipboard instead, says why, and leaves pasting to you. [Clipboard mode](/docs/clipboard-mode/) says more.

A code editor can surprise you. Monaco, the editor inside VS Code and many web pages, wraps a selection in the bracket or quote you type instead of replacing it, so a value that starts with one comes out around the old text. The palette never reads the field, so it cannot see a selection. Do not type a value over a selection in a code editor: put the caret in a one-line body and let the palette clear the line, or delete the old text first.

## How do I find a value?

Press {{< kbd "Alt+Shift+Space" >}}. The window that opens shows every pack as a list you can open, and searches the values of all of them at once as you type. Choosing a value makes its pack the one in use and that value the next one, so the next press types it. The values you chose there most recently, from any pack, are at the top. A value that is one half of a pair says which beside its name, and typing the name of a pair finds both of its values.

## Can it offer packs of my own or of my team?

Yes. A pack file in your own folder, `packs` beside the settings file, is offered beside the built-in packs, and so is a pack in a team folder, a folder your team keeps, for example in the repository of the application you test. Set the team folder in the Pack folders window, which **Add your own packs** in the list of the value window opens, and so does **Pack folders** in its header. **Choose folder** picks the folder in your system's folder window, or drop a folder on the window. **Stop using** forgets it, **Open** shows a folder in your file manager, and **Create and open** makes your own folder the first time. The window keeps the team folder as one line in `settings.toml`, which you can also write by hand:

```toml
[packs]
team-folder = 'C:\work\shop\qa-packs'
```

A pack in your own folder is used instead of a team pack of the same name, and a team pack instead of a built-in one. The window says where each pack comes from and what it is used instead of, and so does the palette when it opens such a pack. A pack that has errors is not loaded, and the pack it would replace is not loaded in its place either. The folders are read again each time the window opens, so a pack file you fixed shows without a restart. [Write your own pack](/docs/write-a-pack/) shows how to write one.

## Can it make values for a limit or a range?

Yes. Three rows stand at the top of the value window, under **Generators**. Each opens a window where you type the rule your field states, and the values that test it are listed as you type:

- **Length limit**: **At most**, **At least** or both, counted in graphemes, code points, UTF-16 units or bytes. You get the empty value, and one under, exactly at and one over each bound, in letters, multi-byte characters, emoji and a counterstring. For a field that checks what it is given, choose **E-mail address** or **Web address** and get whole addresses of those lengths.
- **Number range**: **From**, **To** or both, and the step if the field has one. You get the numbers at each bound and beside it, and one number written in other ways, such as `00100` and `1e2`. Choose whether your field writes a dot or a comma.
- **Date range**: **First day**, **Last day** or both, typed as 2026-12-31. You get the days at each bound and beside it, a day that is in no calendar, and one day written in other ways. Choose how your field writes a date.

Each row says what a field that keeps to the rule does with the value. **Use these values** hands them to the palette, and the shortcuts walk them the way they walk a pack.

The search of the value window is the short way in. Type `50`, and the first row is a length limit of at most 50, with a range of numbers up to 50 under it. Type a day, such as `2026-12-31`, and it is a range of dates until that day. In the generator window Tab moves between the lines and the choices, the left and right arrows change a choice, and up and down choose the value to start from.

In the palette each of these values says whether the field should take it, and its report block names the command that makes the same values, for example `nkb boundary --max-length 50 --unit bytes`. The values are the ones [nkb boundary](/docs/cli/boundary/) prints, and that page explains each kind. The palette does not keep them: after a restart it opens the pack you used last.

## Can I make it smaller?

{{< kbd "Alt+Shift+H" >}} collapses the palette to its header and expands it again. Once you know the shortcuts, click **Shortcuts** at the bottom to fold their list under its heading, and click it again to open it. The shortcuts keep working while their list is folded. The palette never hides and never moves on its own. On Windows, macOS and Linux with X11 you can minimize it: values are still typed, {{< kbd "Alt+Shift+H" >}} brings it back, and it comes back by itself when a press typed nothing, so that you see the reason. The cursor stays in your field either way. It is as tall as what it shows, and on a screen too small for that it ends at the bottom of the screen, above the taskbar or the Dock: the next value and the line at the bottom stay in view, and the last value sent, the two switches and the list of shortcuts scroll with the mouse wheel.

## What does it remember?

The pack you chose, whether it is collapsed, whether the list of shortcuts is folded, where it stood on each arrangement of screens, and your shortcuts, in `settings.toml`. Where it has no place yet, it opens in the top right corner of the screen. On Linux it opens there every time, because it does not remember the place there. On Windows the file is `%APPDATA%\Naughty Keyboard\settings.toml`, on macOS `~/Library/Application Support/Naughty Keyboard/settings.toml`, and on Linux `~/.config/naughty-keyboard/settings.toml`. A file it cannot use is left as it is and never overwritten.
