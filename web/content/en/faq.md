---
title: Questions
seoTitle: FAQ - test data, the Big List of Naughty Strings, shortcuts
description: Answers about Naughty Keyboard - how it differs from the Big List of Naughty Strings, whether it is free, what it needs, which systems it runs on, and more.
lead: "The questions people ask first, answered in the first sentence."
layout: faq
faq:
  - question: What is Naughty Keyboard?
    answer: "A tool for testers and developers that types the next awkward value into the field in front of you with one shortcut: a trailing space, a zero-width space, `30.02.2026`, `=1+1`, a name of 65,535 characters. Every value says what it usually breaks and what a correct application does. It is a window, the palette, and a command line, `nkb`, over one engine."
  - question: How is it different from the Big List of Naughty Strings?
    answer: "That list is a plain file of strings under headings, and a good one. Naughty Keyboard is the rest of the job: it types the value into the field for you, one press at a time and in a fixed order, says what each value usually breaks and what a correct application does, shows an invisible character as a marker and counts the value four ways, and turns a finding into a report block for a ticket. If a list is what you want, `nkb emit` prints any pack as one. [The comparison](/big-list-of-naughty-strings/) goes into more detail."
  - question: Is it free?
    answer: "Yes. The program is GPL-3.0-only, and the built-in packs are CC BY 4.0, which each pack states in its own licence field. There is no account and no paid edition."
  - question: Does it need the internet?
    answer: "No. Neither the programs nor the browser extension open a network connection, have an account or send anything anywhere. [Security](/security/) says how that is checked, and [Privacy](/privacy/) what they keep on your machine."
  - question: Is there a browser extension?
    answer: "Yes, for Chrome, Edge and Firefox. It types the values of the same packs into a field of a web page with the palette's letters, offers values for the field's own limits, and says what the field kept. [The browser extension](/docs/browser-extension/) says how to install it."
  - question: Which systems does it run on?
    answer: "Windows 10 and 11, macOS 11 or newer on Apple silicon, and Linux on x64. Typing into other windows works on all three, and each system has its own conditions. Where a system has no way to type, the palette puts values on the clipboard for you to paste. [Honest limits](/docs/limits/) has the details."
  - question: Can I use the values in automated tests?
    answer: "Yes. `nkb emit` prints any pack as JSON, CSV or one value per line, escaped or raw, and every command has exit codes a pipeline can branch on. [nkb emit](/docs/cli/emit/) shows how."
  - question: Can I change the shortcuts?
    answer: "Yes, every one of them, in the shortcuts window or in `settings.toml`. A chord that takes a key or a character away from every application is kept, with a warning that says what it takes. [Shortcuts](/docs/shortcuts/) lists them."
  - question: Which version do I have?
    answer: "The About link in the palette says, with the author and the licence. `nkb --version` prints it, and on Windows both programs carry it in their file details, under Properties and Details."
  - question: Can I add my own values?
    answer: "Yes. A pack is one text file in your own folder, `packs` beside the settings file, and the palette and `nkb` offer it beside the built-in packs. [Write your own pack](/docs/write-a-pack/) goes through it step by step, and [the pack templates](/docs/pack-templates/) are ready to download and change. A value that cost you an afternoon once belongs in the catalogue, and the [Suggest a value](https://github.com/donislawdev/Naughty-Keyboard/issues/new?template=suggest_value.yml) form asks for the value, what it breaks and where you saw it."
  - question: Is this an attack tool?
    answer: "No. It is built for testing software you are responsible for, and the welcome window says so: use it only on systems you are allowed to test. Most built-in packs hold values that real users and real data produce. Two packs, one of classic checks for escaping and one of user names that forge log entries, are marked offensive in the palette, and none of their values is an exploit for a known vulnerability."
  - question: Why does it type rather than paste?
    answer: "Because a field meets most values from a keyboard, and some applications treat typing and pasting differently, which is worth testing on its own. When you want the other way, [clipboard mode](/docs/clipboard-mode/) puts each value on the clipboard instead."
  - question: Why is the line not cleared in Firefox?
    answer: "Most often because Firefox keeps accessibility services out. While `accessibility.force_disabled` is 1 in its `about:config`, the system sees nothing inside the window, and the palette will not press clearing keys it cannot aim. The value is still typed, added to what the field already held, and the palette names the setting. Set it to 0 and restart Firefox to have the line cleared. Older versions of Firefox had a box for it in their privacy settings, and the value it left stays after an update."
  - question: Why is it called Naughty?
    answer: "After the Big List of Naughty Strings, which is where the idea of this catalogue starts and which most testers already know. The word is theirs."
---
