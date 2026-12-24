---
title: nkb mcp
command: mcp
layout: command
seoTitle: nkb mcp - test values for an AI assistant app
description: nkb mcp lets an AI assistant app take test values from Naughty Keyboard over standard input and output, and nkb mcp config prints how to add it.
lead: "Offer the packs and the text tools to an AI assistant app, which starts this command itself."
---

## When do I run it?

You run `nkb mcp config`, once, to see what to add to your app. The app runs `nkb mcp` from then on. If you start it in a terminal yourself, it says so and ends, because there is nothing to type there.

It is in versions newer than 0.7.0. If `nkb --help` lists `mcp`, you have it.

```console
$ nkb mcp config codex
Add this text at the end of the file .codex/config.toml in your home folder. Then start a new session of Codex.

[mcp_servers.naughty-keyboard]
command = "/usr/local/bin/nkb"
args = ["mcp"]
```

The text to add goes to standard output and the sentence about it to standard error.

What the assistant can then do, and what it never gets, is on the page about [AI assistants](/docs/ai-assistants/).
