---
title: nkb mcp
command: mcp
layout: command
seoTitle: nkb mcp - wartości testowe dla asystenta AI
description: Dzięki nkb mcp aplikacja z asystentem AI bierze wartości testowe z Naughty Keyboard przez standardowe wejście i wyjście. nkb mcp config mówi, jak ją dodać.
lead: "Udostępnia paczki i narzędzia tekstu aplikacji z asystentem AI, która sama uruchamia to polecenie."
---

## Kiedy je uruchamiam?

Ty uruchamiasz dwa polecenia, każde raz: `nkb mcp allow`, bo bez Twojej zgody asystenci nie dostaną niczego, i `nkb mcp config`, żeby zobaczyć, co dodać do swojej aplikacji. Od tej pory `nkb mcp` uruchamia już aplikacja. Uruchomione ręcznie w terminalu polecenie powie o tym i zakończy pracę, bo nie ma tam czego wpisywać.

Jest w wersjach nowszych niż 0.7.0. Jeśli `nkb --help` wymienia `mcp`, masz je.

```console
$ nkb mcp config codex
Add this text at the end of the file .codex/config.toml in your home folder. Then start a new session of Codex.

[mcp_servers.naughty-keyboard]
command = "/usr/local/bin/nkb"
args = ["mcp"]
```

Tekst do dodania idzie na standardowe wyjście, a zdanie o nim na standardowe wyjście błędów.

## Jak to wyłączyć?

`nkb mcp deny` odcina wszystkich asystentów, także w aplikacji, która już działa: od następnego pytania nie dostanie ona niczego. `nkb mcp status` mówi, jak jest teraz. Przełącznik asystentów AI w ustawieniach palety zmienia to samo ustawienie, w tym samym pliku.

```console
$ nkb mcp status
AI assistants: not allowed
Run 'nkb mcp allow' to let them use the built-in packs.
```

Co asystent może potem zrobić i czego nigdy nie dostaje, opisuje strona [Asystenci AI](/docs/ai-assistants/).
