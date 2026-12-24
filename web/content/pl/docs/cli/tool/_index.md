---
title: nkb tool
command: tool
layout: command
seoTitle: nkb tool - dokładne oglądanie tekstu w wierszu poleceń
description: "nkb tool uruchamia narzędzia okna Tools w terminalu albo w skrypcie: inspect nazywa każdy znak tekstu, a compare mówi, czy dwa teksty są takie same."
lead: "Narzędzia okna Tools dla terminala, skryptu i potoku CI: podajesz narzędziu tekst jako słowo, plik albo potok i czytasz odpowiedź jako tabelę albo JSON."
---

Samo `nkb tool` wypisuje listę narzędzi, a każde narzędzie ma własną pomoc, na przykład `nkb tool inspect --help`. Narzędzie ogląda tekst i niczego nie zmienia, ani na ekranie, ani nigdzie indziej.

## Jak narzędzie dostaje tekst?

Tak samo w każdym narzędziu: jako słowo po nazwie narzędzia, z pliku przez `--file` albo ze standardowego wejścia, gdy nie podasz ani jednego, ani drugiego. Plik i standardowe wejście mieszczą najwyżej 1 MiB. Tekst dochodzi taki, jaki jest. Znacznik kolejności bajtów jest znakiem, koniec wiersza dopisany przez potok też, a bajty, które nie są UTF-8, zostają pokazane tam, gdzie stoją, a nie podmienione.

Tekst, który zaczyna się od `-`, podajesz po `--`, na przykład `nkb tool inspect -- -1`.

Windows PowerShell 5.1 wysyła potok do programu w ASCII, więc każdy inny znak dochodzi jako znak zapytania, zanim narzędzie go zobaczy. Użyj tam `--file` albo PowerShell 7.

## Gdzie jeszcze są te narzędzia?

W palecie. **Tools** w nagłówku okna wartości otwiera [okno Tools](/docs/tools/), które daje te same odpowiedzi w trakcie pisania i wklejania. A także na tej stronie: [wykrywacz niewidocznych znaków](/tools/hidden-characters/) i [porównanie dwóch tekstów](/tools/compare-two-texts/) działają bez instalacji.
