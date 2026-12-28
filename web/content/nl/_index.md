+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: testdata waarop formulieren stuklopen"
description = "Typ lastige testwaarden met één sneltoets in elk veld: onzichtbare spaties, onmogelijke datums, formules, lange teksten. Gratis, offline, open source."

[hero]
eyebrow = "GUI + CLI"
title = "Je formulier werkt."
turn = "Tot iemand dit typt."
lead = "**Naughty Keyboard** typt met één sneltoets de volgende lastige waarde in het veld voor je. {values} waarden in {packs} pakketten, en elke waarde zegt wat die meestal stukmaakt en wat een goede applicatie in plaats daarvan doet."
facts = [
  "Gratis en open source, GPL-3.0",
  "Geen telemetrie, geen netwerkverbinding",
  "Typt op Windows, macOS en Linux",
]
chord_says = "typt de volgende waarde"
rows_label = "Vier waarden en wat ze met een formulier doen"
rows = [
  { ref = "magic-values/word-null", says = "komt leeg terug" },
  { ref = "export-breakers/formula-equals", says = "wordt een formule in de export" },
  { ref = "dates-impossible/feb-30", says = "schuift door naar 2 maart" },
  { ref = "whitespace/trailing-space", says = "account niet gevonden" },
]

[tools]
eyebrow = "Online tools"
title = "Controleer hier meteen een tekst, zonder iets te installeren"
text = "Vind verborgen tekens, tel de tekens die je ziet, vergelijk twee teksten die gelijk lijken of maak een tekst van een exacte lengte. De tools draaien in je browser en de tekst verlaat de pagina niet."

[catalogue]
eyebrow = "De catalogus"
title = "Waarden die je formulier nog nooit heeft gezien"
text = "Ze zijn niet slim en niet geheim. De meeste komen van echte gebruikers en echte gegevens, een paar zijn klassieke controles op escaping, en niemand typt ze met de hand omdat het saai werk is."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Testcases voor een tekstveld, waarde voor waarde" }

[steps]
eyebrow = "Zo werkt het"
title = "Drie stappen, en de cursor blijft in het veld"
items = [
  { title = "Klik in een veld", text = "In elke applicatie: een browser, een desktopprogramma, een terminal." },
  { title = "Druk op", chord = "Alt+Shift+N", text = "Het palet maakt de regel leeg en typt de volgende waarde van het pakket. Het neemt nooit de toetsenbordfocus over, dus de cursor blijft waar je hem hebt gezet." },
  { title = "Bekijk het resultaat", text = "Maakt een waarde iets stuk, dan kopieert [[Alt+Shift+B]] een meldingsblok voor het ticket: welke waarde, hoe getypt, hoe groot, en of alles is aangekomen." },
]

[packs]
eyebrow = "{packs} pakketten, {values} waarden"
title = "Kies een pakket bij wat je test"
text = "Elke waarde zegt wat die meestal stukmaakt en wat een goede applicatie doet. De pakketten zijn gratis te gebruiken onder CC BY 4.0."
link = "Alle pakketten en waarden"

[cli]
eyebrow = "Opdrachtregel"
title = "Ook gemaakt voor scripts"
text = "`nkb` geeft elk pakket als JSON, CSV of één waarde per regel, met escapes of kaal. Waarden gaan naar de standaarduitvoer en het verslag naar de foutuitvoer, dus een omgeleid bestand bevat alleen waarden. Elke opdracht heeft exitcodes waarop een pipeline kan beslissen."
link = "Alle opdrachten en opties"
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
eyebrow = "Wat het nooit doet"
title = "Een tool die in andere vensters typt, moet te vertrouwen zijn"
text = "Elk punt is een belofte, en de meeste worden bewaakt door een test in de repository die de build laat mislukken zodra de belofte wordt gebroken."
link = "Wat het leest, wat het schrijft en hoe je dat controleert"
items = [
  { title = "Geen netwerkverbinding", text = "Geen telemetrie, geen controle op updates, niets wordt gedownload terwijl het draait." },
  { title = "Leest geen vensterinhoud", text = "Alleen het soort element met de focus en de bestandsnaam van het programma. Nooit een titel, een tekst of een waarde." },
  { title = "Klembord alleen als je erom vraagt", text = "Het meldingsblok, de klembordmodus en de knoppen Copy schrijven ernaar, en een vak van het venster Tools leest het als je iets plakt, altijd na een toets of een klik. Het plakt nooit namens jou iets in een ander programma." },
  { title = "Onderschept het toetsenbord niet", text = "De sneltoetsen zijn bij het systeem aangemeld, dat alleen deze combinaties doorgeeft en geen enkele andere toets." },
  { title = "Geen beheerdersrechten", text = "Het vraagt er niet om en verhoogt zijn eigen rechten niet." },
  { title = "Een pakket telt helemaal of niet", text = "Een pakketbestand wordt gecontroleerd voordat het wordt gelezen, en bij elke fout geweigerd." },
]

[cta]
title = "Vind het voordat je gebruikers het vinden"
text = "Gratis, zonder account, zonder telemetrie. Het palet en de opdrachtregel, voor Windows, macOS en Linux."
+++
