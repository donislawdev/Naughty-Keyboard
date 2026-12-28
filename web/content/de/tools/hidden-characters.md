---
title: Unsichtbare Zeichen finden
url: /de/werkzeuge/unsichtbare-zeichen-finden/
seoTitle: Unsichtbare Zeichen im Text finden und entfernen
description: "Text einfügen und unsichtbare Zeichen sehen: Leerzeichen ohne Breite, geschützte Leerzeichen und mehr. Mit Fundstelle, Name und bereinigtem Text zum Kopieren."
lead: "Füge einen Text ein und sieh jedes Zeichen darin, das man sonst nicht sieht: wo es steht, wie es heißt und wie der Text ohne es aussieht."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Was ist ein unsichtbares Zeichen?

Ein Zeichen, das im Text einen Platz einnimmt und auf dem Bildschirm nichts zeigt oder nur eine Lücke. Die meisten davon haben einen Zweck: Eines sagt, wo ein langes Wort umbrechen darf, ein anderes verbindet mehrere Emojis zu einem, ein drittes hält eine Zahl und ihre Einheit in einer Zeile. Zum Problem werden sie, wenn sie mit einem kopierten Text an eine Stelle geraten, die nicht mit ihnen rechnet. Ein Passwort mit einem Leerzeichen ohne Breite am Ende ist ein anderes Passwort. Einen Namen mit einem geschützten Leerzeichen findet die Suche mit einem normalen nicht.

Am häufigsten begegnen dir diese:

| Zeichen | Name | Woher es meistens kommt |
|---|---|---|
| `U+00A0` | geschütztes Leerzeichen | Webseiten, Textverarbeitung, französische Zeichensetzung |
| `U+200B` | Leerzeichen ohne Breite | Webseiten, die ein langes Wort oder eine Adresse umbrechen lassen |
| `U+FEFF` | Byte Order Mark (BOM) | Anfang einer Datei, die ein Windows-Programm gespeichert hat |
| `U+00AD` | weiches Trennzeichen | E-Books und Webseiten mit Silbentrennung |
| `U+202F` | schmales geschütztes Leerzeichen | Zahlen mit Leerzeichen, französische Zeichensetzung, manche Chatbots |
| `U+200E`, `U+200F` | Zeichen für die Schreibrichtung | Text mit Arabisch oder Hebräisch, aus Windows kopierte Daten |
| `U+2800` | leeres Braille-Zeichen | „leere“ Namen in Spielen und Messengern |

## Was ändert der bereinigte Text?

- Ein Zeichen, das sich nur versteckt, wird **entfernt**: ein Leerzeichen ohne Breite, ein weiches Trennzeichen, ein Zeichen für die Schreibrichtung, ein Steuerzeichen.
- Ein besonderes Leerzeichen wird zu einem **normalen Leerzeichen** und ein besonderes Zeilenende zu einem normalen, damit Wörter nicht zusammenlaufen.
- Ein Zeichen, das der Text braucht, **bleibt**. Ein Familien-Emoji besteht aus drei Emojis, die zwei unsichtbare Verbindungszeichen zusammenhalten. Ohne sie zerfällt es in drei Personen. Persisch und Hindi schreiben manche Wörter mit denselben Zeichen.

Normale Leerzeichen, Tabulatoren und Zeilenenden bleiben, wie sie sind, auch am Anfang und am Ende. Beginnt oder endet der Text mit einem Leerzeichen, sagt das Werkzeug es dir.

## Fügt ChatGPT unsichtbare Zeichen in Texte ein?

Manchmal stehen ungewöhnliche Leerzeichen darin. 2025 fiel in langen Antworten einiger ChatGPT-Modelle das schmale geschützte Leerzeichen `U+202F` auf. Füge deinen Text oben ein, dann siehst du, ob er welche enthält.

Sie beweisen nicht, wer den Text geschrieben hat. Dieselben Leerzeichen kommen aus Textverarbeitungen und von Webseiten, und Text von einem Chatbot enthält oft keine. Wer sie entfernt, ändert kein Wort, und an einem Programm, das den Schreibstil beurteilt, kommt der Text dadurch nicht vorbei.

## Können unsichtbare Zeichen eine Nachricht enthalten?

Ja. Unicode hat zu jedem Buchstaben ein sogenanntes Tag-Zeichen, das nichts anzeigt, und eine Reihe von Variantenselektoren hinter einem einzigen Emoji kann einen ganzen Text enthalten. Ein Mensch sieht nichts davon. Ein Programm, das den Text liest, auch ein Chatbot, kann alles lesen. Deshalb werden so Anweisungen in Chatbots und Wörter durch Mailfilter geschmuggelt. Findet das Werkzeug eine Nachricht, zeigt es, was darin steht.

## Was findet es nicht?

- **Buchstaben, die wie andere aussehen**, etwa der kyrillische Buchstabe `U+0430` anstelle des lateinischen `a`. Sie sind sichtbar, also ist nichts versteckt. [Zwei Texte vergleichen](/tools/compare-two-texts/) findet sie.
- **Text, den sein Aussehen versteckt**: weiße Buchstaben auf weißem Grund oder Schriftgröße null. Hier als reiner Text eingefügt, ist er einfach sichtbar.
- **Zeilenenden in Firefox unter Windows und macOS.** Dieser Browser macht aus Windows-Zeilenenden einfache, bevor eine Seite den eingefügten Text sieht.

Ein Text darf bis zu 200.000 Zeichen haben.

## Wie teste ich mein eigenes Formular damit?

Tippe sie hinein und sieh nach, was es behält. Das Paket [whitespace](/packs/whitespace/) enthält diese Zeichen als fertige Werte, jeweils mit dem, was sie kaputt machen. [Unicode-Teststrings](/unicode-test-strings/) deckt den übrigen schwierigen Text ab. Im Terminal sagt `nkb tool inspect` dasselbe über eine Datei: [nkb tool inspect](/docs/cli/tool/inspect/).
