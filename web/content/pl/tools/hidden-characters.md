---
title: Niewidoczne znaki w tekście
url: /pl/narzedzia/niewidoczne-znaki-w-tekscie/
seoTitle: Niewidoczne znaki w tekście - znajdź je i usuń
description: Wklej tekst, żeby znaleźć spacje o zerowej szerokości, twarde spacje i inne ukryte znaki, zobaczyć, gdzie są, i skopiować tekst bez nich. W przeglądarce.
lead: "Wklej tekst, a zobaczysz każdy znak, którego w nim nie widać: gdzie jest, jak się nazywa, i tekst już bez niego."
webTool: hidden-characters
---

{{< web-tool >}}

## Czym jest niewidoczny znak?

To znak, który zajmuje w tekście miejsce, a na ekranie nie pokazuje nic albo pokazuje samą przerwę. Komputery używają większości z nich nie bez powodu: jeden mówi, gdzie wolno złamać długie słowo, inny łączy kilka emoji w jedno, jeszcze inny trzyma liczbę i jednostkę w jednym wierszu. Kłopot zaczyna się, gdy razem ze skopiowanym tekstem trafiają tam, gdzie nikt się ich nie spodziewa. Hasło ze spacją o zerowej szerokości na końcu to inne hasło. Nazwiska z twardą spacją nie znajdzie wyszukiwanie ze zwykłą.

Najczęściej spotykane:

| Znak | Nazwa | Skąd się zwykle bierze |
|---|---|---|
| `U+00A0` | twarda spacja | strony internetowe, edytory tekstu, spacja po „w” i „z” w składanym tekście |
| `U+200B` | spacja o zerowej szerokości | strony, które pozwalają złamać długie słowo albo adres |
| `U+FEFF` | znacznik kolejności bajtów (BOM) | początek pliku zapisanego programem dla Windows |
| `U+00AD` | miękki łącznik | e-booki i strony, które dzielą wyrazy |
| `U+202F` | wąska twarda spacja | liczby ze spacjami, francuska interpunkcja, niektóre chatboty |
| `U+200E`, `U+200F` | znaki kierunku | tekst z arabskim albo hebrajskim, daty skopiowane z Windows |
| `U+2800` | pusty znak brajla | „puste” nazwy w grach i komunikatorach |

## Co zmienia czysty tekst?

- Znak, który tylko się ukrywa, jest **usuwany**: spacja o zerowej szerokości, miękki łącznik, znak kierunku, znak sterujący.
- Spacja innego rodzaju staje się **zwykłą spacją**, a koniec wiersza innego rodzaju zwykłym końcem wiersza, dzięki czemu wyrazy się nie sklejają.
- Znak, którego tekst potrzebuje, **zostaje**. Emoji rodziny to trzy emoji połączone dwoma łącznikami o zerowej szerokości, a bez nich rozpada się na trzy osoby. W perskim i hindi te same znaki należą do pisowni niektórych słów.

Zwykłe spacje, tabulatory i końce wierszy zostają bez zmian, także na początku i na końcu tekstu. Gdy tekst zaczyna się albo kończy spacją, narzędzie o tym mówi.

## Czy ChatGPT wstawia do tekstu ukryte znaki?

Czasem trafiają się w nim nietypowe spacje. W 2025 roku użytkownicy znaleźli wąską twardą spację, `U+202F`, w długich odpowiedziach niektórych modeli ChatGPT. Wklej tekst powyżej, a zobaczysz, czy ma ją także Twój.

Takie znaki niczego nie mówią o tym, kto napisał tekst. Te same spacje wstawiają edytory tekstu i strony internetowe, a w tekście z chatbota często nie ma ani jednej. Ich usunięcie nie zmienia żadnego słowa, więc nie pomoże ominąć programu, który ocenia sposób pisania.

## Czy ukryte znaki mogą nieść wiadomość?

Tak. Unicode ma zestaw znaków tag, po jednym na każdą literę alfabetu łacińskiego, których nie widać, a ciąg selektorów wariantu za jednym emoji może pomieścić cały tekst. Człowiek nie widzi nic. Program, który czyta tekst, także chatbot, może odczytać wszystko, dlatego takimi wiadomościami podsuwa się chatbotom polecenia i przemyca słowa przez filtry poczty. Gdy narzędzie znajdzie taką wiadomość, pokazuje jej treść.

## Czego nie znajdzie?

- **Liter, które wyglądają jak inne**, na przykład cyrylickiej litery `U+0430` zamiast łacińskiego `a`. Są widoczne, więc nic się tu nie ukrywa. Znajdzie je [porównanie dwóch tekstów](/tools/compare-two-texts/).
- **Tekstu ukrytego wyglądem**: białych liter na białym tle albo pisma o rozmiarze zero. Wklejony tutaj jako zwykły tekst, jest po prostu widoczny.
- **Końców wierszy w Firefoksie na Windows i macOS.** Ta przeglądarka zamienia windowsowe końce wierszy na zwykłe, zanim jakakolwiek strona zobaczy wklejony tekst.

Tekst może mieć do 200 000 znaków.

## Jak sprawdzić nimi własny formularz?

Wpisz je w pole i zobacz, co zostanie zapisane. Paczka [Białe znaki](/packs/whitespace/) ma je jako gotowe wartości, każdą z opisem tego, co psuje, a [napisy testowe Unicode](/unicode-test-strings/) obejmują resztę trudnego tekstu. W terminalu to samo o pliku mówi `nkb tool inspect`: [nkb tool inspect](/docs/cli/tool/inspect/).
