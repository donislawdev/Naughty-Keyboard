---
title: The browser extension
seoTitle: Test values extension for Chrome, Edge and Firefox
description: A browser extension that types test values into a web page field with one shortcut, offers values for the field's own limits and says what the field kept.
lead: "The packs and the shortcuts of the palette, inside Chrome, Edge and Firefox. It reads the field you type into, so it also knows that field's limit and what the page said about a value, and it can check every field of a form at once."
---

## What does it do?

Put the cursor in a field of a web page and press {{< kbd "Alt+Shift+N" >}}: the extension types the next value of the pack into that field. The same chord again types the one after it. On macOS the chord is {{< kbd "Control+Shift+N" >}} in Chrome and Edge and {{< kbd "Option+Command+N" >}} in Firefox, and where the browser left a chord unset, the panel says so, and its **Set shortcuts** opens the page to set it. It carries the catalogue of the programs, {{< count "value" >}} values in {{< count "pack" >}} packs, and needs nothing installed outside the browser.

Because it works inside the page, it can do three things the palette cannot:

- **It knows the field's limits.** Press the shortcut of Find a value in a field that declares a maximum length, and the panel offers values made for that length: one under it, at it and one over it, in characters that weigh differently in bytes. A number field or a date field that declares `min` and `max` gets the numbers or the days around them.
- **It says what happened.** After a value goes in, it reads the field back and says whether the field kept it whole, cut it at its limit, trimmed it or changed it, and what the page said about it, such as a message of an invalid field.
- **It checks a whole form.** One click types a test value into every field of the form and lists what each one kept. [How that works](#can-it-check-a-whole-form-at-once) is below.

## How do I install it?

Install it from your browser's own store, and the browser keeps it up to date:

- [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc)
- [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)
- [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)

A new version reaches a store after the store has reviewed it, so a store can be a version behind the newest release. Every release also carries the extension, in three files:

- `nkb-extension_VERSION_chrome.zip`, for Chrome {{< oldest-browser "chrome" >}} or newer and for Microsoft Edge. Unpack it into a folder of its own, open `chrome://extensions` (in Edge `edge://extensions`), switch on developer mode and choose **Load unpacked** with that folder.
- `nkb-extension_VERSION_firefox.zip`, for Firefox {{< oldest-browser "firefox" >}} or newer. Firefox installs for good only extensions Mozilla has signed, so this file loads as a temporary add-on, which Firefox removes when it closes: open `about:debugging`, choose **This Firefox**, then **Load Temporary Add-on**, and pick the zip.
- `nkb-extension_VERSION_source.tar.gz`, the source both are built from, with the commands that build them again.

`VERSION` stands for the version, such as `0.7.0`. The files are on [the releases page](https://github.com/donislawdev/Naughty-Keyboard/releases), and [Verifying a download](/docs/verify-a-download/) says how to check them.

## What is in the side panel?

The extension's button in the toolbar opens its panel, the side panel in Chrome and Edge and the sidebar in Firefox. From the top:

- **The pack.** Its name, which opens Find a value. The shortcuts Next pack and Previous pack move through the packs in the order the programs have them, each starting at its first value.
- **Each value.** **Insert at cursor** types a value where the cursor is, and **Replace the field** puts it in place of what the field holds.
- **What the shortcut types next.** The value, which one it is of the pack, and what it usually breaks.
- **Every field of a form at once.** **Check the form** opens the window that types a value into every field of a form.
- **Last sent.** The value that went out last, what the field kept of it and what the page said, with **Copy** for the value and for the report block.
- **Find a value**, to search every pack for one value, with the values you chose last.
- **Length limit**, **Number range** and **Date range**, under Generators, which make the values that test a rule you type and offer the one the field declares. [The palette's page](/docs/palette/#can-it-make-values-for-a-limit-or-a-range) says what each makes.
- **Add your own packs**, which opens the Pack folder window, where you import a folder of your own packs. **Pack folder** at the top opens it too. The browser asks first whether to let the extension have the files of that folder. Its question speaks of uploading, and the files go only to the extension, inside the browser. Every file is checked with the rules of [`nkb lint`](/docs/cli/lint/), and the extension keeps a copy, so the packs stay after the browser closes.
- **Tools**, a link at the foot of the panel beside GitHub, Donate and About, which opens the two tools of the palette over the panel: one shows every character of a text you paste, the other says whether two texts are the same. [The Tools window](/docs/tools/) describes both.
- **Shortcuts**, the list of every action with its chord, and **Set shortcuts**, which opens the browser's page for them.

## Can it check a whole form at once?

Yes. Click into the form, choose **Check the form** in the side panel, and click **Check the form** again in the window that opens. If you have not pressed any of the extension's shortcuts on that page yet, the browser keeps the extension out of it. The window then names a shortcut to press in the page, and the check starts with that press.

The check types one test value into each field of the form, moves on to the next one the way you do with Tab, and lists for each field what it kept, what the browser's own check says and what the page said. The values fit the fields: a field with a length limit gets one just over it, a number or a date field an awkward number or date, an e-mail field an awkward address. Values of a pack marked offensive are never among them. Where your cursor is in no form, the check takes the fields you can see on the page.

- **Submitting is blocked.** While the check runs, the extension stops the form from being submitted and says how many times the page tried. A page that sends data with code of its own, for example one that saves each field as you leave it, cannot be blocked.
- **Next values** checks the form again with other values, always in the same order. **Same values** checks it with the ones it just used, for example after a fix.
- **Put back** types back what the fields held before the check. It works until you reload or leave the page, and not for password fields, which the extension never reads.
- **Copy** gives the whole list as text for a ticket.
- **What it leaves alone, it counts.** Tick boxes, lists, file fields and fields that are read-only, disabled or out of sight stay as they were. One check types into 100 fields at most.

## Which shortcuts does it use?

The palette's letters, with `Alt+Shift` on Windows and Linux. A browser decides itself which chord an extension gets, so the tables below are what the extension asks for. You can change any of them on the browser's page of shortcuts, `chrome://extensions/shortcuts` in Chrome (in Edge `edge://extensions/shortcuts`), or **Manage Extension Shortcuts** under the gear on `about:addons` in Firefox.

### Chrome and Edge

An extension may ask Chrome and Edge for four chords, so it asks for the four a tester presses most. On Windows and Linux the browser may leave them unset, because `Alt+Shift+N`, `P`, `R` and `B` are its own there. On macOS the extension uses `Control+Shift`, because Chrome takes no chord with `Command` and `Option` together, and `Option+Shift` types characters on a Mac.

{{< extension-shortcuts "chrome" >}}

### Firefox

Firefox gives an extension every chord it asks for. On Windows and Linux, though, `Alt+Shift` and a letter can open one of Firefox's own menus, and which letters do depends on the language of Firefox: `N` is free in English and opens the Tools menu in Polish. So when the extension is installed or updated, it takes the second chord of the table wherever a menu has the first one. It never changes a shortcut you set yourself. If you switch Firefox to another language later, the panel names the shortcuts that open a menu, with **Set shortcuts** under them. On macOS a text field acts on `Control+Shift` itself, so there the extension uses the palette's own chords, `Option+Command` and the letter, and Firefox keeps `Option+Command+F` and `Z` for itself.

{{< extension-shortcuts "firefox" >}}

An action marked as not available yet does nothing when you press its chord, and the panel says so.

## What does it read, and what does it keep?

What it reads, in the words it is held to:

> The extension reads only the field you are typing into, or, when you click Check the form, the fields of that form, and only when you press one of its shortcuts or click its panel: what the page declares about a field (its kind, its limits, its label), what the field holds just before and after a value goes in, and what the page then says about it. Where the field is in no form, Check the form takes the fields you can see on the page. What the fields held before the check stays in that page, so that Put back can type it again. It never reads any other field, the text of the page, cookies, or the address past its path, and it never reads what a password field holds. Nothing it reads leaves your browser: it connects to no server, and it writes to the clipboard only when you click Copy or ask for the report block.

Its Tools window works on the text you give it: what you type into its boxes or paste there. The browser hands a pasted text over with the paste, and the extension has no way to read the clipboard by itself.

[Privacy](/privacy/) says what it keeps and for how long, and [Security](/security/) what holds each part of this promise.

## What does it ask the browser for?

{{< extension-permissions >}}

## Where does its reach end?

- **At the page in front.** It works in the page in front, after you press one of its shortcuts there. That is what the browser lets it do without asking for every site.
- **At frames from another site.** A field in a frame that comes from another site is out of its reach, and the panel names that site.
- **At the browser's own pages and the stores.** Browsers keep every extension out of their settings, their new tab page and their add-on stores.
- **At what a password field kept.** In a password field it types, but never reads back what the field holds, so it cannot say whether the field kept the value.
