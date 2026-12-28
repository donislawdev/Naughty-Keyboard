---
title: Okno Tools
slug: narzedzia
seoTitle: Oglądanie i porównywanie tekstu - punkty kodowe i nazwy
description: "Okno Tools pokazuje każdy znak tekstu z punktem kodowym, nazwą Unicode i bajtami oraz mówi, czy dwa teksty, które wyglądają tak samo, są takie same."
lead: "Wklejasz tekst i widzisz każdy jego znak, albo wklejasz dwa i widzisz, czy są takie same, takie same po normalizacji, czy gdzie się różnią."
---

## Jak je otworzyć?

W palecie kliknij **Tools** w nagłówku okna wartości. Okno Tools otwiera się obok palety i nie stoi na wierzchu, więc możesz kliknąć w innej aplikacji, skopiować tam tekst i wrócić, żeby go wkleić. ✕ albo {{< kbd "Escape" >}} je zamyka.

Po lewej stoją dwa narzędzia, **Inspect a text** i **Compare two texts**. {{< kbd "Ctrl+Tab" >}} przechodzi do następnego, a {{< kbd "Ctrl+Shift+Tab" >}} do poprzedniego, na macOS {{< kbd "Control+Tab" >}} i {{< kbd "Control+Shift+Tab" >}}.

Panel boczny [rozszerzenia przeglądarki](/docs/browser-extension/) ma te same dwa narzędzia, pod **Tools** na dole. [Co jest tam inaczej](#czy-w-rozszerzeniu-przeglądarki-jest-tak-samo), mówi sekcja niżej.

## Jak wpisać tekst?

Wpisz go albo wklej przez {{< kbd "Ctrl+V" >}}, na macOS {{< kbd "Command+V" >}}, albo przyciskiem **Paste** nad polem. Jedno i drugie dopisuje tekst na końcu tego, co jest w polu. {{< kbd "Backspace" >}} usuwa ostatni znak taki, jaki widzisz, więc litera z akcentem albo emoji z kilku punktów kodowych znika po jednym naciśnięciu. **Clear** czyści pole.

Pole pokazuje początek i koniec długiego tekstu z notką, ile z niego widać, a lista pod nim nazywa każdy znak, także te, których pole nie umie pokazać. Pole mieści najwyżej 65 536 punktów kodowych. Wklejenie, które by ten limit przekroczyło, niczego nie dodaje, a wiersz na dole okna mówi dlaczego.

Pola zachowują tekst, dopóki działa paleta, więc możesz zamknąć okno i znaleźć tekst po ponownym otwarciu. Nic z pól nie trafia do pliku.

## Co pokazuje Inspect?

Nad listą:

- **Length**, czyli długość w czterech jednostkach: grafemach, czyli znakach tak, jak liczy je człowiek, punktach kodowych, jednostkach UTF-16 i bajtach UTF-8. Bajty, które nie są UTF-8, i samotne surogaty są liczone osobno.
- **Shape**, czyli to, czego trudno się dopatrzyć, na przykład spacja na którymś końcu, znak o zerowej szerokości albo znak sterujący zmieniający kierunek tekstu.
- **Normalization**, czyli które z czterech postaci normalnych Unicode zmieniają tekst i ile punktów kodowych ma on w każdej z nich. Tekst, który NFC zmienia, system normalizujący zapisze inaczej i może on przestać być równy temu, co wpisano.

Lista ma wiersz na każdy znak: grafem, do którego należy, sam znak, punkt kodowy, kategorię ogólną, bajty UTF-8 i nazwę Unicode. Znak łączący jest narysowany na kropkowanym kółku, żeby było go widać osobno. Bajt, który nie jest UTF-8, i samotny surogat mają własny wiersz, który mówi, czym są. Strzałki, {{< kbd "Page Up" >}}, {{< kbd "Page Down" >}}, {{< kbd "Home" >}} i {{< kbd "End" >}} przewijają listę.

## Co mówi Compare?

Wpisz albo wklej tekst do każdego pola. {{< kbd "Tab" >}} przechodzi między nimi. Gdy oba pola mają tekst, nad listą staje werdykt:

- **identical**: te same punkty kodowe w tej samej kolejności.
- **same after NFC**: te same znaki zapisane innymi punktami kodowymi, na przykład `é` jako jeden punkt kodowy albo jako `e` i łączący akcent. System, który normalizuje, zapisuje je jako jeden tekst, a system, który nie normalizuje, jako dwa.
- **same after NFKC**: jeden tekst ma znaki zgodności, takie jak litery pełnej szerokości, ligatury albo indeksy górne, tam, gdzie drugi ma zwykłe.
- **white space at the ends**: biały znak na początku albo na końcu i nic więcej.
- **invisible characters**: znaki, których nie widać, i nic więcej.
- **different**: inne.

Lista pod werdyktem pokazuje, gdzie teksty się różnią: każdy znak wyjęty z pierwszego tekstu i każdy wstawiony z drugiego, z pozycją, punktem kodowym, bajtami i nazwą.

## Czy okno czyta mój schowek?

Tylko gdy wklejasz do pola, klawiszem albo przyciskiem **Paste**. To jedyne miejsce, w którym paleta czyta schowek, jak mówi [strona o bezpieczeństwie](/security/). Na Windows tekst jest czytany tak, jak trzyma go schowek, więc samotny surogat trafia na listę taki, jaki jest, a nie jako znak zastępczy.

Schowek jest czytany poza oknem, więc program, który go trzyma, nie zamrozi okna. Wklejenie, które trwa dłużej niż dziesiątą część sekundy, mówi o tym w wierszu na dole, a gdy schowek trzyma inny program, nic nie zostaje wklejone i wiersz prosi o ponowne wklejenie za chwilę.

## Czy w rozszerzeniu przeglądarki jest tak samo?

Narzędzia, nazwy i werdykty są te same. Okno otwiera się nad panelem bocznym, w jednej kolumnie, i trzy rzeczy są inne:

- **Wklejasz tylko klawiszem**, {{< kbd "Ctrl+V" >}} albo {{< kbd "Command+V" >}}. Przycisk **Paste** wymagałby uprawnienia do odczytu schowka, a rozszerzenie o nie nie prosi.
- **Pola trzymają tekst do zamknięcia panelu.** Zamknięcie samego okna go zostawia, jak w palecie.
- **W Firefoksie na Windows i macOS wklejony tekst traci rodzaj końców wiersza.** Firefox zamienia każdy z nich na LF, zanim tekst zobaczy strona albo rozszerzenie, więc LF na liście mógł być w skopiowanym tekście jako CR LF albo CR. Okno mówi o tym pod polem. W Chrome i Edge oraz w Firefoksie na Linuksie lista pokazuje końce wierszy tak, jak je skopiowano, tak samo paleta na każdym systemie.

## Czy da się to zrobić bez programu?

Tak, na tej stronie. [Wykrywacz niewidocznych znaków](/tools/hidden-characters/) pokazuje ukryte znaki w tekście i je usuwa, a [porównanie dwóch tekstów](/tools/compare-two-texts/) mówi, w czym teksty się różnią. Oba działają w przeglądarce, a tekst nie opuszcza strony.

## Czy skrypt może zrobić to samo?

Tak. [nkb tool inspect](/docs/cli/tool/inspect/) i [nkb tool compare](/docs/cli/tool/compare/) dają te same odpowiedzi dla tekstu podanego jako słowo, plik albo potok, w tabeli albo w JSON. Okno i polecenia używają tych samych nazw i tych samych zdań.
