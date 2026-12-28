---
title: Zeichenzähler
url: /de/werkzeuge/zeichenzaehler/
seoTitle: Zeichen zählen online - mit und ohne Leerzeichen, Wörter
description: Zähle die Zeichen eines Textes mit und ohne Leerzeichen, dazu Wörter, Zeilen und Bytes, und sieh, ob er in ein Limit passt. Im Browser, nichts wird gesendet.
lead: Tippe einen Text oder füge ihn ein und sieh, wie viele Zeichen, Wörter und Zeilen er hat. Mit einem Limit siehst du auch, ob er hineinpasst, wenn ein Browser, eine Datenbank oder ein Mensch zählt.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Was zählt welche Zahl?

- **Zeichen** sind das, was du als eines siehst: ein Buchstabe, eine Ziffer, ein Leerzeichen, ein Zeilenende. Ein Emoji aus mehreren Teilen ist eines, ein Buchstabe mit seinem Akzent auch.
- **Ohne Leerzeichen** lässt Leerzeichen, Tabulatoren und Zeilenenden weg.
- **Wörter** sind die Stücke zwischen den Leerzeichen. „E-Mail-Adresse“ ist also ein Wort, und ein allein stehender Strich auch.
- **Zeilen** sind die, die du mit der Eingabetaste machst. Eine lange Zeile, die im Feld umbricht, bleibt eine.

Die Zahlen ändern sich beim Tippen. Ein Text darf bis zu etwa einer Million Zeichen lang sein.

## Warum zeigt ein anderer Zähler eine andere Zahl?

Weil Programme zählen, was sie speichern, und nicht, was du siehst. Ein Zeichen auf dem Bildschirm kann innen aus mehreren bestehen:

| Sieht aus wie ein Zeichen | Codepoints | UTF-16-Einheiten | Bytes |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, ein Buchstabe und ein eigener Akzent | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Und jedes Programm zählt auf eine dieser Arten:

| Gezählt in | Wer so zählt |
|---|---|
| Zeichen, wie ein Mensch sie sieht | alle, die „höchstens 50 Zeichen“ in eine Anforderung schreiben |
| Codepoints | `varchar(n)` in PostgreSQL, `len()` in Python |
| UTF-16-Einheiten | `maxlength` im Browser, `length` in JavaScript und Java, `nvarchar(n)` in SQL Server |
| Bytes | `varchar(n)` in SQL Server, `strlen()` in PHP, `len()` in Go |

Darum kann ein Formular einen Text annehmen, den die Datenbank dahinter dann abschneidet. Eine eigene Falle ist das Zeilenende: Für `maxlength` ist es ein Zeichen, beim Absenden des Formulars sind es zwei.

## Wie zähle ich Zeichen in Excel und Word?

- **In Excel** gibst du in eine leere Zelle **=LÄNGE(A1)** ein und bekommst die Länge des Textes in Zelle A1, mit Leerzeichen. Viele Emojis zählen als zwei, in einer Arbeitsmappe mit [Kompatibilitätsversion 2](https://support.microsoft.com/excel/compatibility-versions) als eines.
- **In Word** klickst du auf die Zahl der Wörter in der Leiste am unteren Fensterrand. Ein kleines Fenster zeigt die Zeichen, mit und ohne Leerzeichen, und die Zeilen.

## Wie teste ich ein Limit in einem Formular?

Diese Seite sagt dir, wie lang ein Text ist. Um zu sehen, wo ein Feld abschneidet, brauchst du das Gegenteil, einen Text mit exakter Länge: einen knapp unter dem Limit, einen genau am Limit und einen darüber. [Erzeuge ihn hier](/character-limit-test-text/), mit denselben vier Zählweisen. Kommt dein Text von einer Webseite oder aus einem Chatbot und wirkt die Zahl zu hoch, dann suche darin nach [unsichtbaren Zeichen](/tools/hidden-characters/).
