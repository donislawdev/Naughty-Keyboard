+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: Testdaten, an denen Formulare scheitern"
description = "Schwierige Testwerte per Tastenkürzel in jedes Feld tippen: unsichtbare Leerzeichen, unmögliche Daten, Formeln, lange Texte. Kostenlos, offline, Open Source."

[hero]
eyebrow = "GUI + CLI"
title = "Dein Formular funktioniert."
turn = "Bis jemand das hier eintippt."
lead = "**Naughty Keyboard** tippt mit einem Tastenkürzel den nächsten schwierigen Wert in das Feld, in dem du gerade stehst. {values} Werte in {packs} Paketen, und zu jedem steht, was er meistens kaputt macht und was eine korrekte Anwendung stattdessen tut."
facts = [
  "Kostenlos und Open Source, GPL-3.0",
  "Keine Telemetrie, keine Netzwerkverbindung",
  "Tippt unter Windows, macOS und Linux",
]
chord_says = "tippt den nächsten Wert"
rows_label = "Vier Werte und was sie mit einem Formular machen"
rows = [
  { ref = "magic-values/word-null", says = "kommt leer zurück" },
  { ref = "export-breakers/formula-equals", says = "landet als Formel im Export" },
  { ref = "dates-impossible/feb-30", says = "wird zum 2. März" },
  { ref = "whitespace/trailing-space", says = "Konto nicht gefunden" },
]

[tools]
eyebrow = "Online-Werkzeuge"
title = "Prüfe einen Text gleich hier, ohne Installation"
text = "Finde versteckte Zeichen, zähle die sichtbaren, vergleiche zwei Texte, die gleich aussehen, oder erstelle einen Text mit genauer Länge. Die Werkzeuge laufen in deinem Browser, und der Text verlässt die Seite nicht."

[catalogue]
eyebrow = "Der Katalog"
title = "Werte, die dein Formular noch nie gesehen hat"
text = "Sie sind weder raffiniert noch geheim. Die meisten entstehen durch echte Nutzer und echte Daten, einige sind klassische Prüfungen auf fehlendes Escaping. Von Hand tippt sie niemand, weil es mühsam ist."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Testfälle für ein Textfeld, Wert für Wert" }

[steps]
eyebrow = "So funktioniert es"
title = "Drei Schritte, und der Cursor bleibt im Feld"
items = [
  { title = "Klicke in ein Feld", text = "In einer beliebigen Anwendung: im Browser, in einem Desktop-Programm, im Terminal." },
  { title = "Drücke", chord = "Alt+Shift+N", text = "Die Palette leert die Zeile und tippt den nächsten Wert des Pakets. Sie nimmt dem Feld nie den Tastaturfokus weg, der Cursor bleibt also, wo er war." },
  { title = "Sieh dir das Ergebnis an", text = "Wenn ein Wert etwas kaputt macht, kopiert [[Alt+Shift+B]] einen Berichtsblock für das Ticket: welcher Wert, wie getippt, wie groß und ob alles angekommen ist." },
]

[packs]
eyebrow = "{packs} Pakete, {values} Werte"
title = "Wähle ein Paket danach, was du testest"
text = "Zu jedem Wert steht, was er meistens kaputt macht und was eine korrekte Anwendung tut. Die Pakete darfst du unter CC BY 4.0 frei verwenden."
link = "Alle Pakete und Werte"

[cli]
eyebrow = "Kommandozeile"
title = "Auch für Skripte gemacht"
text = "`nkb` gibt jedes Paket als JSON, als CSV oder mit einem Wert pro Zeile aus, escaped oder roh. Die Werte gehen auf die Standardausgabe, die Angaben dazu auf die Fehlerausgabe. In einer umgeleiteten Datei stehen also nur Werte. Jeder Befehl hat Exit-Codes, auf die eine Pipeline reagieren kann."
link = "Alle Befehle und Optionen"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Was es nie tut"
title = "Einem Werkzeug, das in andere Fenster tippt, muss man vertrauen können"
text = "Jeder dieser Punkte ist ein Versprechen. Die meisten sichert ein Test im Repository ab, an dem der Build scheitert, sobald eines gebrochen wird."
link = "Was es liest, was es schreibt und wie du das prüfst"
items = [
  { title = "Keine Netzwerkverbindung", text = "Keine Telemetrie, keine Suche nach Updates, kein Download im laufenden Betrieb." },
  { title = "Liest keine Fensterinhalte", text = "Nur die Art des Elements mit dem Fokus und den Dateinamen seines Programms. Nie einen Titel, einen Text oder einen Wert." },
  { title = "Zwischenablage nur auf Wunsch", text = "Der Berichtsblock, der Zwischenablage-Modus und die Copy-Schaltflächen schreiben hinein, und ein Feld im Fenster Tools liest sie, wenn du dort einfügst. Immer erst nach einem Tastendruck oder Klick. In ein anderes Programm fügt es nie selbst etwas ein." },
  { title = "Kein Tastatur-Hook", text = "Die Tastenkürzel sind beim System angemeldet. Das System meldet dem Programm nur diese Kombinationen und keine anderen Tasten." },
  { title = "Keine Administratorrechte", text = "Es fragt nicht danach und erhöht seine eigenen Rechte nicht." },
  { title = "Ein Paket gilt ganz oder gar nicht", text = "Eine Paketdatei wird geprüft, bevor sie gelesen wird, und bei jedem Fehler abgelehnt." },
]

[cta]
title = "Finde es, bevor deine Nutzer es finden"
text = "Kostenlos, ohne Konto, ohne Telemetrie. Palette und Kommandozeile für Windows, macOS und Linux."
+++
