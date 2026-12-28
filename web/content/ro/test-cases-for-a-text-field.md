---
title: Cazuri de test pentru un câmp de text
url: /ro/ghiduri/cazuri-de-test-camp-de-text/
seoTitle: Cazuri de test pentru un câmp de text - exemple reale
description: "Exemple de test case pentru un câmp de text, valoare cu valoare: gol și invizibil, limite de lungime, Unicode, numere, date calendaristice și export."
lead: Un câmp de text se testează cu valorile pe care le va primi cu adevărat, nu doar cu cea pentru care a fost gândit formularul. Iată cazurile, fiecare cu o valoare reală și cu ce strică ea de obicei.
source: "aa22de773741"
---

## Cu ce ar trebui testat un câmp de text?

Cu ce pun cu adevărat în el utilizatorii și datele, pe lângă numele pentru care a fost gândit formularul: nimic, spații pe care nu le vede nimeni, o valoare exact la limita de lungime și una imediat peste ea, litere din afara ASCII, numere și date scrise altfel, cuvinte pe care un parser le citește ca altceva și caractere care fac probleme abia la export. Secțiunile de mai jos le iau pe rând. Fiecare valoare vine din [catalog](/packs/), cu ce strică de obicei, și duce la ce face în schimb o aplicație corectă.

## Ce verific după fiecare valoare?

Aceleași cinci lucruri de fiecare dată:

1. **S-a salvat așa cum a fost scrisă?** Redeschide înregistrarea și compară.
2. **Sunt de acord browserul și serverul?** O valoare acceptată de formular și refuzată de server, sau invers, este una dintre cele mai frecvente descoperiri.
3. **Spune mesajul care e problema?** „Valoare incorectă” pentru un text cu un caracter în plus este deja un defect.
4. **Rezistă pe tot drumul?** Caut-o, modific-o, privește-o într-o listă.
5. **Rezistă la export?** Deschide fișierul CSV sau foaia de calcul pe care o produce aplicația.

## Gol, spații și caractere invizibile

Testează granița dintre gol și completat. Un câmp care elimină spațiile pe o parte și pe cealaltă nu ajunge la o valoare goală pentru un nivel și completată pentru următorul.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Dacă un text pe care îl ai deja ascunde un astfel de caracter, îți arată pagina [Caractere invizibile în text](/tools/hidden-characters/).

## Lungime și limite

Testează cu un caracter sub limită, limita însăși și cu un caracter peste, apoi o valoare mult peste ea. Verifică dacă limita numără caractere sau octeți: în UTF-8, o literă din afara ASCII este un caracter și doi octeți sau mai mulți. Pagina [Text de lungime exactă](/character-limit-test-text/) are texte gata de copiat.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Litere din afara ASCII și Unicode

Testează literele pe care utilizatorii tăi le au în nume și caracterele care schimbă felul în care textul este numărat, comparat sau desenat.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Cuvinte pe care un parser le citește ca altceva

Testează cuvintele care înseamnă „nicio valoare”, „fals” sau „nu e număr” pentru vreun program aflat între câmp și baza de date.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Numere

Testează cea mai mică și cea mai mare valoare acceptată de câmp și numerele imediat din afara lor, extremele tipului numeric, o valoare negativă acolo unde nu se aștepta nimeni și numere scrise ca în altă țară. Pentru limitele propriului câmp, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) creează valorile.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Date calendaristice

Testează prima și ultima zi acceptată de câmp și zilele imediat din afara lor, date care nu există, date care se pot citi în două feluri și ani din afara intervalului obișnuit. Pentru intervalul propriului câmp, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) creează valorile.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Valori care fac probleme abia la export

Testează ce se întâmplă după formular. O valoare care trece de validare poate strica totuși fișierul exportat de aplicație și foaia de calcul a celui care îl deschide.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Nume de fișiere

Un câmp a cărui valoare devine nume de fișier se testează cu nume pe care un sistem de fișiere le refuză sau le citește altfel.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Cum trec repede prin toate?

Cu paleta, o scurtătură pentru fiecare valoare: fă clic în câmp, apasă {{< kbd "Alt+Shift+N" >}}, privește rezultatul și apasă din nou pentru următoarea. Când o valoare strică ceva, {{< kbd "Alt+Shift+B" >}} copiază un bloc de raport pentru tichet. Ghidul [Primii pași](/docs/getting-started/) durează cam două minute.

Pentru un test automat, `nkb emit` afișează orice pachet ca JSON, CSV sau o valoare pe rând:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Catalogul are {{< count "value" >}} de valori în {{< count "pack" >}} de pachete, iar [paginile pachetelor](/packs/) le arată pe toate.
