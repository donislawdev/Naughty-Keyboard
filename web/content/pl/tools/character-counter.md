---
title: Licznik znaków
url: /pl/narzedzia/licznik-znakow/
seoTitle: Licznik znaków online - ze spacjami i bez, słowa, bajty
description: Policz znaki w tekście ze spacjami i bez, słowa, wiersze i bajty, i sprawdź, czy tekst mieści się w limicie. W przeglądarce, nic nie jest wysyłane.
lead: "Wpisz albo wklej tekst i zobacz, ile ma znaków, słów i wierszy. Podaj limit, a zobaczysz też, czy tekst się w nim mieści, gdy liczy go przeglądarka, baza danych albo człowiek."
webTool: character-counter
---

{{< web-tool >}}

## Co liczy każda z liczb?

- **Znaki** to wszystko, co widzisz jako jeden znak: litera, cyfra, spacja, koniec wiersza. Emoji złożone z kilku części to jeden znak, tak samo litera ze swoim akcentem.
- **Bez spacji** pomija spacje, tabulatory i końce wierszy.
- **Słowa** to kawałki tekstu między spacjami, więc „biało-czerwony” to jedno słowo, a samotny myślnik też jest liczony jako słowo.
- **Wiersze** to te, które robisz klawiszem Enter. Długi wiersz, który zawija się w polu, dalej jest jeden.

Liczby zmieniają się w trakcie pisania. Tekst może mieć do około miliona znaków.

## Dlaczego inny licznik podaje inną liczbę?

Bo programy liczą to, co przechowują, a nie to, co widzisz. Jeden znak na ekranie może w środku składać się z kilku:

| Wygląda jak jeden znak | Punkty kodowe | Jednostki UTF-16 | Bajty |
|---|---|---|---|
| a | 1 | 1 | 1 |
| ą | 1 | 1 | 2 |
| e&#x301;, litera i osobny akcent | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

A każdy program wybiera jeden ze sposobów:

| Liczone w | Kto tak liczy |
|---|---|
| znakach, jak widzi je człowiek | osoba, która wpisała do specyfikacji „najwyżej 50 znaków” |
| punktach kodowych | `varchar(n)` w PostgreSQL, `len()` w Pythonie |
| jednostkach UTF-16 | `maxlength` w przeglądarce, `length` w JavaScripcie i Javie, `nvarchar(n)` w SQL Server |
| bajtach | `varchar(n)` w SQL Server, `strlen()` w PHP, `len()` w Go |

Dlatego formularz potrafi przyjąć tekst, który baza danych potem utnie. Osobną pułapką jest koniec wiersza: dla `maxlength` to jeden znak, a w wysłanym formularzu dwa.

## Jak policzyć znaki w Excelu i w Wordzie?

- **W Excelu** wpisz w pustej komórce **=DŁ(A1)**, a dostaniesz długość tekstu z komórki A1 razem ze spacjami. Wiele emoji liczy się podwójnie albo raz, jeśli skoroszyt ma [zgodność w wersji 2](https://support.microsoft.com/excel/compatibility-versions).
- **W Wordzie** kliknij liczbę słów na pasku u dołu okna. Otworzy się małe okno ze znakami, ze spacjami i bez, oraz z wierszami.

## Jak sprawdzić limit w formularzu?

Ta strona mówi, jak długi jest tekst. Żeby zobaczyć, gdzie pole ucina, potrzeba odwrotności, czyli tekstu o dokładnej długości: o jeden krótszego niż limit, równego limitowi i o jeden dłuższego. [Zrób go tutaj](/character-limit-test-text/), w tych samych czterech sposobach liczenia. Jeśli tekst pochodzi ze strony internetowej albo z chatbota, a liczba wydaje się za duża, poszukaj w nim [niewidocznych znaków](/tools/hidden-characters/).
