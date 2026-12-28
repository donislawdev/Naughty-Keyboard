# What the stores show

The texts the extension's pages in the Chrome Web Store, Microsoft Edge
Add-ons and Firefox Add-ons are filled in with, one section for each field the
stores ask for. They say what the README and the website say, and a change of
what the extension reads, keeps or asks for changes them in the same change.

The name and the short description come from the manifest,
`src/_locales/en/messages.json` (`extName`, `extDescription`), so they are not
repeated here.

## Summary

Firefox Add-ons, 250 characters at most.

> Types test values that break software into the field you are in, one
> shortcut at a time: invisible characters, emoji, overlong names, dates that
> do not exist, numbers at their limits. Makes values for the field's limits
> and says what it kept.

## Description

All three stores.

> Your form works, until someone types this. Naughty Keyboard types the next
> awkward value into the field you are in with one shortcut: a trailing space,
> a zero-width space, 30.02.2026, =1+1, a name of 65,535 characters. Every
> value says what it usually breaks and what a correct application does
> instead.
>
> - The catalogue comes with it: the packs of the Naughty Keyboard programs,
>   from white space and Unicode to dates, numbers, file names, e-mail
>   addresses, injections and look-alike pairs.
> - Alt+Shift+N types the next value of the pack, and the side panel shows
>   the pack, the value that comes next and what it breaks. Where the
>   browser leaves a shortcut unset, the panel opens the page to set it once.
> - It knows the field's limits. A field that declares a maximum length gets
>   values made for it, one under, at and one over the limit, in characters
>   that weigh differently in bytes. A number or a date field that declares
>   its least and its most gets the values around them.
> - It says what happened. After a value goes in, it reads the field back and
>   says whether the field kept it whole, cut it, trimmed it or changed it,
>   and what the page said about it.
> - It checks a whole form. Check the form types one test value into every
>   field of the form, chosen for the field's kind and limits, and lists what
>   each one kept and what the page said. Submitting the form is blocked
>   meanwhile, and Put back types back what the fields held.
> - It writes the bug report. One more shortcut copies a report block with
>   the value written so that someone else can type it back, how large it is,
>   and what the field kept.
> - Tools looks inside a text: paste one to see every character of it, also
>   the invisible ones, with its code point and Unicode name, or paste two to
>   see whether they are the same and where they differ.
> - Find a value searches every pack, and Pack folder imports packs of your
>   own, each checked by the same rules as the nkb lint command.
>
> What it reads: only the field you are typing into, or, when you click Check
> the form, the fields of that form (of the page, where the field is in no
> form), and only when you press one of its shortcuts or click its panel. It
> never reads any other field, the text of the page, cookies, or the address
> past its path, and it never reads what a password field holds. The Tools
> window works on the text you type or paste into it, and keeps none of it.
> Nothing it reads leaves your browser: it connects to no server, has no
> account and collects nothing.
>
> Use it only on software you are allowed to test.
>
> Free and open source, GPL-3.0 for the code and CC BY 4.0 for the packs. The
> palette and the command line for Windows, macOS and Linux, and the source,
> are at https://github.com/donislawdev/Naughty-Keyboard

## Category

- Chrome Web Store: Developer Tools.
- Microsoft Edge Add-ons: Developer tools.
- Firefox Add-ons: Web Development.

## License

Firefox Add-ons: GNU General Public License v3.0. The packs inside are CC BY
4.0, which the description says.

## Addresses

- Homepage: https://naughtykeyboard.donislawdev.com/docs/browser-extension/
- Support: https://github.com/donislawdev/Naughty-Keyboard/issues
- Privacy policy: https://naughtykeyboard.donislawdev.com/privacy/

## Single purpose

Chrome Web Store.

> Types test values into the form fields of a web page the user is testing,
> one value per shortcut or one into each field of a form at a click, and
> reports what each field kept, for testing how web forms handle awkward
> input.

## Why each permission

Chrome Web Store, one field for each permission. Firefox asks for the first
three only.

- **activeTab.** The extension types into the page in front only after the
  user presses one of its shortcuts there. activeTab gives it that page for
  that press and no other site, so it needs no host permission.
- **scripting.** Runs the extension's own script in that page, which types
  the value into the focused field and reads that one field: its kind, its
  limits, its label, what it holds after the value goes in and what the page
  says about it. When the user clicks Check the form, it does the same with
  each field of that form.
- **storage.** Keeps the settings (the pack, how a value meets the field, the
  values chosen last), the packs the user imported from a folder, and until
  the browser closes the place in the pack, the value sent last and the
  result of the last check of a form.
- **sidePanel.** Shows the pack, the value that comes next and what the field
  kept in Chrome's side panel, which stays open while the user tests a page.
- **offscreen.** Opens a page of the extension with no window, with the
  CLIPBOARD reason, because the service worker cannot write to the clipboard.
  It writes the report block or a value when the user asks for it.
- **clipboardWrite.** Lets that page write the report block or a value to the
  clipboard when the user presses the shortcut for the report block or clicks
  Copy. The extension asks for no clipboardRead and has no way to read the
  clipboard by itself: a text the user pastes into a box of its Tools window
  comes from the browser with the paste, as in any page.

## Remote code

Chrome Web Store: "No, I am not using remote code."

> Every script and the WebAssembly module are in the package. The module is
> compiled from Rust in the same repository and loaded from the package by
> runtime.getURL. The content security policy allows `wasm-unsafe-eval` only
> to compile that module. Nothing is fetched from a network.

## Data use

Chrome Web Store, the first group of checkboxes: **Website content**. The
extension reads the one field the user types into, or the fields of the form
the user asks it to check, and the page's message about each, in the browser
only. A text the user pastes into the Tools window
stays in the panel until it closes. It transmits nothing.

The three certifications: the extension does not sell or transfer user data
to third parties, does not use it for anything unrelated to its single
purpose, and does not use it to determine creditworthiness or for lending.

Firefox reads the manifest's `data_collection_permissions`, which declares
no data collection.

## Notes for the reviewer

Firefox Add-ons, with the source archive, and the notes for certification
in Microsoft Edge Add-ons.

> The release carries the source both packages are built from,
> nkb-extension_VERSION_source.tar.gz. EXTENSION-BUILD.md in it names the
> Rust and wasm-bindgen versions, and the one command that builds both
> packages on Ubuntu 24.04 on ARM64, byte for byte the files submitted. The JavaScript in src/ is written by hand and not minified.
> nkb_web.js and nkb_web_bg.wasm are what wasm-bindgen writes for the Rust
> package crates/nkb-web.
>
> To try it: open any page with a text field, put the cursor in the field and
> press Alt+Shift+N (Option+Command+N in Firefox on macOS). The toolbar
> button opens the panel, and Check the form in it types a value into every
> field of that form. The extension makes no network request.
