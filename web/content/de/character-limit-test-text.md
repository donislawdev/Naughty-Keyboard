---
title: Text mit genau 1000 Zeichen und jeder anderen Länge
url: /de/anleitungen/text-mit-1000-zeichen/
linkTitle: Text mit fester Zeichenzahl
seoTitle: Text mit 1000 Zeichen - Testtext in jeder Länge
description: Testtext mit genau 10, 50, 100, 255, 500 oder 1000 Zeichen kopieren oder in jeder Länge bis 100.000 erzeugen. Er zeigt, wo ein Feld ihn abschneidet.
lead: "Um ein Zeichenlimit zu testen, brauchst du Text mit exakter Länge: einen knapp unter dem Limit, einen genau am Limit und einen, der um eins darüber liegt. Erzeuge hier jede Länge oder kopiere einen Text für die häufigsten Limits."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Wie teste ich ein Zeichenlimit?

Mit drei Längen: eins unter dem Limit, genau am Limit und eins darüber. Das ist Grenzwertanalyse, angewandt auf die Länge, und der Fehler sitzt am Rand: Ein Feld, das 49 und 50 Zeichen behält und 51 stillschweigend abschneidet, sieht mit jedem kürzeren Text gut aus. Die ersten beiden Texte muss das Feld vollständig behalten. Den dritten darf es mit einer Meldung ablehnen oder die Eingabe am Limit sichtbar stoppen. Einen gekürzten Wert darf es aber nie behalten, ohne es zu sagen.

## Was ist ein Counterstring?

Ein Text aus Zahlen und Sternen wie `*3*5*7*10*`, in dem jede Zahl die Stelle des Sterns dahinter angibt. Schneidet ein Feld den Text ab, sagt die letzte Zahl, wo: Endet der gespeicherte Wert auf `*48*`, hat das Feld 48 Zeichen behalten. Jeder Text unten ist ein Counterstring mit genau der angegebenen Länge.

## 10 Zeichen

{{< limit-text 10 >}}

## 50 Zeichen

{{< limit-text 50 >}}

## 100 Zeichen

{{< limit-text 100 >}}

## 255 Zeichen

{{< limit-text 255 >}}

## 500 Zeichen

{{< limit-text 500 >}}

## 1000 Zeichen

{{< limit-text 1000 >}}

## Sind 50 Zeichen immer 50?

Nein. „50 Zeichen“ ist für jeden Teil einer Anwendung eine andere Zahl. Das `maxlength` des Browsers zählt UTF-16-Einheiten, ein Emoji sind also zwei. Eine Datenbankspalte zählt Zeichen oder Bytes, und ein Buchstabe außerhalb von ASCII, zum Beispiel ein ä, hat mindestens zwei Bytes. Ein Mensch zählt, was er sieht. Dieselben 50 Zeichen aus verschiedenen Buchstaben:

{{< limit-fills >}}

Ein Feld, das fünfzig Buchstaben `a` behält und einen der anderen Texte abschneidet, hat dir verraten, was es wirklich zählt. [nkb boundary](/docs/cli/boundary/) erklärt, welcher Teil einer Anwendung was zählt.

## Wie bekomme ich Text für ein anderes Limit?

In der Palette nimmt **Length limit** im Fenster mit den Werten jedes Limit an, gezählt in Zeichen, Codepoints, UTF-16-Einheiten oder Bytes. Die Tastenkürzel tippen die Werte dann nacheinander: aus Buchstaben, Mehrbyte-Zeichen, Emojis und als Counterstring. Auf der Kommandozeile:

```console
$ nkb boundary --max-length 72 --format lines
```

Die Texte auf dieser Seite kommen aus derselben Funktion. Die Palette tippt also genau dieselben. Weitere Werte, die sich in einem Textfeld lohnen, stehen unter [Testfälle für ein Textfeld](/test-cases-for-a-text-field/).
