# Changelog

What changed for someone who uses Naughty Keyboard, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Changes wait under Unreleased until a release, which then gets a dated section of its own.

## [Unreleased]

### Added

- AI assistant apps can use Naughty Keyboard. `nkb mcp config` prints what to add to Claude Code, Claude
  Desktop, VS Code, Codex and others. The assistant then takes test values from the built-in packs, with
  what each one breaks and what a correct application does, makes the values at a limit, and says why two
  texts that look the same are not equal. Assistants get nothing until you run `nkb mcp allow` or turn
  them on in Settings. `nkb mcp` runs on your computer, opens no network connection and never types.
- **Settings**, a page of the main window: the theme and the sizes, your shortcuts, your pack folders, the
  language, the switch for AI assistants, and what this program is.
- **Help** on F1, in the program itself, so it opens without the internet. It starts at what belongs to
  the page you are on. A link leads to the website for more.
- The windows speak Polish as well as English. They follow the language of your system until you choose
  one in Settings. The text you copy for a bug report stays in English.
- **Themes**: seven looks for the main window, light and high contrast among them, and separate sizes for
  the text and for everything.
- After a lot of use the program asks once whether you want to support it. It never asks again, and it
  counts the uses only in your own settings file.
- Browser extension: **Check the form** in the side panel types one test value into every field of the
  form you are in and lists what each one kept, what the browser's own check says and what the page said.
  The values fit each field's kind and limits. Submitting the form is blocked meanwhile, **Put back** types
  back what the fields held, and **Copy** gives the list for a ticket. For this check the extension reads
  the other fields of that form, and only when you click the button. Passwords are still never read.

### Changed

- One **main window** replaces **Find a value**, the generators, the two text tools, the shortcuts, the pack
  folders, **About** and the first-run window. The packs you used last come first, one search goes over
  every pack, and the chosen value stands beside the list with what it can break. The window stays open
  when you go to another one, and closes with Escape or after Enter. The bar at its left collapses to
  icons.
- The windows no longer need a graphics driver, start faster and take far less memory.
- The links of the palette stand on a line of their own under the name of the pack, so a long name has
  room.
- Many sentences in the windows, in the extension and in `nkb send` are shorter and say what you can do.
  Where Firefox hides its fields from other programs, the reason now names the setting it has today.

### Fixed

- A shortcut that types a value never types it into a window of Naughty Keyboard. The keyboard goes back
  to your field first. When the program cannot tell which field you mean, it types nothing and asks you
  to click the field.
- On Windows, letters you type right after the shortcut that opens the main window go to its search. They
  used to go to the field you were testing.
- `nkb lint` and `nkb fmt` stay fast on a pack with thousands of unknown keys in one table. 24,000 of
  them took ten seconds and now take a fifth of one.
- Browser extension: when a page hangs on the value you typed into it, shows a message of its own or
  is closed, **Last sent** and the report block now keep that value and say **no answer**, and the
  shortcuts go on working in your other tabs. Before, the panel said **Nothing sent yet** and every
  shortcut waited until the page responded. If the page responds later, the side panel shows what the
  field kept.
- Browser extension: a shortcut with Space in it no longer also presses the button of the side panel you
  clicked last.

## [0.7.0] - 2026-12-23

Naughty Keyboard now makes test values for a range, such as a number from 1 to 100 or a date from
1 January to 31 December, and whole email and web addresses of an exact length. The browser
extension gets the palette's two text tools, and its **Copy** buttons work again.

### Added

- **Number range** and **Date range** beside **Length limit** in **Find a value**, in the palette and
  in the browser extension. Give the bounds your field states and get the values at each of them and
  just outside, and one number or day written in other ways, such as `1e2` for 100. On the command
  line they are `nkb boundary` and `nkb send` with `--min-number`, `--max-number` and `--step`, or
  with `--min-date` and `--max-date`.
- **Length limit** makes whole email and web addresses of an exact length, for a field that refuses
  anything else. On the command line it is `--content email` or `--content url`.
- The browser extension offers the range a number field or a date field declares with `min`, `max` and
  `step`, as it does with `maxlength`.
- The side panel of the browser extension has **GitHub**, **Donate** and **About** at its foot, as
  the palette has in its header. GitHub and Donate open the page in a new tab, and About shows the
  version, the author, the licence and the addresses of the website and the source code.
- **Tools** in the side panel of the browser extension, a link at its foot: the palette's two tools, one
  that names every character of a text you paste and one that says whether two texts are the same. In
  Firefox on Windows and macOS every line end of a paste arrives as an LF, and the window says so.
- **Add your own packs**, a row of its own above the packs in **Find a value**, opens the window where
  you point Naughty Keyboard at a folder of your packs or your team's. It is there in the palette and
  in the browser extension, and **Pack folders** in the header is a button now.

### Changed

- **Last sent** and its report block stay when you change the pack, so you can write the ticket
  after moving on. A value tried in the welcome window is no longer shown there as sent.
- The palette's first place is the top right corner of the screen, clear of the field you test.
- The welcome window names the value that arrived in its box and says what it breaks, and it says
  that each value clears the line first.
- Sentences in the palette and in the extension's panel name a value as the list does, not by its
  identifier. The report block still carries the identifier.
- In Firefox on Windows and Linux three shortcuts of the extension have new keys, because the old
  ones opened Firefox's own menus: going back one value is `Alt+Shift+Comma`, skipping a value
  `Alt+Shift+7` and copying the report block `Alt+Shift+9`.

### Fixed

- A minimized palette comes back with `Alt+Shift+H`, and by itself when a press typed nothing, so
  the reason is on the screen. Before, the shortcut only folded it out of sight. The keyboard stays
  in the application you test.
- On Linux with GNOME on Wayland, the palette could stop clearing the field once one of its windows,
  such as **Find a value**, had closed with the mouse over it. Each value was then added to the one
  before, until you started the palette again.
- A screen reader reads the rows of Find a value as a list, with the row that is chosen.
- In Firefox in a language other than English, some shortcuts of the extension opened a menu and
  typed nothing, `Alt+Shift+N` in Polish for example. The extension now takes a free key instead when
  it is installed or updated, `Alt+Shift+Period` in that case, and never changes a shortcut you set
  yourself. If a shortcut opens a menu all the same, the panel says so.
- In Chrome and Edge the panel now says that `Alt+Shift+N` is the browser's own shortcut, which may
  open a new tab, until you set it for the extension.
- **Copy** beside the value shown and beside the value sent last in the extension's panel did
  nothing. It copies the value again, and says so when the value is not in the pack in use any more.
- When the extension's panel cannot be drawn, it says why. Before, it could stay as it was with no
  word of the problem.
- In Edge, the query line of Find a value in the extension's panel no longer shows a tooltip that
  covers the line under it.
- `nkb lint` names the two halves of a pair in one order when neither is in the file. The order used
  to change from run to run, so two reports on the same file could differ.

## [0.6.0] - 2026-12-16

This release brings a browser extension for Chrome, Edge and Firefox, the Tools window and
`nkb tool` for looking inside a text and comparing two texts, and eight new packs.

### Added

- A browser extension for Chrome, Edge and Firefox. Its shortcuts, with the palette's letters, type
  the next value of a pack into the field you are in on a web page, and its side panel shows the pack,
  the value that comes next and what it breaks. It reads that one field, so it offers the field's own
  length limit and says what the field kept and what the page said. A release carries it for Chrome
  and Edge, for Firefox, and as its source. The README says what it reads and how to install it.
- The Tools window, opened by **Tools** in the header of the palette. **Inspect a text** shows every
  character of a text you type or paste: its code point, Unicode name, category and bytes, with the
  four lengths of the text, what in it is hard to see and what Unicode normalization would do to it.
  **Compare two texts** says whether two texts are identical, the same after normalization, or
  different only in white space or invisible characters, and lists where they differ. The window
  reads the clipboard only when you paste into one of its boxes.
- `nkb tool inspect` and `nkb tool compare` give the same answers in a terminal or a script, as a
  table or as JSON. `nkb tool compare` exits with 1 when the texts are not identical.
- Eight new packs with 104 values: `digits-non-latin`, `case-folding`, `sorting-order` and
  `versions` for digits from other scripts, letter case beyond ASCII, sort order and version numbers,
  `usernames`, `scunthorpe` and `range-pairs` for user names, profanity filter false alarms and from and
  to fields, and `log-forging`, user names with line breaks and terminal codes that add made-up log
  entries or hide real ones. The palette marks `log-forging` `offensive`.

### Changed

- `encoding-mojibake` 2.0: the value "Ideographic space in a name" is now
  `encoding-mojibake/ideographic-space-in-name`. Its old id, `overlong-space`, suggested an overlong
  UTF-8 encoding, which the value is not: it is a name with an ideographic space in the middle. A
  report that cites the old id no longer finds the value.
- The palette is 540 pixels wide instead of 480, so more of the pack's name shows beside the four
  links in its header. A name too long for the room left still ends in an ellipsis.
- The counter in the palette's header now says what it counts: `4 / 12 done` means four values of
  twelve were sent or skipped. The two arrows beside the next value show what a click does when the
  pointer rests on them, such as "Skip to value 6, without typing it", and screen readers read the
  same words instead of a bare number.

### Fixed

- `nkb new-pack` stopped by a full disk left a pack file cut off in the middle, and the next
  `nkb new-pack` with the same name said the name was taken. Now a new pack that could not be written
  whole is removed, so the name stays free for the next try.
- On Windows, saving the palette's settings or running `nkb fmt` failed at once when another
  program, such as an antivirus scan, a search indexer or a sync client, was holding the file for a
  moment. Now the write tries again a few times, for about a tenth of a second, before it says the
  file could not be written.
- In Notepad on Windows 11, some characters of a value went missing or came out different while
  its Spell check was on, and the palette and `nkb send` said nothing about it. Notepad's spell check
  does that to text typed by a program, at any pace. Now every value typed into Notepad says so,
  and tells you to check the field or turn off Spell check in Notepad's settings.
- In Notepad++, "Clear line first" did not clear the line: the palette said the system did not
  report the focus as a text field and typed the value after the old text. Notepad++ shows the
  system only a bare pane, but that pane is its editor, so the line is now cleared there, and only
  that line - the lines around it stay. LibreOffice shows the system nothing that tells a document
  from a spreadsheet, where the same keys would empty a whole row of cells, so its line is still not
  cleared, and the palette still says why.
- A second palette started while another one was running said once that every shortcut was taken,
  and the next pack you chose or the next arrow you clicked took that sentence away. The palette then
  looked ready, while every shortcut typed the values of the other palette. Now the sentence stays in
  the palette for as long as it has no shortcuts, and so does the sentence for any other reason it
  has none, such as a desktop that refused them.
- A shortcut that types a value, pressed while the value window, the length limit window, About or
  the pack folders window had the keyboard, typed the value into that window, and the palette listed
  it as sent. Now that window closes first, the keyboard goes back to the field you were in, and the
  value goes there. While the system window for choosing a pack folder is open, nothing is sent and
  the palette says why.
- With a team folder on a network share that answers slowly, opening the value window froze it and
  the palette until every pack was read, and the next pack and previous pack shortcuts waited as
  long. Now the value window opens at once and says it is reading the packs, what you type goes into
  the search, and the list comes when the packs are read. The pack shortcuts read only the packs they
  step past.
- Looking at a field on a web page in Chrome, Edge or another Chromium browser turned on an
  accessibility mode in which the browser works out the layout of every line of text on the page,
  and it stayed on until the browser closed. The palette no longer asks the page the question that
  turns it on.
- On a Wayland desktop, a send could leave you without the IBus input method you type with, such as
  one for Chinese or Japanese. A send makes an input method of its own the current one and gives
  yours back at the end, but when IBus did not answer the question which one was yours, nothing was
  given back. Now such a send does not start, and the palette and `nkb send` say what they say when
  IBus is not running: that they cannot type there without it.
- `nkb emit` built every value of a pack before it printed the first one, so a pack of your own or
  a team's with many very long values could take gigabytes of memory. Now it prints the values one
  at a time. A value the size rules refuse still stops it before anything is printed.
- On Windows, in a Microsoft Edge window just opened on a slow computer, the first value could be
  typed into a button that had the focus, and "Clear line first" could type it after the old text
  of a field. Edge takes a moment to tell the system what has the focus, and the palette and
  `nkb send` waited only half a second. Now they wait up to three seconds for it. If Edge never
  tells, each value sent there waits those three seconds.
- In the CSV from `nkb emit`, only the value was kept from starting with `=`, `+`, `-` or `@`, which
  a spreadsheet reads as the start of a formula. A name, `breaks`, `source` or any other cell taken
  from a pack file, which may be somebody else's, now gets the same protection.

## [0.4.0] - 2026-11-18

This release reads packs from a folder of your own and from a team folder, makes the values that test
the length limit of a field, and brings four new packs: passwords, search queries, injections and JSON
request bodies. As before, the Linux routes were measured on Ubuntu 26.04 only, with GNOME 50 for
Wayland and openbox for X11, so another desktop may behave differently.

### Added

- `nkb boundary` makes the values that test the length limit of a field. Give `--max-length`,
  `--min-length` or both, and it prints the empty value and the values one under, at and one over
  each bound, in six fills: the letter a, a counterstring that shows where a field cut it, characters
  of two, three and four bytes and a family emoji. `--unit` counts the limit in graphemes, code
  points, UTF-16 units or bytes, and in the last two the limit falls inside the last character of the
  value one over it. The formats are those of `nkb emit`.
- The palette makes the values for a length limit. **Length limit**, at the top of the value window
  under **Generators**, opens a window where you type the most a field takes, the least, or both, counted in
  graphemes, code points, UTF-16 units or bytes. The values `nkb boundary` prints are listed as you
  type, and Use these values hands them to the palette, where each says whether it is inside or
  outside the limit. A number typed in the value window's search opens it with that number. The
  report block names the `nkb boundary` command that makes them.
- `nkb send` types one of the values for a length limit. Give the limit instead of a pack, with the
  options of `nkb boundary`, and `--index` for the place of the value in the order `nkb boundary`
  prints them, as in `nkb send --max-length 50 --unit bytes --index 10`. `--index` is needed with a
  limit, because the first value is the empty one. After the value the command says what a field that
  keeps to the limit should do with it.
- A guide on the website to writing a pack of your own, from an empty folder to the first value
  typed into a field: where the file goes, every field, characters nobody can see, long values,
  dates that stay in the future, pairs, and the common errors `nkb lint` reports, each quoted from
  the program. Four pack templates to download beside it: a first pack, a field with a length limit,
  a sign-up form and booking dates, each passing `nkb lint` with no error and no warning.
- Packs of your own and of your team. A pack file in your own folder, `packs` beside the settings
  file, or in a team folder named by `team-folder` under `[packs]` in the settings file, is offered
  beside the built-in packs: in the palette, the value window and `nkb packs`, `show`, `emit` and
  `send`. A pack of the same name is used instead of the built-in one, and the palette, the value
  window, `nkb packs`, `nkb show` and the report block say where it came from. A broken pack in a
  folder is refused, never swapped for the built-in one.
- `--team-folder <folder>` on `nkb packs`, `show`, `emit` and `send` names the team folder for one
  run, so a pipeline with no settings file can use a team's packs.
- A Pack folders window, opened from the header of the value window. It shows your own folder and
  the team folder, how many packs each holds and how many of them replace another pack. Choose
  folder sets the team folder in the system's folder window, or drop a folder on the window. Stop
  using forgets it, Open shows a folder in the file manager, and Create and open makes your own
  folder. The choice is saved as `team-folder` in the settings file.
- A `passwords` pack of seventeen passwords that registration and login read differently. Four pairs
  are tests in three steps: register with the first half, log in with the second, read the result.
  They catch a hash that reads only 72 bytes, also behind a 37-character Polish password, a trailing
  space trimmed on one side only, and composed against decomposed accents. The rest are sixteen
  spaces, emoji that String.length counts twice, a 64-character passphrase, two breached passwords
  that meet the usual rules, a login field shorter than registration, Cyrillic, angle brackets and a
  plus sign in a form body.
- A `search-queries` pack of seventeen queries that a search box reads as something other than the
  text typed: a percent sign and an underscore in LIKE, a lone asterisk, a quote and a bracket never
  closed, a trailing backslash, C++ and C#, a phrase made only of stop words, AND as an operator,
  three spaces, a pasted link, an e-mail address, an invoice number with slashes and a query longer
  than web servers accept in a URL. One pair saves a record named `Łódź` and searches for `lodz`.
- An `injections` pack of eleven classic checks for escaping: a single quote, bold tags, a script
  tag, an image with an error handler, template expressions in double braces and with a dollar sign,
  a path that climbs out of its folder with slashes and with backslashes, a quote with an SQL
  comment, format specifiers and an XML external entity. The palette and `nkb packs` mark the pack
  `offensive`. None of the values is an exploit for a known vulnerability, and nothing is typed until
  you press a shortcut.
- A `json-payloads` pack of twelve request bodies that JSON parsers and databases read differently,
  among them a duplicate key, an integer above 2^53, 1001 nested arrays, an escaped NUL and a byte
  order mark. Each is one line, so `nkb emit json-payloads --format lines`
  gives one body per line for a script. Typed into a text area or into the Monaco code editor in Edge,
  all twelve arrive whole, although the editor closes brackets and quotes as they are typed. The field
  names are examples to rename to those of your API.
- Sixteen more names in `filenames-paths`, now version 1.1: a name that starts with a dash or with two
  dots, a percent sign with a plus and a hash, only an extension, several dots, no extension, an
  extension in capitals, an Office lock file name, `.htaccess`, `web.config`, `.env` and `desktop.ini`,
  an accent written as a character of its own, an extension in full-width letters, a percent-encoded
  NUL and line break, and a name of 101 bytes, one past the name field of a tar archive.
- The palette types the same value into field after field. Type it once, then press Alt+Shift+R in
  each of the other fields: **Repeat last value** types it again and the counter stays where it is,
  so the next value is still the one after it. A line under the next value says which value
  Alt+Shift+R types.
- The palette shows what the next value breaks before you type it, in two lines under the value.
- A name or a sentence that ends in `...` because it is too long for its place shows its whole text
  when you rest the pointer on it, in the palette and in every window it opens.

### Changed

- On a small screen the palette and the shortcuts window no longer reach past the bottom of the
  screen. The palette is never taller than the room between its top edge and the bottom of the
  screen, above the taskbar or the Dock: the next value and the line at the bottom stay in view, and
  the last value sent, the two switches and the list of keys scroll with the mouse wheel when they
  do not fit. The shortcuts window fits the same way, and its list scrolls with the selected
  shortcut kept in view.
- The windows the palette opens, such as the value window and the shortcuts window, open beside it,
  on the side of the screen that has room for them, instead of where the system puts a new window.
  They now stay above the taskbar, the Dock or a panel.
- A shortcut without Ctrl, Alt or Win, or one a keyboard layout types a character with (AltGr on
  Windows, Option on a Mac), is no longer refused. The shortcuts window keeps it, marks its row and
  says what it takes from every other application, and the palette says the same when it starts
  with such a shortcut in `settings.toml`. When the palette holds a key alone as a shortcut, it types
  the values through other keys on Linux and on a Mac, so they still arrive whole.
- When the system takes too long to say what has the keyboard, `nkb send --clear` and the palette
  now say that the system did not identify the focus in time, and that the next send may find the
  application ready. The value still goes in without clearing the line first. Before, they said that
  the system does not report the focus as a text field. On Linux the look at the focus asks the
  accessibility bus 32 questions at a time and takes about a quarter as long, so a page Firefox has
  just opened is now cleared too.
- `nkb lint` points at the line that holds the problem. A character written out instead of escaped,
  a `breaks` too short and a field kind outside the list are reported on the line of `value`,
  `unit`, `breaks` or `fields`, not on the first line of the value. A wrong field kind names the
  pack when it is the pack's, and the sentence lists every kind the format allows. `nkb lint`,
  `packs`, `show`, `emit` and `send` write one error, one value and one character in the singular.
- `nkb lint` refuses a pack whose prose a reader cannot see or cannot get through. A name, a
  description or any other text around the values may not hold a control character, a direction
  mark, an invisible character or a space other than the ordinary one, written out or as an escape
  (E035). A name may run to 120 characters, a description to 300, what a value breaks and what should
  happen to 1000 each, and any other text to 300 (E036). The palette refuses such a pack from a
  folder like any broken pack.
- `nkb lint` warns about a long written-out value (W026) only when the value is one piece repeated,
  which `type = "repeat"` can write instead. A long value with no such piece, such as 1001 opening
  brackets followed by 1001 closing ones, no longer gets advice nobody can follow.
- The palette uses less memory. The About and Shortcuts windows are now made the first time they
  are opened, not when the palette starts, because each window holds a graphics context of its own
  whether it is open or not. On a Windows machine with an AMD graphics card the palette took about
  116 MB in Task Manager and now takes about 76 MB until those windows are opened. Their first
  opening takes about a tenth of a second longer.
- On Windows and macOS a tab in a value is now pressed as the Tab key and a line feed as Enter, as
  on X11 and as a keyboard types them. A value with a line break typed into a text area of Edge or
  Chrome lost the break, `Jan` and `Kowalski` arrived as `JanKowalski` while the send said every
  key was taken, and a tab went into a single-line field as a character. In a single-line field a
  line feed may now send the form and a tab may move the focus, which the website's honest limits
  describe.
- A text field that says it is read-only is no longer treated as a field that takes typing. On
  Windows the clearing keys no longer go to it, and on macOS the value is no longer refused there.
  The value is typed without clearing first, as for any focus that is not confirmed as a field,
  which is what Linux already did. Sending a value into a read-only field to check that it stays
  unchanged now works the same on every system.

### Fixed

- On Linux with X11 the value window no longer closes by itself when its shortcut is held down a
  moment. It opened while the keys were still down and closed as they came up, and the letters
  typed next went into the application under test.
- A field on a web page shown inside an application is now cleared before the value is typed, in
  applications built on WebView2 on Windows and on WebKitGTK on Linux. Before, `nkb send --clear`
  and the palette said the system did not report the focus as a text field and typed the value after
  the old text. In an application built on WebView2 a button, a link or the page itself with the
  focus now refuses the value, as in a browser. Before, the value went to it, and a space in the
  value pressed the button.
- On Windows the title bar of the palette's windows is now dark, like the windows. On Windows 11 it
  could come out white over a dark window. Under high contrast the system draws it in the colours of
  the contrast theme. On a Mac the windows ask for a dark title bar too.
- **Go back one value and type it** no longer moves the counter two values back when nothing could
  take the value, for example when no field had the focus. The counter now stays where it was, as it
  does for the next value.
- On Windows a value typed into an application that stops responding is no longer counted one
  character short. The system had already taken the next key, and the application typed it once it
  responded again, while `nkb send` and the palette said that nothing of the value, or only the
  characters before it, reached the field. They now say how much arrived at least and that more may
  still arrive, so check the field before the next test.
- On a Wayland desktop, pressing the palette's shortcut again while it clears a field no longer
  sends the application a shortcut nobody pressed. The clearing holds Shift for a moment, and a
  shortcut pressed then reached the application with Shift added, such as Ctrl+Alt+Shift+N, while
  the palette never heard of it. The palette now takes that press and says it came while the
  previous value was still going out, as it does for any press during a send.
- On a Wayland desktop a clearing key no longer stays down in the application when the palette's
  shortcut is pressed while a field is being cleared. The application kept Home down and repeated it
  until another key came. The palette now also keeps the words of the send that was interrupted and
  adds that the second press was dropped.
- On X11 a value no longer gets one of its characters typed once more at the start of the field. A
  send taps a spare key once before it begins, and an application that read that tap late, such as a
  Firefox just started, typed it as the first character of the value the keyboard layout has no key
  for. The tap now goes to a key the send never rewrites, so it types nothing.
- On Windows a value typed into a WPF application no longer loses characters. While `nkb send` and
  the palette followed the pace of a WPF window, the application dropped some of the keys, most
  often a few of a long value, and the send still said it took every keystroke. A WPF window now
  gets the keys at the pace the system takes them, every character arrives, and the send says that
  it could not follow the application, so check the field.
- `nkb` and `nkb-gui` no longer stop with a crash when an argument is not valid text, such as a file
  name on Linux that is not UTF-8. `nkb` says so and exits with 2.
- `nkb packs` and `nkb show` print the name, the description and the sentences of a pack escaped, and
  the windows show them escaped and cut to a readable length. A line break, a terminal escape
  sequence or a direction mark in a pack can no longer forge a line, recolour the terminal or reorder
  a row, which matters now that packs come from folders.
- A value no longer goes to a window that comes to the front after the shortcut or after the
  countdown of `nkb send`. The window is read once, when the send begins, and the clearing keys and
  the value go to it or nowhere. Before, a send waiting for a held modifier key took whatever window
  was in front once the key came up. Now it stops before its first key and says that another window
  came to the front. On Wayland, which does not name the window, nothing changes.
- On Windows a modifier key pressed while a value is being typed no longer changes what the value
  does. Under Alt the characters became menu commands of the application under test, under Ctrl a
  browser dropped them while the send said they were typed, and Ctrl during the clearing keys
  emptied the whole document. Now Alt stops the send and says so, and Ctrl or Win holds the next key
  until it comes up, for up to two seconds. Shift holds only a clearing key, because a character
  arrives unchanged under it.
- Closing the palette while a long value is still being typed now stops the value before its next
  key, and the program ends at once. Until now the window went away and the keys went on, for as
  long as the value took, into whatever window had the focus. On a Wayland desktop that is still
  asking the person to allow the keys, closing the palette now also closes that window.
- `nkb lint` and `nkb fmt` read and write only the file they are given. A name that does not end
  in `.toml` was read as another file: `nkb fmt notes.txt` formatted and rewrote `notes.toml`
  beside it. Such a name is now a usage error, exit code 2, on every system, `.TOML` included.
- A pack file larger than 4 MiB is no longer read into memory whole. `nkb lint`, `nkb fmt` and
  `nkb packs` say that the file is too large, and the commands that read it end with exit code 5.
- `nkb lint --json` now ends with exit code 5 for a file it could not read, as the text output
  always did. It ended with 3, the code for a file that is not there.
- What `nkb lint` and `nkb fmt` print from a pack file, its name, the keys and identifiers a
  problem names and the parser's message, now shows control characters and invisible ones as
  escapes such as `\u202E`. A file name or a key could otherwise change the colours of the
  terminal or the order of the line it was printed on.
- On Linux and macOS `nkb fmt` no longer rewrites a read-only pack file. It refuses it with exit
  code 5, as it always did on Windows. A file it does rewrite keeps its permission bits, where
  until now it came out with the defaults of a new file.
- `nkb fmt` on a pack file that is a symbolic link now formats the file the link points to and
  leaves the link in place. Until now it replaced the link with a plain file and left the real one
  unformatted.
- `nkb fmt` no longer removes a file named `<pack>.toml.nkb-new` that it finds beside the pack.
  It writes under a name of its own now, as saving the settings already did.
- Two palettes that save their settings at the same moment, for example when both are closed, no
  longer write over each other's change. A save waits up to a second for the other one, using a
  new empty file `settings.lock` beside the settings file, and then saves anyway. On Linux and
  macOS a new settings file is now readable by its owner only.
- When the part of the palette that holds its shortcuts stops on a fault in the tool, the palette
  now says so with the fault's own words, and `nkb-gui` ends with a failure exit code once it is
  closed. Until now the palette stayed on the screen looking ready while no shortcut did anything,
  and the program ended with 0. A system that refuses to start that part is reported the way a
  window that cannot open is.
- The trial box of the welcome window no longer slows down as a long value arrives in it. It
  counted the whole text again after every key, so the work for a value grew with the square of
  its length. It now adds each key to the counts it already holds, and shows the two ends of a
  long text without reading the middle.
- On X11 an X server that stops answering no longer keeps `nkb send` or the palette waiting for
  ever. Each question to the server now waits at most two seconds, so a send ends and says the
  system did not deliver the keys, and a command started while the server is stopped refuses as
  when there is no local server. A ping left unanswered is no longer blamed on the application
  when the server itself has stopped.
- On X11 two sends on one display no longer spoil each other. A send waits up to two seconds for
  another one to end, and then says that another send is typing there and types nothing. A spare
  key a send rewrote is given back only while it still carries what the send wrote, so a key
  another program changed meanwhile is left alone. A send that was killed, or that ended while the
  server was stopped, no longer leaves keys rewritten until the server restarts, because the next
  send gives them back. Without `XDG_RUNTIME_DIR`, sends work as before.
- On X11 a send that stops while the application has not read its keys yet no longer says that
  nothing reached the field. Those keys arrive whenever the application reads them, so pressing
  the shortcut again put the value in twice. Now the palette, `nkb send` and the report block say
  how much arrived for certain and that more may still arrive. Escape now stops a send to an
  application that does not answer within a second, where it waited up to five, and closing the
  palette stops it at once.
- On a Wayland desktop a value is no longer handed to nobody. When the keyboard focus is on the
  desktop or in a window that takes no typed text, nothing is sent, the counter stays, and the
  palette and `nkb send` say that no field had the focus. When another application comes to the
  front while a long value is going in, the value stops before its next piece instead of going on
  into that application. Escape and closing the palette now also stop a send that is still waiting
  for the field to take the focus.
- On Linux a value with the character U+0000 no longer gets a sentence about the clipboard when it
  is typed. The palette now says that the system cannot type that character.
- On X11 a modifier key pressed while a value is being typed no longer changes the value. Under
  Ctrl the rest became shortcuts of the application, under Shift and Caps Lock capitals, and after
  a layout switch another script, while the send said every key was typed. Now Alt, Caps Lock and a
  layout switch stop the send and say so. Ctrl and Super hold the next part until they come up, for
  up to two seconds, and Shift and AltGr do the same for a part typed with keys of the layout.
- On X11 a modifier left locked, such as Alt locked by sticky keys, no longer swallows a value. A
  GTK field got nothing of it while `nkb send` said it was sent. Ctrl, Alt or Super latched or
  locked now refuse the send by name, as a held key does.
- On Linux an application in front that has stopped answering is no longer judged by the window of
  another program. While it said nothing, any other window that showed a focus decided for it: a
  field was refused as if it were a button, or the clearing keys were pressed into it as if it were
  confirmed as a field. Now its focus counts as not confirmed, the value goes in without clearing,
  and the send says that the application stopped taking keys.
- The report block now carries the warnings the palette gives about a value that went in. When
  only the system confirmed the keys, when the value was handed to the input method of a Wayland
  desktop, or when the text substitutions of macOS may have changed it, the block has a `Delivery:`
  line that says so. Before, it described such a value as typed whole, so a ticket said less than
  the palette did.
- On macOS a value no longer goes on into another window of the same program. A click on a second
  TextEdit document in the middle of a long value, or between clearing the field and typing, now
  stops the send and says that another window came to the front. Up to 64 characters can still
  reach the new window before the send notices.
- On macOS a send now waits while Command, Control or Option is held in the middle of it, for up to
  two seconds, and for Shift before a clearing key, and stops if the key stays down longer. The
  system shows such a key to the tool only some time after it is pressed, so characters typed
  meanwhile still go in under it. Safari, Chrome, Firefox and TextEdit type them as they are. An
  application that keeps its own account of the modifier keys, such as one built on winit, can take
  them as its shortcuts.
- On macOS Escape and closing the palette stop a send within a tenth of a second also while the
  application under test is behind. Before, they waited up to five seconds for it to answer. The
  palette also no longer risks crashing when Escape is pressed just as a value finishes.

## [0.3.0] - 2026-10-25

This release brings typing into other windows to macOS and Linux. The Linux routes were measured on
Ubuntu 26.04 only, on GNOME 50 for Wayland and with openbox and xfwm4 for X11, so another desktop may
behave differently. The Linux programs are still not signed.

### Added

- On Linux, `nkb send` types into programs running under an X11 session. A character the keyboard
  layout has is pressed as its own key, so a page sees the key events of a person's keyboard. Any
  other character goes through a spare key, rewritten for the moment. A program that reads keys
  through an input method, such as xterm with IBus, can lose the end of a long run of those.
  `--clear` clears the line first with Home, Shift+End and Delete. Nothing is sent for a remote
  display, or while Caps Lock is on or a modifier is held.
- On Linux, `nkb send` types into a Wayland session by handing the text to the desktop's input
  method, IBus, so every character arrives, those the keyboard layout lacks included. The command
  says the value was handed over and never that it is in the field, because the desktop does not say
  whether a field had the focus. A long value goes in pieces, 100000 characters in about 2.5
  seconds, and `Escape` stops it. Nothing is sent without an IBus daemon on a local socket.
- On a Wayland session `nkb send --clear` clears the line with Home, Shift+End and Delete, pressed
  through the desktop's remote-desktop portal. The first time, the desktop asks in a window of its
  own whether keys may be pressed, and `nkb send` says it is waiting, for up to five minutes. The
  permission is kept, so the next clearing asks nothing unless the desktop has forgotten it. Nothing
  is pressed while a modifier key is held, because Ctrl held would clear the whole document.
- On Linux both programs ask the accessibility bus what kind of control has the keyboard, and only
  its kind, never a name or text. A control that takes no text, such as a button, is refused as on
  Windows. A line is cleared only when the control is confirmed to be a text field. An application
  that shows the bus nothing is typed into as before, without clearing the line first, and the
  sentence says why.
- The palette runs under an X11 session. Its shortcuts, `Ctrl+Alt` with a letter, work while another
  program is in front, and a click on the palette leaves the keyboard where it was. Values go in the
  way `nkb send` puts them in. A layout that switches on the same two keys as a shortcut, as
  `Ctrl+Alt` rarely does, takes that shortcut from the palette, and the palette says it could not
  register it. Remembering the window's place and recording a new shortcut come later.
- The palette opens in a Wayland session as a window without a frame of the system's, run through
  XWayland, so that a click on it does not take the keyboard from the field under test. Its header
  moves it and a cross at the end closes it. It types the way `nkb send` does there. While the
  desktop asks whether keys may be pressed, it steps behind the window that asks and says it waits.
- On a Wayland session the palette asks the desktop for its shortcuts through the global shortcuts
  portal, and the desktop decides which keys they are. The palette names the keys the desktop gave
  and says so when it gave none. Where the desktop wants an entry for the program, a button writes
  one small file for it and another takes it away. Nothing is written without a click. The shortcuts
  window shows the keys and cannot change them.
- On macOS the palette and `nkb send` now say when the system's text substitutions could have changed
  a value that went in: a capital letter at the start of a sentence, a period after two spaces, and
  a straight quote made curly in a rich text document. The field can then hold something other than
  the value shown, and nothing in the field says so. The note appears only when a substitution that
  is switched on could act on that very value, and names where to switch it off.
- The palette runs on macOS. Its shortcuts, Option and Command with a letter, work while another
  application is in front, and the palette does not take the keyboard from it: a click on it gives
  the keyboard straight back. Values go in with the same care as `nkb send`, and `Escape` stops a
  long one. The window that finds a value opens on Option+Command+F, because Option+Command+Space
  is the Finder's. Without the Accessibility permission for the palette's own app the values go to
  the clipboard.
- On macOS a shortcut made of `Option`, with or without `Shift`, and neither `Command` nor `Control`
  is refused when a keyboard layout of the Mac types a character on that key. Taken globally it would
  take that character from every application, the field under test included: `Option+A` types
  `U+0105` on the Polish layout and `U+00E5` on the U.S. one. The palette says which character and
  keeps the default shortcut. This is the rule `AltGr` has on Windows, and the default shortcuts,
  which hold `Command` and `Option`, are not touched by it.
- On macOS the shortcuts window records a shortcut: choose an action, press Enter, then press the
  combination. The window reads which key and which modifiers were pressed from the key events it is
  given itself, and never asks the system what is held down in other applications. Three
  combinations belong to the application menu and cannot be recorded there: Command+Q, Command+H and
  Option+Command+H. The sentences about a shortcut without a modifier name the keys of a Mac,
  Control, Option and Command, instead of Ctrl, Alt and Win.
- On macOS the palette remembers where it stood, separately for each layout of screens, and opens
  there the next time. The place is kept when the window is closed with its close button. It is
  not kept when the palette is quit with Command+Q. A place that lies off every screen of the layout,
  after a display was unplugged, is not used, and the palette says so.
- On macOS a second palette of the same user starts without shortcuts and says why, with the sentence
  the palette already uses when every shortcut is taken. Until now both palettes heard every shortcut,
  because macOS does not refuse a shortcut that another program holds, and each typed its own value
  into the same field. The first palette keeps the shortcuts. When it ends, however it ends, the
  second takes them as soon as its shortcuts window is closed. The palette keeps a small empty file,
  `shortcuts.lock`, beside its settings file for this.
- `nkb send` types into the focused field on macOS with the same care as on Windows. It waits until
  the keys are let go, watches the window in front, stops at `Escape` and goes at the pace of the
  application. `--clear` clears the line first. macOS lets it type only when the app it runs from,
  for a command in a terminal that is the terminal, has the Accessibility permission. Without it
  `nkb send` says what to turn on, sends nothing and exits with code 4.
- A value can name a date worked out on the day it is typed: `type = "next-date"`, with a `month`, a
  `week` from `first` to `fourth` or `last`, a `weekday` and an optional `time`. It inserts the next
  such day, at least two days ahead in UTC so that it lies ahead in every time zone, written like
  `2027-03-28 02:30`. The palette and its Copy buttons, `nkb send`, `nkb emit` and the report block
  all use the date of the day the value goes out, and `nkb show` and the website show the rule.
- The palette says which half of a pair the next value is, with `pair 1 of 2` or `pair 2 of 2` beside
  its name. The window that finds a value says the same beside each half, and typing the name of a
  pair finds both of its values. `nkb show` prints what a correct application does with a pair as
  well as what it breaks, and a pack's page on the website lists its pairs, each linked with the two
  values it joins.

### Changed

- The pack format gained the value type `next-date`, its four fields `month`, `week`, `weekday` and
  `time`, and rule E018, which refuses a rule that names no day. A pack written for 0.2.0 reads
  exactly as before. A translation may not carry the four new fields, because they decide what is
  typed (E050).
- `nkb lint` warns (W043) when the second half of a pair is not the value written right after its
  first half, because the press after the first half then types another value. It now checks 41 of
  its 47 rules.
- `time-zones` 2.0: the hour the spring clock change skips and the hour the autumn one repeats are now
  the next ones rather than dates of 2027, so the pack no longer goes stale.

### Fixed

- On macOS a window that shows the system nothing inside it, such as Chrome or an application built
  on Electron before accessibility is on in it, is no longer taken for an unknown focus. When the line
  was not cleared first, the sentence now says why. Typing a value turns accessibility on there until
  the application is restarted, so the next send clears the line. That also makes those pages heavier
  until the restart, which matters when you measure performance.
- The windows the palette opens - Find a value, Shortcuts and About - came back minimized after being
  minimized once, with the keyboard in them and nothing on the screen, and one could stay in the
  taskbar where no key and not even its close button closed it. Minimizing one now closes it like
  leaving it for another window, every opening shows it, and its title bar keeps only the close
  button.
- On macOS the palette is now on the screen while the application in front is in full screen. It
  stayed in the space it was made in, so the shortcut worked and the value arrived while the palette
  was out of sight. It now stands in every space, and says so in a sentence if the system would
  not let it.

## [0.2.0] - 2026-10-14

The first public release. The project is in early development, and the pack format is not frozen yet:
a later release may still change it, and its notes will say how.

### Added

- `nkb`, the command line tool, for Windows, macOS and Linux. It checks a pack file against the format
  rules, puts it in canonical shape, writes the skeleton of a new one, lists the packs it can read and
  prints their values for a script. On Windows it also types a value into the field that has the
  keyboard.
- `nkb-gui`, the palette. On Windows one shortcut types the next value of a pack into whatever window
  has the keyboard, without taking the focus from it. Values can go through the clipboard instead, and
  one more shortcut copies a report block for the last value. On macOS and Linux the palette puts
  values on the clipboard.
- Eighteen built-in packs with 207 values: whitespace, Unicode text, length bombs, magic values,
  extreme numbers, impossible dates, export breakers, Polish locale data, file names and paths,
  look-alike pairs, complex emoji, encoding and mojibake, text pasted from a document, e-mail addresses
  and URLs, names, time zones, money and separators, and pseudolocalisation.
- Archives for Windows, macOS and Linux. Each carries the licence notices of everything compiled into
  the program, and a bill of materials in SPDX describes all of them.
- A Windows installer, `nkb-setup_0.2.0_windows_amd64.msi`, with both programs for every account on
  the machine: the palette in the Start menu and `nkb` on the system `PATH`. A newer version replaces
  an older one without closing anything that runs.
- Signed downloads. The Windows programs and the installer carry an Authenticode signature with a
  timestamp, the macOS bundles are signed and notarised by Apple, and the release carries signed
  statements of how it was built and of what each archive holds, which `gh attestation verify` checks.
  The README shows the commands.

[Unreleased]: https://github.com/donislawdev/Naughty-Keyboard/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/donislawdev/Naughty-Keyboard/releases/tag/v0.7.0
[0.6.0]: https://github.com/donislawdev/Naughty-Keyboard/releases/tag/v0.6.0
[0.4.0]: https://github.com/donislawdev/Naughty-Keyboard/releases/tag/v0.4.0
[0.3.0]: https://github.com/donislawdev/Naughty-Keyboard/releases/tag/v0.3.0
[0.2.0]: https://github.com/donislawdev/Naughty-Keyboard/releases/tag/v0.2.0
