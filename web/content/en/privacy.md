---
title: Privacy
seoTitle: Privacy - what Naughty Keyboard reads, keeps and sends
description: Naughty Keyboard has no account, no server and no telemetry. What the programs, the browser extension and this website read, what they keep, and for how long.
lead: "Naughty Keyboard collects nothing about you. There is no account, no telemetry and no server of this project. This page says what the programs, the browser extension and this website read, and what they keep on your machine."
---

## Does it collect any data?

No. Neither the programs nor the browser extension send anything anywhere: they open no network connection, check for no update and have no account. This project has no server that could receive anything. The GitHub and Donate links, in the palette's header and at the foot of the extension's panel, open those pages in your browser only when you click them, and those sites have privacy policies of their own. What they read stays on your machine, and the little they keep is in files and browser storage you can see and remove.

## What do the programs read?

The palette, `nkb-gui`, and the command line, `nkb`, type a value into the field that has the keyboard focus. Before a value goes out they read a little about that field, so they can say where the value went: the kind of control it is, the name of the program it belongs to, and on Windows whether that program runs with higher privileges than they do. They never read a window's title, the text of a control or what a field holds. [Security](/security/) names the tests that hold those reads to a list.

## What do the programs keep?

- **Settings.** The palette keeps `settings.toml` in your configuration folder: the pack it was on, where it stood on your screens, whether it was collapsed and whether you closed its welcome, how a value meets the field, your shortcuts, your team folder, the language of the windows, whether AI assistants are allowed, and the values you chose last in Find a value, by their names in the catalogue. Never a value, a window title or what a field held. [The palette's page](/docs/palette/) says where the file is.
- **Three numbers, for one message.** In the same file the palette counts how many values it typed, on how many days, and which day was the last. After 1000 values on 10 different days it asks you, once, whether you want to support the project, and then it removes the three from the file and stops counting. They are sent nowhere.
- **Under Wayland**, a small file in your state folder with the desktop's answer to whether the palette may press keys, and the desktop entry a desktop wants before it offers shortcuts, written only when you click the button for it.
- **Files you ask for.** `nkb new-pack` writes the pack you name and `nkb fmt` the file you give it, and the Pack folders window creates your own packs folder when you click Create and open.

They keep no history of what they typed or where.

## What does an AI assistant get?

Nothing, until you allow it with `nkb mcp allow` or in the palette's settings and connect an app with [`nkb mcp`](/docs/ai-assistants/). Then the app with the assistant starts `nkb` on your machine and asks it questions. `nkb` reads those questions, with any text you asked the assistant to inspect or compare, and answers from the built-in packs. It never offers your own packs or the packs of your team, and it keeps nothing. Each time the assistant uses a tool, `nkb` writes one line, with the tool's name and never the text it looked at, and the app may keep those lines in its log.

`nkb` still opens no network connection, but the app does. What you tell an assistant and what `nkb` answers it go to the assistant's provider, under that provider's privacy policy.

## What does the browser extension read?

In the words it is held to:

> The extension reads only the field you are typing into, or, when you click Check the form, the fields of that form, and only when you press one of its shortcuts or click its panel: what the page declares about a field (its kind, its limits, its label), what the field holds just before and after a value goes in, and what the page then says about it. Where the field is in no form, Check the form takes the fields you can see on the page. What the fields held before the check stays in that page, so that Put back can type it again. It never reads any other field, the text of the page, cookies, or the address past its path, and it never reads what a password field holds. Nothing it reads leaves your browser: it connects to no server, and it writes to the clipboard only when you click Copy or ask for the report block.

Its Tools window works on the text you give it: what you type into its boxes or paste there. The browser hands a pasted text over with the paste, and the extension has no way to read the clipboard by itself.

## What does the browser extension keep?

Everything it keeps is in the browser's storage for this extension, which no web page can read:

- **Until you remove the extension:** its settings, which are the pack, how a value meets the field and the values you chose last in Find a value, and a copy of the packs you imported from a folder.
- **Until the browser closes:** the place in the pack and the value sent last, with its report block. The report block names the page the value went into, by its address cut to the site and the path, and the field, by its label. The last check of a form is kept as long, as the list you see: the page and its fields, named the same way, the value typed into each and what came of it.
- **Until you leave the page:** what the fields of a form held before the check, so that **Put back** can type it again. It stays in that page, is written nowhere, and never includes a password.

What the boxes of its Tools window hold is not kept at all: it is gone when the panel closes. Removing the extension removes the rest. In Firefox the extension also declares, in the way Firefox asks for, that it collects no data. Its use of what it reads adheres to the Chrome Web Store User Data Policy, including the Limited Use requirements: the data serves only the extension's one purpose and goes to nobody. [The extension's page](/docs/browser-extension/) lists every permission it asks for and why.

## What about the clipboard?

The programs and the extension write to the clipboard only when you ask: the report block, the palette's clipboard mode, and the Copy buttons. The one place in the programs that reads it is a box of the palette's Tools window, when you paste into that box. The extension has no permission to read the clipboard. When you paste into a box of its Tools window, the browser gives it that one text, as it does in any page.

## What does this website collect?

The website sets no cookie and loads nothing from another site. The only pages that run a script are the ones with [a tool](/tools/), such as the invisible character detector. The script checks the text in your browser. It does not send the text anywhere and does not keep it, and the page tells the browser to refuse every connection, so it could not send it.

The website is served by GitHub Pages, and GitHub logs the IP address of every visit for security purposes, as [its documentation of GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) says. That log is GitHub's, and [the GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) covers it. Links to GitHub and to the donation page take you to other sites, with policies of their own.

## Who do I ask?

Open [an issue](https://github.com/donislawdev/Naughty-Keyboard/issues) in the repository, or, for something you would rather not post in public, send [a private report](https://github.com/donislawdev/Naughty-Keyboard/security/advisories/new).

## When does this page change?

When a program or the extension starts to read or keep something it does not today, this page changes in the same change of the code. The page is a file in the repository, so [its history](https://github.com/donislawdev/Naughty-Keyboard/commits/main/web/content/en/privacy.md) shows every change and its date.
