---
title: nkb send
command: send
layout: command
seoTitle: nkb send - wpisz wartość testową w pole z fokusem
description: nkb send wpisuje jedną wartość w pole z fokusem na Windows, macOS i Linuksie, z --clear najpierw czyści wiersz i odmawia tam, gdzie klawisze by przepadły.
lead: "Wpisuje w pole z fokusem klawiatury jedną wartość: z paczki albo zrobioną dla reguły tego pola. Na Windows, macOS i Linuksie."
---

## Jak go używać?

Podaj paczkę i, z `--index`, którą wartość. Polecenie domyślnie czeka trzy sekundy, żeby był czas kliknąć w pole, a potem wpisuje tam wartość:

```console
$ nkb send magic-values --index 2 --delay 3
```

Wartość trafia do okna z fokusem, a nie na standardowe wyjście, a wszystko, co mówi polecenie, idzie na standardowe wyjście błędów. Dodaj `--clear`, żeby najpierw wyczyścić bieżący wiersz pola klawiszami Home, Shift+End i Delete, tak jak paleta robi domyślnie. Bez tej opcji jedyne wysyłane klawisze to znaki samej wartości. Tabulator w wartości jest naciskany jako klawisz Tab, a znak nowej linii jako Enter, więc w polu jednowierszowym mogą przenieść fokus albo wysłać formularz, o czym mówią [Uczciwe ograniczenia](/docs/limits/).

## Czy wpisze wartość dla limitu albo zakresu?

Tak. Zamiast paczki podaj regułę pola, opcjami [nkb boundary](/docs/cli/boundary/), a `--index` wskaże miejsce wartości w kolejności, w jakiej wypisuje je tamto polecenie. Tutaj `--index` jest wymagane, bo pierwsza wartość jest pusta:

```console
$ nkb send --max-length 50 --unit bytes --index 10
```

To `two-byte-51`, jedna litera `a` i dwadzieścia pięć liter dwubajtowych: 51 bajtów, jeden ponad limit. Zakres liczb i zakres dni działają tak samo: `nkb send --min-number 1 --max-number 100 --index 7` wpisuje 101. Po wartości polecenie mówi, co pole trzymające się reguły powinno z nią zrobić, tym samym zdaniem, które cytuje blok do zgłoszenia. Numer za ostatnią wartością kończy się kodem wyjścia 3 jeszcze przed odliczaniem, tak samo jak 0.

## Kiedy odmawia?

Odmawia, zamiast zgadywać, a każda odmowa kończy się kodem wyjścia 4:

- gdy na klawiaturze wciśnięty jest Ctrl, Alt, Shift albo Win, po odczekaniu do dwóch sekund na ich puszczenie, bo wartość zamieniłaby się w skróty,
- w oknie działającym z wyższymi uprawnieniami niż `nkb`, na przykład w aplikacji uruchomionej jako administrator, bo Windows odrzuciłby naciśnięcia bez słowa,
- gdy fokus klawiatury jest na przycisku, odnośniku, elemencie listy albo stronie, której nie da się edytować, bo klawisze działają tam na tę kontrolkę.

Gdy nie potrafi rozpoznać, co ma fokus, wysyła. Z `--clear` czyści tylko fokus, o którym wie na pewno, że jest polem tekstowym, i nigdy terminal, gdzie te klawisze trafiają do programu, który w nim działa. Gdy pomija czyszczenie, mówi o tym, a wartość dochodzi do tego, co już było w polu.

## Czy mogę go zatrzymać?

Naciśnij Escape. Nic więcej nie zostanie wpisane, polecenie powie, ile z wartości dotarło, i zakończy się kodem 4. Escape należy do polecenia tylko w trakcie wpisywania. Przed i po klawisz należy do aplikacji.

## Czego potrzebuje każdy system?

Windows nie potrzebuje niczego. Na macOS program, z którego uruchamiasz `nkb`, czyli dla polecenia wpisanego w terminalu ten terminal, potrzebuje uprawnienia dostępności (Accessibility). Bez niego `nkb` mówi, co włączyć, niczego nie wysyła i kończy się kodem 4.

Na Linuksie pod X11 potrzebuje lokalnego wyświetlacza i nie wpisuje niczego na zdalny. Pod Waylandem przekazuje tekst metodzie wprowadzania pulpitu, IBus, więc potrzebuje demona IBus, i mówi, że wartość została przekazana, a nigdy, że jest w polu, bo pulpit nie mówi, czy jakieś pole miało fokus. Tam `--clear` potrzebuje zgody pulpitu na naciskanie klawiszy. Pulpit pyta o nią w osobnym oknie za pierwszym razem, a `nkb` mówi, że czeka.

Tam, gdzie system nie ma sposobu, polecenie to mówi i kończy się kodem 4. Więcej mówią [Uczciwe ograniczenia](/docs/limits/).
