---
title: AI assistants
seoTitle: Test data for AI assistants - the MCP server in nkb
description: Let Claude Code, VS Code, Codex or another AI assistant take the values that break forms from Naughty Keyboard when it writes your tests.
lead: "Let the assistant that writes your tests take its values from Naughty Keyboard, each with what it breaks and what a correct application does."
---

## What does the assistant get?

Ask it for tests of a form field, and it can take the values from the packs instead of making them up. Each one comes with what it usually breaks and what a correct application does with it, so the test can check more than that nothing crashed. A character nobody can see arrives as an escape, such as `\u200b`, so it is not lost on its way into your code.

The connection is the Model Context Protocol, MCP, which most assistant apps speak. The app starts `nkb mcp` on your computer when it needs it and stops it when it is done.

## How do I add it?

You need a version of Naughty Keyboard newer than 0.7.0.

1. [Download](/download/) `nkb`, the command line program, and put it where it can stay, because the app remembers where it is.
2. Run `nkb mcp allow`. Assistants get nothing until you do, and once is enough for every app. The switch for AI assistants in the palette's settings does the same.
3. Run `nkb mcp config` to see the apps it knows, and again with the name of yours:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Do what the first line says. For most apps the answer is a piece of text and the name of the settings file it goes into. `nkb` changes no settings itself.

It knows Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code and Qwen Code. For any other app that starts MCP servers on your computer, `nkb mcp config other` gives the command and its argument.

## What can I ask for?

Write as you would to a person. Some examples:

- "Write tests for the e-mail field of the sign-up form. Take the values from Naughty Keyboard."
- "The comment takes up to 255 characters. What should I type into it?"
- "These two names look the same and the comparison fails. Why?"
- "Is there anything hidden in this text?"

The assistant then picks one of seven tools. You see their names when the app asks whether it may use one:

| Tool | What it answers |
|---|---|
| `list_packs` | Which packs there are, what each is for and which kinds of field it suits |
| `get_values` | The values for a kind of field, such as `email` or `date`, or those of one pack |
| `find_values` | The values some words find, such as "leap year" |
| `boundary_values` | The values just inside, at and just outside a limit: a length, a range of numbers or a range of dates |
| `inspect_text` | What is in a text, with the characters nobody sees |
| `compare_texts` | Why two texts that look the same are not equal |
| `check_pack` | Whether a pack you are writing follows the rules, as [`nkb lint`](/docs/cli/lint/) says |

There are also three conversations ready to start, in apps that list them: `test_a_field`, `write_field_tests` and `why_not_equal`. Each asks you for what it needs, such as the field and its limit.

Read what the assistant wrote before you keep it. A model can still change a value on the way. The [invisible character detector](/tools/hidden-characters/) shows what is really in a line of its code.

The same can happen to a text you give it. When a model copies what you pasted, it easily turns an unusual space into an ordinary one, and then it says that two texts are equal when yours are not. To be sure, [compare them yourself](/tools/compare-two-texts/): that page takes both as they are.

## What does it see, and where does it go?

- **It is off until you allow it.** `nkb mcp deny` turns it off again, also for an app that is already running.
- **It runs on your computer** and opens no network connection. It writes no file and opens no file the assistant names.
- **It never types into a window and never touches the clipboard.** The command that types, [`nkb send`](/docs/cli/send/), is not among the tools, so no text the assistant reads somewhere can make it type for you.
- **The assistant gets the built-in packs only.** Your own packs and the packs of your team stay with you.
- **What you say to an assistant goes to its provider**, and so does a text you ask it to inspect or compare here. Naughty Keyboard changes nothing about that.

The app usually keeps a log of its servers. There `nkb` writes one line each time the assistant uses a tool: which one, and whether it answered. A text you had it look at is never in it.

## What about values that look like attacks?

Some packs hold the classic checks for escaping, marked `offensive` in the palette. The assistant gets them with the same mark, and is told to use them only on systems you own or are allowed to test. That holds for you too.
