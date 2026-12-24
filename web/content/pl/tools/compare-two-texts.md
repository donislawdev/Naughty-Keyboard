---
title: Porównaj dwa teksty
url: /pl/narzedzia/porownaj-dwa-teksty/
seoTitle: Porównaj dwa teksty online - znajdź ukrytą różnicę
description: Dwa teksty wyglądają tak samo, a nie są takie same? Wklej oba i zobacz każdy znak, który je różni - podobne litery, ukryte spacje, znaki diakrytyczne.
lead: "Dla dwóch tekstów, które wyglądają tak samo, a są traktowane jak dwa różne. Wklej oba, a zobaczysz, czy są takie same, i każdy znak, który je różni, z jego nazwą."
webTool: two-texts
---

{{< web-tool >}}

## Kiedy to się przydaje?

Gdy oczy mówią „takie same”, a program mówi „nie”: logowanie nie przechodzi, choć nazwa jest wpisana poprawnie, wyszukiwanie nie znajduje słowa, które stoi na widoku, dwa wiersze arkusza nie chcą się dopasować, a kontrola duplikatów wpuszcza to samo nazwisko dwa razy. Zwykłe porównanie zaznacza wiersz. To mówi, o który znak chodzi, nawet gdy go nie widać.

## Dlaczego dwa takie same teksty nie są takie same?

Zwykle z jednego z pięciu powodów, a narzędzie mówi, z którego:

- **Litera zapisana na dwa sposoby.** `ó` może być jednym znakiem albo literą `o` i osobną kreską po niej. macOS w nazwach plików stosuje ten drugi zapis, a większość klawiatur wpisuje pierwszy.
- **Ukryty znak**, na przykład spacja o zerowej szerokości albo twarda spacja, która przyszła razem ze skopiowanym tekstem. [Narzędzie do niewidocznych znaków](/tools/hidden-characters/) znajduje je w jednym tekście i usuwa.
- **Spacja albo koniec wiersza na początku lub na końcu**, częsty dodatek do skopiowanej komórki albo wiersza.
- **Litera z innego alfabetu, która wygląda tak samo.** Cyrylicka litera `U+0430` wygląda jak łacińskie `a`. Tak powstają fałszywe adresy banków.
- **Inna postać tego samego znaku**: szerokie `Ａ` z japońskiej klawiatury albo `ﬁ` jako jeden znak, skopiowane z pliku PDF.

## Czy wielka litera różni się od małej?

Tak. Liczy się każdy znak, więc `Anna` i `anna` to różne teksty, a narzędzie pokazuje obie litery.

## Jak długie mogą być teksty?

Do 200 000 znaków każdy. Gdy mają ze sobą niewiele wspólnego, lista różnic nic nie wnosi, więc narzędzie mówi to wprost, zamiast ją rysować.

## Czy da się to zrobić w wierszu poleceń?

Tak. `nkb tool compare` daje tę samą odpowiedź o dwóch plikach, a jego kod wyjścia mówi, czy jest jakaś różnica, więc może o to zapytać skrypt. Zobacz [nkb tool compare](/docs/cli/tool/compare/). Jak takie pary traktuje Twój własny system, sprawdzisz paczką [Pary nie do odróżnienia](/packs/look-alike-pairs/).
