---
title: Rozszerzenie przeglądarki
slug: rozszerzenie-przegladarki
seoTitle: Rozszerzenie z wartościami testowymi dla Chrome i Firefoksa
description: Rozszerzenie przeglądarki, które jednym skrótem wpisuje wartości testowe w pole strony WWW, podsuwa wartości pod jego limity i mówi, co pole zatrzymało.
lead: "Paczki i skróty palety w Chrome, Edge i Firefoksie. Czyta pole, w które wpisujesz, więc zna też jego limit i to, co strona powiedziała o wartości, a na życzenie sprawdza naraz wszystkie pola formularza."
---

## Co robi?

Postaw kursor w polu strony WWW i naciśnij {{< kbd "Alt+Shift+N" >}}: rozszerzenie wpisze w to pole następną wartość z paczki. Ta sama kombinacja jeszcze raz wpisze kolejną. Na macOS kombinacja to {{< kbd "Control+Shift+N" >}} w Chrome i Edge oraz {{< kbd "Option+Command+N" >}} w Firefoksie, a gdy przeglądarka zostawiła kombinację nieustawioną, panel to mówi, a jego **Set shortcuts** otwiera stronę, na której ją ustawisz. Rozszerzenie niesie katalog programów, {{< count "value" >}} wartości w {{< count "pack" >}} paczkach, i nie wymaga instalowania niczego poza przeglądarką.

Ponieważ działa wewnątrz strony, umie trzy rzeczy, których paleta nie umie:

- **Zna limity pola.** Naciśnij skrót Find a value w polu, które deklaruje maksymalną długość, a panel podsunie wartości zrobione pod tę długość: o jeden znak krótsze, równe i o jeden dłuższe, ze znaków, które ważą w bajtach różnie. Pole liczbowe albo pole daty, które deklaruje `min` i `max`, dostaje liczby albo dni wokół tych granic.
- **Mówi, co się stało.** Po wpisaniu wartości odczytuje pole i mówi, czy zatrzymało ją w całości, ucięło na limicie, przycięło czy zmieniło, i co strona o niej powiedziała, na przykład komunikat o niepoprawnym polu.
- **Sprawdza cały formularz.** Jedno kliknięcie wpisuje wartość testową w każde pole formularza i pokazuje, co każde z nich zatrzymało. [Jak to działa](#czy-może-sprawdzić-cały-formularz-naraz), jest niżej.

## Jak je zainstalować?

Ze sklepu swojej przeglądarki, a ona sama będzie je aktualizować:

- [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc)
- [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)
- [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)

Nowa wersja trafia do sklepu dopiero wtedy, gdy sklep ją sprawdzi, więc w sklepie może być jeszcze poprzednia. Każde wydanie niesie rozszerzenie także w trzech plikach:

- `nkb-extension_VERSION_chrome.zip`, dla Chrome'a {{< oldest-browser "chrome" >}} lub nowszego i dla Microsoft Edge'a. Rozpakuj go do osobnego folderu, otwórz `chrome://extensions` (w Edge `edge://extensions`), włącz tryb dewelopera i wybierz **Load unpacked** (w polskim Chrome **Załaduj rozpakowane**) z tym folderem.
- `nkb-extension_VERSION_firefox.zip`, dla Firefoksa {{< oldest-browser "firefox" >}} lub nowszego. Firefox instaluje na stałe tylko rozszerzenia podpisane przez Mozillę, więc ten plik wczytuje się jako tymczasowy dodatek, który Firefox usuwa przy zamknięciu: otwórz `about:debugging`, wybierz **Ten Firefox**, potem **Wczytaj tymczasowy dodatek** i wskaż plik zip.
- `nkb-extension_VERSION_source.tar.gz`, źródła, z których zbudowano oba pliki, z poleceniami, które budują je ponownie.

`VERSION` oznacza wersję, na przykład `0.7.0`. Pliki leżą na [stronie wydań](https://github.com/donislawdev/Naughty-Keyboard/releases), a jak je sprawdzić, mówi strona [Sprawdzanie pobranego pliku](/docs/verify-a-download/).

## Co jest w panelu bocznym?

Przycisk rozszerzenia na pasku narzędzi otwiera jego panel: panel boczny w Chrome i Edge, pasek boczny w Firefoksie. Od góry:

- **Paczka.** Jej nazwa, która otwiera Find a value. Skróty Next pack i Previous pack przechodzą po paczkach w kolejności, w jakiej mają je programy, każda od pierwszej wartości.
- **Each value.** **Insert at cursor** wpisuje wartość tam, gdzie stoi kursor, a **Replace the field** wstawia ją w miejsce tego, co pole zawiera.
- **Co skrót wpisze teraz.** Wartość, która to jest z paczki i co zwykle psuje.
- **Every field of a form at once.** **Check the form** otwiera okno, które wpisuje wartość w każde pole formularza.
- **Last sent.** Ostatnio wysłana wartość, co pole z niej zatrzymało i co powiedziała strona, z **Copy** dla wartości i dla bloku do zgłoszenia.
- **Find a value**, czyli szukanie jednej wartości we wszystkich paczkach, z wartościami wybranymi ostatnio.
- **Length limit**, **Number range** i **Date range**, pod Generators, które robią wartości testujące wpisaną regułę i podsuwają tę, którą deklaruje pole. Co robi każdy z nich, mówi [strona palety](/docs/palette/#czy-może-zrobić-wartości-dla-limitu-albo-zakresu).
- **Add your own packs**, które otwiera okno Pack folder, a w nim importujesz folder z własnymi paczkami. Otwiera je też **Pack folder** u góry. Przeglądarka najpierw pyta, czy dać rozszerzeniu pliki z tego folderu. Jej pytanie mówi o wysyłaniu, a pliki trafiają tylko do rozszerzenia, wewnątrz przeglądarki. Każdy plik jest sprawdzany regułami [`nkb lint`](/docs/cli/lint/), a rozszerzenie trzyma kopię, więc paczki zostają po zamknięciu przeglądarki.
- **Tools**, odsyłacz na dole panelu obok GitHub, Donate i About, który otwiera nad panelem dwa narzędzia palety: jedno pokazuje każdy znak wklejonego tekstu, drugie mówi, czy dwa teksty są takie same. Oba opisuje strona [Okno Tools](/docs/tools/).
- **Shortcuts**, czyli lista akcji z ich kombinacjami, i **Set shortcuts**, które otwiera stronę skrótów przeglądarki.

## Czy może sprawdzić cały formularz naraz?

Tak. Kliknij w formularz, wybierz **Check the form** w panelu bocznym i jeszcze raz kliknij **Check the form** w oknie, które się otworzy. Jeśli na tej stronie nie był jeszcze naciśnięty żaden skrót rozszerzenia, przeglądarka go tam nie wpuszcza. Okno poda wtedy skrót do naciśnięcia na stronie, a sprawdzanie zacznie się od razu po nim.

Sprawdzanie wpisuje jedną wartość testową w każde pole formularza, przechodzi do następnego tak, jak Ty klawiszem Tab, i pokazuje przy każdym polu, co zatrzymało, co mówi kontrola samej przeglądarki i co powiedziała strona. Wartości są dobrane do pól: pole z limitem długości dostaje wartość tuż ponad limit, pole liczby albo daty kłopotliwą liczbę lub datę, a pole e-mail kłopotliwy adres. Nie ma wśród nich wartości z paczek oznaczonych jako obraźliwe. Gdy kursor nie stoi w żadnym formularzu, sprawdzanie bierze pola widoczne na stronie.

- **Wysyłanie jest zablokowane.** W trakcie sprawdzania rozszerzenie nie pozwala wysłać formularza i mówi, ile razy strona próbowała. Strony, która wysyła dane własnym kodem, na przykład zapisuje każde pole zaraz po wyjściu z niego, nie da się zablokować.
- **Next values** sprawdza formularz jeszcze raz innymi wartościami, zawsze w tej samej kolejności. **Same values** powtarza sprawdzenie z tymi samymi, na przykład po poprawce.
- **Put back** wpisuje z powrotem to, co pola zawierały przed sprawdzeniem. Działa do przeładowania albo opuszczenia strony i nie obejmuje pól hasła, których rozszerzenie nigdy nie czyta.
- **Copy** daje całą listę jako tekst do zgłoszenia.
- **Pola, których nie rusza, liczy.** Pola wyboru, listy, pola plików oraz pola tylko do odczytu, wyłączone albo niewidoczne zostają takie, jakie były. Jedno sprawdzenie obejmuje najwyżej 100 pól.

## Jakich skrótów używa?

Liter palety, z `Alt+Shift` na Windows i Linuksie. To przeglądarka decyduje, jaką kombinację dostaje rozszerzenie, więc tabele niżej pokazują to, o co rozszerzenie prosi. Każdą możesz zmienić na stronie skrótów przeglądarki: `chrome://extensions/shortcuts` w Chrome (w Edge `edge://extensions/shortcuts`), a w Firefoksie stronę skrótów otwiera menu pod kołem zębatym na `about:addons`.

### Chrome i Edge

Rozszerzenie może poprosić Chrome'a i Edge'a o cztery kombinacje, więc prosi o te cztery, które tester naciska najczęściej. Na Windows i Linuksie przeglądarka może zostawić je nieustawione, bo `Alt+Shift+N`, `P`, `R` i `B` to tam jej własne skróty. Na macOS rozszerzenie używa `Control+Shift`, bo Chrome nie przyjmuje kombinacji z `Command` i `Option` naraz, a `Option+Shift` wpisuje na Macu znaki.

{{< extension-shortcuts "chrome" >}}

### Firefox

Firefox daje rozszerzeniu każdą kombinację, o którą prosi. Na Windows i Linuksie `Alt+Shift` z literą może jednak otwierać menu samego Firefoksa, a to, które litery, zależy od języka przeglądarki: `N` po angielsku jest wolne, a po polsku otwiera menu Narzędzia. Dlatego przy instalacji i przy aktualizacji rozszerzenie bierze drugą kombinację z tabeli wszędzie tam, gdzie pierwszą zajmuje menu. Skrótu, który ustawisz samodzielnie, nigdy nie zmienia. Jeśli później przełączysz Firefoksa na inny język, panel wymieni skróty, które otwierają menu, a pod nimi będzie przycisk **Set shortcuts**. Na macOS pole tekstowe samo reaguje na `Control+Shift`, więc tam rozszerzenie używa kombinacji palety, `Option+Command` i litery, a `Option+Command+F` i `Z` Firefox zostawia dla siebie.

{{< extension-shortcuts "firefox" >}}

Akcja oznaczona jako jeszcze niedostępna nic nie robi po naciśnięciu jej kombinacji, a panel to mówi.

## Co czyta i co zachowuje?

Co czyta, słowami, których musi się trzymać (po angielsku, tak jak w README):

> The extension reads only the field you are typing into, or, when you click Check the form, the fields of that form, and only when you press one of its shortcuts or click its panel: what the page declares about a field (its kind, its limits, its label), what the field holds just before and after a value goes in, and what the page then says about it. Where the field is in no form, Check the form takes the fields you can see on the page. What the fields held before the check stays in that page, so that Put back can type it again. It never reads any other field, the text of the page, cookies, or the address past its path, and it never reads what a password field holds. Nothing it reads leaves your browser: it connects to no server, and it writes to the clipboard only when you click Copy or ask for the report block.

Po polsku: rozszerzenie czyta tylko pole, w które wpisujesz, albo, gdy klikniesz Check the form, pola tego formularza, i tylko wtedy, gdy naciśniesz jeden z jego skrótów albo klikniesz jego panel. Czyta to, co strona deklaruje o polu (rodzaj, limity, etykietę), co pole zawiera tuż przed wpisaniem wartości i tuż po nim oraz co strona potem o niej mówi. Gdy pole nie należy do żadnego formularza, Check the form bierze pola widoczne na stronie. To, co pola zawierały przed sprawdzeniem, zostaje w tej stronie, żeby Put back mogło to wpisać z powrotem. Nigdy nie czyta żadnego innego pola, tekstu strony, ciasteczek ani adresu poza jego ścieżką i nigdy nie czyta zawartości pola hasła. Nic z tego, co przeczyta, nie opuszcza przeglądarki: nie łączy się z żadnym serwerem, a schowek zapisuje tylko wtedy, gdy klikniesz Copy albo poprosisz o blok do zgłoszenia.

Okno Tools pracuje na tekście, który do niego wpiszesz albo wkleisz. Wklejony tekst oddaje rozszerzeniu przeglądarka razem z wklejeniem, a samo rozszerzenie nie ma jak odczytać schowka.

Co zachowuje i jak długo, mówi strona [Prywatność](/privacy/), a co pilnuje każdej części tej obietnicy, strona [Bezpieczeństwo](/security/).

## O co prosi przeglądarkę?

{{< extension-permissions >}}

## Gdzie kończy się jego zasięg?

- **Na stronie z przodu.** Działa na stronie z przodu, po tym, jak naciśniesz tam jeden z jego skrótów. Tyle przeglądarka pozwala mu bez pytania o każdą witrynę.
- **Na ramkach z innej witryny.** Pole w ramce, która pochodzi z innej witryny, jest poza jego zasięgiem, a panel nazywa tę witrynę.
- **Na stronach samej przeglądarki i sklepach.** Przeglądarki nie wpuszczają żadnego rozszerzenia do swoich ustawień, strony nowej karty ani sklepów z dodatkami.
- **Na tym, co zatrzymało pole hasła.** W polu hasła wpisuje, ale nigdy nie odczytuje, co pole zawiera, więc nie powie, czy pole zatrzymało wartość.
