---
title: Zwei Texte vergleichen
url: /de/werkzeuge/texte-vergleichen/
seoTitle: Texte vergleichen online - versteckte Unterschiede finden
description: "Zwei Texte sehen gleich aus und sind es nicht? Füge beide ein und sieh jedes abweichende Zeichen: ähnliche Buchstaben, versteckte Leerzeichen, Akzente."
lead: Für zwei Texte, die gleich aussehen und doch als verschieden gelten. Füge beide ein und sieh, ob sie gleich sind und welche Zeichen abweichen, jedes mit seinem Namen.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Wann hilft das?

Wenn deine Augen „gleich“ sagen und ein Programm „nein“: ein Login, der bei einem richtig getippten Namen scheitert, eine Suche, die ein Wort nicht findet, das direkt vor dir steht, zwei Tabellenzeilen, die nicht zusammenpassen, eine Prüfung, die denselben Namen zweimal zulässt. Ein gewöhnlicher Vergleich markiert die Zeile. Dieser sagt, welches Zeichen es ist, auch wenn man es nicht sehen kann.

## Warum sind zwei gleich aussehende Texte nicht gleich?

Es gibt fünf übliche Gründe, und das Werkzeug sagt, welcher es ist:

- **Ein Akzent, auf zwei Arten geschrieben.** `é` kann ein einziges Zeichen sein oder ein `e` mit einem eigenständigen Akzent dahinter. macOS speichert Dateinamen auf die zweite Art, die meisten Tastaturen tippen die erste.
- **Ein unsichtbares Zeichen**, etwa ein Leerzeichen ohne Breite oder ein geschütztes Leerzeichen, das mit einem kopierten Text mitgekommen ist. Das Werkzeug [Unsichtbare Zeichen finden](/tools/hidden-characters/) zeigt sie in einem einzelnen Text und entfernt sie.
- **Ein Leerzeichen oder Zeilenende am Anfang oder am Ende**, das eine kopierte Zelle oder Zeile oft mitbringt.
- **Ein gleich aussehender Buchstabe aus einem anderen Alphabet.** Der kyrillische Buchstabe `U+0430` sieht aus wie das lateinische `a`. So entstehen gefälschte Bankadressen.
- **Eine andere Form desselben Zeichens**: ein breites `Ａ` von einer japanischen Tastatur oder `ﬁ` als ein einziges Zeichen, kopiert aus einer PDF.

## Unterscheidet der Vergleich Groß- und Kleinbuchstaben?

Ja. Jedes Zeichen zählt. `Anna` und `anna` sind also verschieden, und das Werkzeug zeigt die beiden Buchstaben.

## Wie lang dürfen die Texte sein?

Jeweils bis zu 200.000 Zeichen. Haben die beiden kaum etwas gemeinsam, gibt es keine sinnvolle Liste der Unterschiede. Das Werkzeug sagt das dann, statt eine zu zeigen.

## Geht das auch auf der Kommandozeile?

Ja. `nkb tool compare` gibt dieselbe Antwort für zwei Dateien, und sein Exit-Code sagt, ob es einen Unterschied gibt, sodass ein Skript ihn abfragen kann. Siehe [nkb tool compare](/docs/cli/tool/compare/). Wie dein eigenes System mit solchen Paaren umgeht, testest du mit dem Paket [look-alike-pairs](/packs/look-alike-pairs/).
