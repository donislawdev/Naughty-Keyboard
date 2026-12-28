---
title: Security
seoTitle: Security - what it reads, what it writes, and how to check
description: Naughty Keyboard types into the window you are looking at. What it reads to do that, what it never reads, where it writes, and the tests that hold each promise.
lead: "Naughty Keyboard types text into the window you are looking at. That is the product. Everything below follows from that sentence."
---

## What does it read?

On Windows, before it sends a value, it reads the kind of control that holds the keyboard focus, from a closed list of properties, the file name of the program that owns the window, never its title, and one number: whether that program runs with higher privileges than it does. It reads no title, no text and no value of any control, and it does not watch which window comes to the front. The tests `field_reads_only_kinds` and `program_reads_only_its_name` hold those reads to a list, so a new one fails the build until somebody changes the list on purpose. On macOS and Linux it reads the kind of control that holds the keyboard focus through the accessibility interface of the system, from a closed list, never a title, a text or a value of any control. The tests `ax_reads_only_kinds` and `atspi_reads_only_kinds` hold those reads to a list in the same way.

## Which keys does it send?

The characters of the value, and nothing else. The one exception is clearing the line first, with Home, Shift+End and Delete, which the palette does by default and `nkb send` only with `--clear`. The test `keystrokes_have_named_doors` fails if a call that sends keys appears anywhere other than the places it names. Under Wayland those three keys go through the desktop's remote-desktop portal, so the desktop asks you once, in a window of its own, whether this program may press keys. The answer is kept in a small file in your state folder, and the session with the portal is open only while a line is cleared.

## Where does it refuse?

Where the keys would be lost or misread. A window running with higher privileges would drop them without a word, so for such a window the palette uses the clipboard. It sends nothing while Ctrl, Alt, Shift or Win is held down, so the value is not turned into shortcuts, and nothing when the focus is on a button, a link or a list item. Where it cannot tell what has the focus, it sends, and says so.

## Does it use the clipboard?

Only after a press or a click of yours. It writes to it in three places: copying the report block, clipboard mode, and the palette's Copy buttons. It reads it in one: a box of the [Tools window](/docs/tools/), when you paste into that box. It never pastes into another program for you. The test `clipboard_has_named_doors` names the places.

## Does it install a keyboard hook?

No. Its shortcuts are registered with the system's hotkey call, with a key grab on X11 and with the desktop's global shortcuts portal under Wayland, and each tells it only that one of its own chords was pressed. Around a send it asks the system whether Ctrl, Alt, Shift, Win and Escape are down, and whether the keys it has just sent arrived, and nothing else about the keyboard.

Under Wayland one thing is different. To hand text to a field, `nkb send` and the palette make a small input method engine of their own the active one for the length of the send, because that is how the desktop takes text for a field. Every key you type meanwhile passes through it and goes back to the application unchanged, with two exceptions: Escape, which stops the send and is taken, and, while a line is cleared, the one key the program has just sent, which is taken if a modifier is held. The engine exists only while the program does. If a send is killed, the desktop is left without an engine, and you switch input source once.

## Does it need administrator rights?

No. The programs carry no manifest that asks for them, and neither raises its own privileges.

## Does it connect to the internet?

No. No telemetry, no update check, nothing downloaded while it runs. The test `nothing_reaches_the_network` reads the source of every package and view and fails on a socket, a name lookup, an HTTP client or a dependency banned as a network client. The test `links_nothing_off_the_machine` reads the import table of both built programs and fails if either links a network library. On Linux, the palette's toolkit talks to the X server and the D-Bus session bus that your desktop names, which are sockets on this machine unless the desktop was set up to reach them over a network. The programs' own connections to the X server, the session bus, the IBus daemon and the accessibility bus are made only to a socket file on this machine, and an address that names a network one is refused.

## Where does it write?

The palette's settings go in `settings.toml` in your configuration folder, written through a temporary file. `nkb new-pack` writes one file in the current folder and never over an existing one. `nkb fmt` rewrites only the file it is given, and refuses and writes nothing if the change would alter a value. Under Wayland the palette also keeps the portal's permission in a small file in your state folder, and writes the desktop entry that a desktop wants before it offers shortcuts to a program only after you click the button for it. The other button takes it away.

## Is unsafe code contained?

Yes. The workspace forbids `unsafe`, and `nkb-sys`, the package that calls the operating system, is the only one where it compiles. The test `unsafe_lives_here_only` fails if another package gains the right.

## What about the browser extension?

It types into the field you are in, in the page in front, after you press one of its shortcuts there, and reads only that field. When you click **Check the form** in its panel, it does the same with every field of that form, and stops the browser from submitting the form until the check ends. Its scripts in a page may touch only the members of the page a closed list in its build names, and the build stops on any other. Its own pages may reach nothing but the extension's files, and the build stops on a script that names a way onto the network. It takes messages only from its own pages, so no web page and no other extension can steer it. It asks for no site of its own. [The browser extension](/docs/browser-extension/) lists every permission it asks for and why, and [Privacy](/privacy/) what it keeps and for how long.

## What about AI assistants?

An assistant app that you connect with [`nkb mcp`](/docs/ai-assistants/) gets the built-in packs and answers about the text it sends, and nothing else, and it gets those only after you allow it with `nkb mcp allow` or in the palette's settings. When the settings file cannot be read, the answer is no. The command listens on no port, writes no file and opens no file the assistant names. Typing into a window and the clipboard are not among its tools, so a text the assistant reads somewhere cannot make Naughty Keyboard act for whoever wrote it. The test `every_command_has_a_tool_for_an_assistant_or_a_reason_why_not` names what each command gives an assistant and why `nkb send` gives nothing.

## How do I report a security problem?

Privately, through [GitHub's private vulnerability reporting](https://github.com/donislawdev/Naughty-Keyboard/security/advisories/new), not in a public issue. [SECURITY.md](https://github.com/donislawdev/Naughty-Keyboard/blob/main/SECURITY.md) says what is in scope and what to include. A program that types into the window in front is the product, so a report has to show it typing into a window you did not choose, sending keys it says it never sends, or reading more than it says it reads.

## How do I know the download is genuine?

[Verifying a download](/docs/verify-a-download/) has the commands, the fingerprints of the signing certificates and what each check proves.
