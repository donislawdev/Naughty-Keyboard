---
title: Uczciwe ograniczenia
slug: ograniczenia
seoTitle: Uczciwe ograniczenia - czego program jeszcze nie robi
description: "Gdzie Naughty Keyboard się kończy: wpisywanie ma warunki w każdym systemie, Linux zmierzono na jednym, wybór folderu jest systemowy, format nie jest stały."
lead: "Narzędzie, które po cichu robi mniej, niż się wydaje, jest gorsze od takiego, które to mówi. Oto, czego jeszcze nie robi."
---

## Czy wpisuje w inne okna wszędzie?

Na Windows, macOS i Linuksie wpisuje, a każdy system najpierw czegoś wymaga. Windows nie wymaga niczego. Na macOS program, który wpisuje, czyli `nkb` uruchomiony z terminala albo paleta, potrzebuje uprawnienia dostępności (Accessibility). Bez niego `nkb send` mówi, co włączyć, niczego nie wysyła i kończy się kodem 4, a paleta kładzie wartości w schowku. Na Linuksie pod X11 potrzebny jest lokalny wyświetlacz. Pod Waylandem potrzebny jest demon IBus, przez który idzie tekst, a `--clear` i skróty palety potrzebują zgody pulpitu, o którą pulpit pyta w osobnym oknie za pierwszym razem.

Tam, gdzie system nie ma sposobu, `nkb send` to mówi i kończy się kodem 4, a wartość trafia do pola przez schowek, przyciskami Copy palety i jej przełącznikiem schowka. Wiersz poleceń i narzędzia do paczek, `packs`, `show`, `emit`, `lint`, `fmt` i `new-pack`, nie dotykają systemu i działają wszędzie.

## Czy sprawdzono to na każdym pulpicie Linuksa?

Nie. Zmierzono to tylko na Ubuntu 26.04: GNOME 50 na Waylandzie i X11 z openbox i xfwm4. KDE i inne pulpity nie były sprawdzane. Pod Waylandem `nkb send` przekazuje tekst metodzie wprowadzania i nie umie powiedzieć, czy jakieś pole miało fokus. Pod X11 program, który czyta klawisze przez metodę wprowadzania, na przykład xterm z IBus, może zgubić koniec długiego ciągu znaków, których układ klawiatury nie ma. Pod Waylandem taki program, który działa przez XWayland, może też zgubić doklejane akcenty, łącznik wewnątrz sekwencji emoji i koniec długiej wartości, więc sprawdź pole. Na Linuksie paleta nie pamięta, gdzie stała, a pod X11 jej okno skrótów nie nagra kombinacji.

## Czy system może zmienić to, co zostało wpisane?

Na macOS tak. Podstawienia tekstu w systemie mogą zamienić wpisaną wartość w inną, a paleta i `nkb send` mówią o tym, gdy włączone podstawienie mogło zadziałać na właśnie tę wartość.

## Czy emoji docierają do każdej aplikacji?

Na Windows nie. Tam program, który wpisuje tekst, wysyła znak spoza podstawowej płaszczyzny Unicode, na przykład większość emoji, w dwóch połówkach. Zwykłe pola Windows i Edge składają połówki z powrotem. Aplikacje zbudowane na winit, bibliotece okien, której używa wiele programów w Ruście, w tym tych zrobionych w Slincie, gubią taki znak, więc wartość z emoji dociera bez nich. `nkb send` i paleta nie widzą tego z zewnątrz, więc sprawdź pole. Na macOS i Linuksie te aplikacje dostają całą wartość.

## Co robią tabulator i złamanie linii w wartości?

To, co klawisze. Na Windows, macOS i X11 tabulator jest naciskany jako klawisz Tab, a znak nowej linii jako Enter, tak jak pisze je klawiatura. W polu wielowierszowym znak nowej linii zaczyna nowy wiersz. W polu jednowierszowym może wysłać formularz, a tabulator może przenieść fokus do następnej kontrolki, więc reszta wartości trafia tam. Powrót karetki jest wpisywany jako znak, który większość pól pomija, więc CR LF daje jedno złamanie linii, a na macOS dwa. Pod Waylandem wartość trafia do metody wprowadzania w całości, więc tabulator i znak nowej linii przychodzą jako znaki.

## Co dzieje się z innymi znakami sterującymi w wartości?

Są wpisywane jako znaki, a resztę rozstrzyga pole. Wiele pól na Windows, macOS i X11 pomija znak ESC i znak Backspace, a w WinForms i na macOS znak Backspace działa jak klawisz Backspace i kasuje literę przed sobą. Terminale i pola pod Waylandem je zachowują, podobnie jak rozszerzenie przeglądarki na stronie. Unicode'owy separator wierszy dociera do większości pól bez zmian. `nkb send` i paleta nie widzą tego z zewnątrz, więc sprawdź pole.

## Czy trzymany klawisz może zmienić wartość?

Na macOS nadal może, w jednym rodzaju aplikacji. Command, Control albo Option trzymany w trakcie wpisywania wstrzymuje wysyłkę, ale klawisz wciśnięty w środku wysyłki system pokazuje programowi dopiero po chwili, a znaki wpisane w tym czasie wchodzą pod nim. Safari, Chrome, Firefox i TextEdit czytają modyfikatory każdego klawisza i wpisują te znaki takimi, jakie są. Aplikacja, która sama śledzi klawisze modyfikatorów, na przykład zbudowana na winit, bierze je za swoje skróty: pod Commandem `a` zaznacza wszystko, a reszta wartości to zastępuje.

## Czy mogę wczytać własne paczki?

Tak, z własnego folderu i z folderu zespołu, w palecie i w wierszu poleceń - jak, mówi [strona o palecie](/docs/palette/). Okno folderów paczek wybiera folder zespołu w oknie wyboru Twojego systemu. Na Windows i macOS to okno działa wewnątrz palety, jak w każdym programie, więc wczytuje dodatki, które inne programy dokładają do przeglądarki plików, na przykład dyski w chmurze, a one mogą łączyć się z siecią, gdy okno jest otwarte. Jego pole ścieżki samo kopiuje i wkleja. Upuszczenie folderu na okno omija jedno i drugie, z wyjątkiem palety uruchomionej jako administrator, na którą Windows nie pozwala niczego upuścić programowi ze zwykłymi uprawnieniami. Na macOS folder zespołu w Dokumentach, na Biurku albo w Pobranych sprawia, że system raz pyta, czy Naughty Keyboard może go czytać.

## Czy format paczki jest stabilny?

Jeszcze nie. Kolejne wydanie może jeszcze zmienić pole, a jego notatki powiedzą jak. `nkb lint` mówi to przy każdym uruchomieniu, a `nkb lint --explain` wypisuje każdą regułę formatu i to, które z nich ta wersja programu sprawdza.

## Czy mówi mi, czy moja aplikacja sobie poradziła?

Programy nie. Wpisują wartość i nie czytają tego, co pokazuje okno, tylko nazwę jego programu i rodzaj kontrolki, która ma klawiaturę. Czy aplikacja sobie poradziła, oceniasz Ty. Oznaczania wyniku osobną kombinacją jeszcze nie ma, więc zapisem jest blok do zgłoszenia. Na stronie WWW [rozszerzenie przeglądarki](/docs/browser-extension/) czyta jednak to jedno pole, w które wpisało wartość, więc mówi, co pole zatrzymało i co powiedziała strona.

## Czy rozszerzenie przeglądarki sięga do każdej strony?

Nie. Działa na stronie z przodu, po tym, jak naciśniesz tam jeden z jego skrótów, bo tyle przeglądarka pozwala mu bez pytania o każdą witrynę. Pole w ramce z innej witryny jest poza jego zasięgiem, a panel nazywa tę witrynę. Przeglądarki nie wpuszczają żadnego rozszerzenia na swoje własne strony ani do swoich sklepów. W polu hasła rozszerzenie wpisuje, ale nigdy nie odczytuje, co pole zatrzymało.

## Czy wpisze w cokolwiek?

Nie, i to celowo. `nkb send` i paleta odmawiają okna działającego z wyższymi uprawnieniami niż one same, bo Windows odrzuciłby naciśnięcia bez słowa, i kontrolki, w której klawisze działałyby na kontrolkę, a nie na tekst, takiej jak przycisk albo element listy. Gdy nie potrafią rozpoznać, jaka kontrolka ma fokus, wysyłają.

## Jak duży jest katalog?

Paczki: {{< count "pack" >}}, wartości: {{< count "value" >}}, wybrane jako te, których przeoczenie kosztuje najwięcej. To początek, a nie pełna lista czegokolwiek. [Zaproponuj wartość](https://github.com/donislawdev/Naughty-Keyboard/issues/new?template=suggest_value.yml), która kiedyś kosztowała Cię popołudnie.
