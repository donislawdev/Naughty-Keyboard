---
title: Testfälle für ein Textfeld
url: /de/anleitungen/testfaelle-fuer-ein-textfeld/
seoTitle: Testfälle für ein Textfeld - Beispiele mit echten Werten
description: "Testfälle für ein Eingabefeld, Wert für Wert: leere und unsichtbare Eingaben, Längengrenzen, Unicode, Zahlen, Datumsangaben, Exporte und Dateinamen."
lead: Ein Textfeld testet man mit den Werten, die ihm wirklich begegnen, nicht nur mit dem, für den das Formular gedacht war. Hier sind die Testfälle, jeder mit einem echten Wert und dem, was er meistens kaputt macht.
source: "aa22de773741"
---

## Womit sollte man ein Textfeld testen?

Mit dem, was Nutzer und Daten wirklich hineinbringen, über den Namen hinaus, für den das Formular entworfen wurde: mit gar nichts, mit Leerzeichen, die niemand sieht, mit einem Wert genau am Längenlimit und einem knapp darüber, mit Buchstaben außerhalb von ASCII, mit anders geschriebenen Zahlen und Datumsangaben, mit Wörtern, die ein Parser als etwas anderes liest, und mit Zeichen, die erst im Export Ärger machen. Die Abschnitte unten gehen sie der Reihe nach durch. Jeder Wert stammt aus [dem Katalog](/packs/), mit dem, was er meistens kaputt macht, und führt zu dem, was eine korrekte Anwendung stattdessen tut.

## Was prüfe ich nach jedem Wert?

Jedes Mal dieselben fünf Dinge:

1. **Ist er so gespeichert, wie er getippt wurde?** Öffne den Datensatz noch einmal und vergleiche.
2. **Sind sich Browser und Server einig?** Ein Wert, den das Formular annimmt und der Server ablehnt, oder umgekehrt, gehört zu den häufigsten Funden.
3. **Nennt die Meldung das Problem?** „Ungültige Eingabe“ für einen Wert, der ein Zeichen zu lang ist, ist selbst ein Fehler.
4. **Übersteht er den ganzen Weg?** Suche danach, bearbeite ihn, sieh ihn dir in einer Liste an.
5. **Übersteht er den Export?** Öffne die CSV-Datei oder die Tabelle, die die Anwendung erzeugt.

## Leer, Leerzeichen und unsichtbare Zeichen

Teste die Grenze zwischen leer und ausgefüllt. Ein Feld, das Leerzeichen auf der einen Seite entfernt und auf der anderen nicht, hat am Ende einen Wert, der für die eine Schicht leer und für die nächste ausgefüllt ist.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Ob in einem Text, den du schon hast, so ein Zeichen steckt, zeigt die Seite [Unsichtbare Zeichen finden](/tools/hidden-characters/).

## Länge und Limits

Teste ein Zeichen unter dem Limit, das Limit selbst und eins darüber, danach einen Wert weit darüber. Prüfe, ob das Limit Zeichen oder Bytes zählt: In UTF-8 ist ein Buchstabe außerhalb von ASCII ein Zeichen und mindestens zwei Bytes. [Text mit fester Zeichenzahl](/character-limit-test-text/) gibt es fertig zum Kopieren.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Buchstaben außerhalb von ASCII und Unicode

Teste die Buchstaben, die in den Namen deiner Nutzer vorkommen, und die Zeichen, die ändern, wie Text gezählt, verglichen oder dargestellt wird.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Wörter, die ein Parser als etwas anderes liest

Teste die Wörter, die für ein Programm irgendwo zwischen Feld und Datenbank „kein Wert“, „falsch“ oder „keine Zahl“ bedeuten.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Zahlen

Teste den kleinsten und den größten Wert, den das Feld annimmt, und die Zahlen direkt daneben, die Grenzen des Zahlentyps, einen negativen Wert, wo keiner erwartet wird, und Zahlen in der Schreibweise eines anderen Landes. Für die Grenzen deines eigenen Feldes erzeugt [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) die Werte.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Datumsangaben

Teste den ersten und den letzten Tag, den das Feld annimmt, und die Tage direkt daneben, Daten, die es nicht gibt, Daten, die man auf zwei Arten lesen kann, und Jahre außerhalb des üblichen Bereichs. Für den Zeitraum deines eigenen Feldes erzeugt [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) die Werte.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Werte, die erst im Export Probleme machen

Teste, was nach dem Formular passiert. Ein Wert, der die Validierung besteht, kann trotzdem die Datei beschädigen, die die Anwendung exportiert, und die Tabelle der Person, die sie öffnet.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Dateinamen

Teste ein Feld, dessen Wert zu einem Dateinamen wird, mit Namen, die ein Dateisystem ablehnt oder anders liest.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Wie gehe ich alle schnell durch?

Mit der Palette, ein Tastendruck pro Wert: Klicke in das Feld, drücke {{< kbd "Alt+Shift+N" >}}, sieh dir das Ergebnis an und drücke noch einmal für den nächsten. Macht ein Wert etwas kaputt, kopiert {{< kbd "Alt+Shift+B" >}} einen Berichtsblock für das Ticket. Der [Einstieg](/docs/getting-started/) dauert etwa zwei Minuten.

Für automatisierte Tests gibt `nkb emit` jedes Paket als JSON, als CSV oder mit einem Wert pro Zeile aus:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Der Katalog enthält {{< count "value" >}} Werte in {{< count "pack" >}} Paketen, und [die Paketseiten](/packs/) zeigen jeden davon.
