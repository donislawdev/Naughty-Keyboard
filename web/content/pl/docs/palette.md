---
title: Paleta
slug: paleta
seoTitle: Paleta - następna wartość testowa w dowolnym polu
description: Jak działa paleta, co pokazuje o następnej wartości, jak wpisuje bez zabierania fokusu i jak znaleźć dowolną wartość we wszystkich paczkach naraz.
lead: "Małe okno, które wpisuje następną wartość z paczki w pole, w którym jesteś, i nigdy nie zabiera do tego klawiatury."
---

## Czym jest paleta?

Paleta to `nkb-gui`, okno, które stoi obok testowanej aplikacji i jest sterowane skrótami. Klikasz pole aplikacji, naciskasz {{< kbd "Alt+Shift+N" >}} i następna wartość z paczki trafia w to pole. Paleta nie zabiera fokusu klawiatury, więc kursor nigdy nie opuszcza testowanego pola, a tę samą kombinację możesz nacisnąć sto razy z rzędu.

## Co pokazuje?

- **Paczkę** na górze, z tym, jak daleko w niej jesteś. Kliknięcie jej nazwy otwiera okno szukania wartości.
- **Następną wartość**, tę, którą wpisze następne naciśnięcie, narysowaną tak, żeby ją było widać. Znak, którego nikt nie zobaczy, jest rysowany jako znacznik, prostokąt otwarty od góry, a nie jako nic. Gdy wartość jest połową pary, obok jej nazwy stoi `pair 1 of 2` albo `pair 2 of 2`. Pod nią stoją dwa wiersze o tym, co ta wartość psuje, więc wiesz, czego szukać, zanim ją wpiszesz, oraz to, które wartości wpisałyby {{< kbd "Alt+Shift+P" >}} i {{< kbd "Alt+Shift+R" >}}.
- **Ostatnią wpisaną wartość**, zwiniętą, dopóki jej nie rozwiniesz, z czterema licznikami: grafemy, punkty kodowe, bajty i jednostki UTF-16. Te cztery liczby różnią się właśnie przy wartościach, które najczęściej psują pola.
- **Sposób wpisania każdej wartości**: z klawiatury albo przez schowek, z którego ją wklejasz, i to, czy wiersz jest najpierw czyszczony, czy wartość trafia w miejsce kursora.
- **Klawisze** każdego działającego skrótu, na dole, pod nagłówkiem, który je zwija.

Nazwa albo zdanie za długie na swoje miejsce kończy się `...`. Zatrzymaj na nim wskaźnik, a obok pojawi się cały tekst. Okna, które otwiera paleta, na przykład okno wartości i okno skrótów, otwierają się obok niej, po tej stronie ekranu, po której jest na nie miejsce.

## Czy mogę wpisać tę samą wartość w wiele pól?

Tak. Wpisz ją raz skrótem {{< kbd "Alt+Shift+N" >}}, potem klikaj kolejne pola i w każdym naciśnij {{< kbd "Alt+Shift+R" >}}. Ten skrót wpisuje tę samą wartość jeszcze raz, a licznik stoi w miejscu, więc następne {{< kbd "Alt+Shift+N" >}} wpisze wartość, która jest po niej. Wiersz pod następną wartością mówi, którą wartość wpisze {{< kbd "Alt+Shift+R" >}}. Przed pierwszą wartością z paczki nie ma czego powtórzyć i paleta to mówi.

## Jak wartość trafia do pola?

Domyślnie paleta czyści bieżący wiersz pola klawiszami Home, Shift+End i Delete, a potem wpisuje wartość tak, jak robi to klawiatura, znak po znaku, w tempie, w jakim aplikacja je przyjmuje. Długa wartość pokazuje postęp w trakcie wpisywania, a {{< kbd "Escape" >}} ją zatrzymuje. Wtedy paleta mówi, ile z niej dotarło.

Odmawia, zamiast zgadywać. Nie wpisuje niczego, gdy wciśnięty jest Ctrl, Alt, Shift albo Win, bo wartość zamieniłaby się w skróty. Nie wpisuje niczego w przycisk, odnośnik ani element listy, który ma fokus. Nie czyści niczego, o czym nie wie na pewno, że jest polem tekstowym, i nigdy nie czyści terminala, gdzie te klawisze trafiają do programu, który w nim działa.

Okno działające z wyższymi uprawnieniami niż paleta, na przykład program uruchomiony jako administrator, odrzuciłoby naciśnięcia bez słowa. Dla takiego okna paleta kładzie wartość w schowku, mówi dlaczego i zostawia wklejenie Tobie. Więcej mówi [Tryb schowka](/docs/clipboard-mode/).

Edytor kodu potrafi zaskoczyć. Monaco, edytor w VS Code i na wielu stronach, otacza zaznaczenie nawiasem albo cudzysłowem, który wpisujesz, zamiast je zastąpić, więc wartość zaczynająca się od takiego znaku ląduje wokół starego tekstu. Paleta nigdy nie czyta pola, więc zaznaczenia nie widzi. Nie wpisuj wartości w zaznaczenie w edytorze kodu: ustaw karetkę w jednowierszowym ciele i pozwól palecie wyczyścić wiersz albo najpierw skasuj stary tekst.

## Jak znaleźć wartość?

Naciśnij {{< kbd "Alt+Shift+Space" >}}. Okno, które się otworzy, pokazuje każdą paczkę jako listę do rozwinięcia i w trakcie pisania przeszukuje naraz wartości wszystkich paczek. Wybranie wartości ustawia jej paczkę jako używaną, a tę wartość jako następną, więc następne naciśnięcie ją wpisze. Na górze stoją wartości ostatnio wybrane w tym oknie, z każdej paczki. Wartość, która jest połową pary, mówi obok swojej nazwy, którą połową jest, a nazwa pary znajduje obie jej wartości.

## Czy może pokazać moje paczki albo paczki zespołu?

Tak. Plik paczki w Twoim własnym folderze, `packs` obok pliku ustawień, jest pokazywany obok paczek wbudowanych, tak samo jak paczka w folderze zespołu, czyli folderze, który zespół trzyma na przykład w repozytorium testowanej aplikacji. Folder zespołu ustawiasz w oknie folderów paczek. Otwiera je **Add your own packs** na liście okna wartości albo **Pack folders** w jego nagłówku. **Choose folder** wybiera folder w oknie wyboru Twojego systemu, a możesz też upuścić folder na to okno. **Stop using** przestaje go używać, **Open** pokazuje folder w menedżerze plików, a **Create and open** za pierwszym razem tworzy Twój własny folder. Okno zapisuje folder zespołu jako jeden wiersz w `settings.toml`, który możesz też wpisać ręcznie:

```toml
[packs]
team-folder = 'C:\work\shop\qa-packs'
```

Paczka z folderu własnego zastępuje paczkę zespołu o tej samej nazwie, a paczka zespołu paczkę wbudowaną. Okno mówi, skąd jest każda paczka i co zastępuje, a paleta mówi to samo, gdy taką paczkę otwiera. Paczka z błędami nie jest wczytywana, a paczka, którą miałaby zastąpić, też nie wchodzi na jej miejsce. Foldery są czytane od nowa przy każdym otwarciu okna, więc poprawiony plik paczki widać bez restartu. Jak napisać paczkę, pokazuje strona [Własna paczka](/docs/write-a-pack/).

## Czy może zrobić wartości dla limitu długości?

Tak. **Length limit** stoi na górze okna wartości, pod nagłówkiem **Generators**. Otwiera okno, w którym wpisujesz limit podany dla pola: **At most**, **At least** albo oba, liczone w grafemach, punktach kodowych, jednostkach UTF-16 albo bajtach. Wartości pojawiają się na liście w trakcie pisania: wartość pusta oraz jedna poniżej, dokładnie na i jedna powyżej każdej granicy, z liter, ze znaków dwu-, trzy- i czterobajtowych, z emoji rodziny i jako counterstring. Każdy wiersz mówi, jak długa jest wartość i czy ta długość mieści się w limicie. **Use these values** oddaje je palecie, a skróty chodzą po nich tak samo jak po paczce.

Liczba wpisana w wyszukiwaniu okna wartości stawia ten wiersz na górze z tą liczbą jako największą długością, więc `50` i Enter to najkrótsza droga. Całe okno działa z klawiatury: Tab przechodzi między dwiema liczbami, strzałki w lewo i w prawo zmieniają jednostkę, a w górę i w dół wybierają wartość, od której zaczniesz.

W palecie każda z tych wartości nosi `inside the limit` albo `outside the limit`, a jej blok do zgłoszenia podaje komendę, która robi te same wartości, na przykład `nkb boundary --max-length 50 --unit bytes`. To są te same wartości, które wypisuje [nkb boundary](/docs/cli/boundary/), a tamta strona mówi, dlaczego rodzajów jest sześć. Paleta ich nie zapamiętuje: po ponownym uruchomieniu otwiera ostatnio używaną paczkę.

## Czy mogę ją zmniejszyć?

{{< kbd "Alt+Shift+H" >}} zwija paletę do samego nagłówka i rozwija ją z powrotem. Gdy znasz już skróty, kliknij **Shortcuts** na dole, a ich lista zwinie się pod nagłówkiem. Kolejne kliknięcie ją rozwija. Skróty działają także przy zwiniętej liście. Paleta nigdy się nie chowa i nigdy sama się nie przesuwa. Na Windows, macOS i Linuksie z X11 możesz ją zminimalizować: wartości dalej się wpisują, {{< kbd "Alt+Shift+H" >}} przywraca ją na ekran, a gdy naciśnięcie niczego nie wpisało, wraca sama, żeby pokazać powód. Kursor w obu przypadkach zostaje w Twoim polu. Jest tak wysoka, jak to, co pokazuje, a na ekranie, który jest na to za niski, kończy się na dole ekranu, nad paskiem zadań albo Dockiem: następna wartość i wiersz na dole zostają w widoku, a ostatnio wysłana wartość, oba przełączniki i lista skrótów przewijają się kółkiem myszy.

## Co pamięta?

Wybraną paczkę, to, czy jest zwinięta i czy zwinięta jest lista skrótów, gdzie stała przy każdym układzie ekranów, i Twoje skróty, w `settings.toml`. Gdy nie ma jeszcze swojego miejsca, otwiera się w prawym górnym rogu ekranu. Na Linuksie otwiera się tam za każdym razem, bo tam miejsca nie zapamiętuje. Na Windows ten plik to `%APPDATA%\Naughty Keyboard\settings.toml`, na macOS `~/Library/Application Support/Naughty Keyboard/settings.toml`, a na Linuksie `~/.config/naughty-keyboard/settings.toml`. Pliku, którego nie potrafi użyć, nie rusza i nigdy go nie nadpisuje.
