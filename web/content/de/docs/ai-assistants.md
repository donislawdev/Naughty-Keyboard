---
title: MCP-Server mit Testdaten für KI-Assistenten
url: /de/mcp-server/
linkTitle: KI-Assistenten (MCP)
seoTitle: MCP-Server mit Testdaten für Claude Code, Codex und VS Code
description: Lass Claude Code, VS Code, Codex oder einen anderen KI-Assistenten Testwerte aus Naughty Keyboard nehmen, an denen Formulare scheitern, wenn er Tests schreibt.
lead: Lass den KI-Assistenten, der deine Tests schreibt, seine Werte aus Naughty Keyboard nehmen. Zu jedem bekommt er, was der Wert kaputt macht und was eine korrekte Anwendung tut.
source: "91a3ee53c583"
---

## Was bekommt der Assistent?

Bitte ihn um Tests für ein Formularfeld, und er kann die Werte aus den Paketen nehmen, statt sich welche auszudenken. Zu jedem Wert erfährt er, was er meistens kaputt macht und was eine korrekte Anwendung damit tut. Der Test kann also mehr prüfen als nur, dass nichts abgestürzt ist. Ein Zeichen, das niemand sieht, kommt als Escape an, zum Beispiel `\u200b`, und geht auf dem Weg in deinen Code nicht verloren.

Die Verbindung läuft über das Model Context Protocol, kurz MCP, das die meisten Assistenten-Apps beherrschen. Die App startet `nkb mcp` auf deinem Computer, wenn sie es braucht, und beendet es danach.

## Wie richte ich ihn ein?

Du brauchst eine Version von Naughty Keyboard, die neuer ist als 0.7.0.

1. Lade `nkb`, das Kommandozeilenprogramm, von der [Downloadseite](/download/) und lege es dort ab, wo es bleiben kann, denn die App merkt sich den Ort.
2. Starte `nkb mcp allow`. Vorher bekommen Assistenten nichts, und einmal genügt für alle Apps. Der Schalter für KI-Assistenten in den Einstellungen der Palette tut dasselbe.
3. Starte `nkb mcp config`, um die bekannten Apps zu sehen, und dann noch einmal mit dem Namen deiner App:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Tu, was in der ersten Zeile steht. Bei den meisten Apps bekommst du einen Textabschnitt und den Namen der Einstellungsdatei, in die er gehört. `nkb` selbst ändert keine Einstellungen.

Es kennt Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code und Qwen Code. Für jede andere App, die MCP-Server auf deinem Computer startet, nennt `nkb mcp config other` den Befehl und sein Argument.

## Worum kann ich bitten?

Schreib wie an einen Menschen. Ein paar Beispiele:

- „Schreib Tests für das E-Mail-Feld im Registrierungsformular. Nimm die Werte aus Naughty Keyboard.“
- „Der Kommentar darf bis zu 255 Zeichen haben. Was soll ich eintippen?“
- „Diese zwei Namen sehen gleich aus, und der Vergleich schlägt fehl. Warum?“
- „Ist in diesem Text etwas versteckt?“

Der Assistent wählt dann eines von sieben Werkzeugen. Ihre Namen siehst du, wenn die App fragt, ob er eines benutzen darf:

| Werkzeug | Was es beantwortet |
|---|---|
| `list_packs` | Welche Pakete es gibt, wofür jedes ist und zu welchen Feldern es passt |
| `get_values` | Die Werte für eine Art von Feld, zum Beispiel `email` oder `date`, oder die eines Pakets |
| `find_values` | Die Werte zu bestimmten englischen Suchwörtern, zum Beispiel „leap year“ |
| `boundary_values` | Die Werte knapp innerhalb, genau an und knapp außerhalb einer Grenze: einer Länge, eines Zahlenbereichs oder eines Zeitraums |
| `inspect_text` | Was in einem Text steckt, auch die Zeichen, die niemand sieht |
| `compare_texts` | Warum zwei gleich aussehende Texte nicht gleich sind |
| `check_pack` | Ob ein Paket, das du schreibst, die Regeln einhält, so wie es [`nkb lint`](/docs/cli/lint/) sagt |

Dazu kommen drei vorbereitete Gespräche in Apps, die sie auflisten: `test_a_field`, `write_field_tests` und `why_not_equal`. Jedes fragt dich nach dem, was es braucht, etwa nach dem Feld und seinem Limit.

Lies, was der Assistent geschrieben hat, bevor du es übernimmst. Ein Modell kann einen Wert unterwegs immer noch verändern. Das Werkzeug [Unsichtbare Zeichen finden](/tools/hidden-characters/) zeigt, was wirklich in einer Zeile seines Codes steht.

Dasselbe kann mit einem Text passieren, den du ihm gibst. Wenn ein Modell kopiert, was du eingefügt hast, macht es aus einem ungewöhnlichen Leerzeichen leicht ein normales und sagt dann, zwei Texte seien gleich, obwohl deine es nicht sind. Sicher ist es, wenn du [sie selbst vergleichst](/tools/compare-two-texts/): Diese Seite nimmt beide so, wie sie sind.

## Was sieht der Server, und wohin geht es?

- **Er ist aus, bis du ihn erlaubst.** `nkb mcp deny` schaltet ihn wieder aus, auch für eine App, die schon läuft.
- **Er läuft auf deinem Computer** und öffnet keine Netzwerkverbindung. Er schreibt keine Datei und öffnet keine, die der Assistent nennt.
- **Er tippt nie in ein Fenster und rührt die Zwischenablage nicht an.** Der Befehl, der tippt, [`nkb send`](/docs/cli/send/), gehört nicht zu den Werkzeugen. Kein Text, den der Assistent irgendwo liest, kann ihn also dazu bringen, für dich zu tippen.
- **Der Assistent bekommt nur die mitgelieferten Pakete.** Deine eigenen und die deines Teams bleiben bei dir.
- **Was du einem Assistenten schreibst, geht an seinen Anbieter**, auch ein Text, den er hier untersuchen oder vergleichen soll. Daran ändert Naughty Keyboard nichts.

Die App führt meistens ein Protokoll ihrer Server. Dort schreibt `nkb` für jede Benutzung eines Werkzeugs eine Zeile: welches es war und ob es geantwortet hat. Der Text, den es ansehen sollte, steht nie darin.

## Was ist mit Werten, die wie Angriffe aussehen?

Einige Pakete enthalten die klassischen Prüfungen auf fehlendes Escaping, in der Palette mit `offensive` markiert. Der Assistent bekommt sie mit derselben Markierung und dem Hinweis, sie nur auf Systemen zu verwenden, die dir gehören oder die du testen darfst. Das gilt auch für dich.
