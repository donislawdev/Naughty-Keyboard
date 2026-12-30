---
title: Prywatność
slug: prywatnosc
seoTitle: Prywatność - co Naughty Keyboard czyta, zachowuje i wysyła
description: Naughty Keyboard nie ma konta, serwera ani telemetrii. Co czytają programy, rozszerzenie przeglądarki i ta strona, co zachowują i jak długo.
lead: "Naughty Keyboard nie zbiera o Tobie niczego. Nie ma konta, telemetrii ani serwera tego projektu. Ta strona mówi, co czytają programy, rozszerzenie przeglądarki i ta strona WWW oraz co zostaje na Twoim komputerze."
---

## Czy zbiera jakiekolwiek dane?

Nie. Ani programy, ani rozszerzenie przeglądarki niczego nigdzie nie wysyłają: nie otwierają połączenia sieciowego, nie sprawdzają aktualizacji i nie mają konta. Ten projekt nie ma serwera, który mógłby cokolwiek odebrać. Odsyłacze GitHub i Donate w nagłówku palety i na dole panelu rozszerzenia otwierają te strony w przeglądarce dopiero po kliknięciu, a tamte witryny mają własne zasady prywatności. To, co czytają, zostaje na Twoim komputerze, a to niewiele, co zachowują, leży w plikach i w pamięci przeglądarki, które możesz obejrzeć i usunąć.

## Co czytają programy?

Paleta, `nkb-gui`, i wiersz poleceń, `nkb`, wpisują wartość w pole, w którym jest klawiatura. Zanim wartość pójdzie, czytają o tym polu tyle, żeby powiedzieć, dokąd trafiła: jakim rodzajem kontrolki jest, do jakiego programu należy i, na Windows, czy ten program działa z wyższymi uprawnieniami niż one. Nigdy nie czytają tytułu okna, tekstu kontrolki ani tego, co zawiera pole. Testy, które trzymają te odczyty na liście, wymienia strona [Bezpieczeństwo](/security/).

## Co zachowują programy?

- **Ustawienia.** Paleta trzyma plik `settings.toml` w Twoim folderze konfiguracji: paczkę, na której była, miejsce na ekranach, to, czy była zwinięta i czy zamknięto jej powitanie, sposób, w jaki wartość spotyka pole, Twoje skróty, folder zespołu, język okien, zgodę dla asystentów AI i wartości wybrane ostatnio w Find a value, po ich nazwach w katalogu. Nigdy samej wartości, tytułu okna ani tego, co zawierało pole. Gdzie leży ten plik, mówi strona [palety](/docs/palette/).
- **Trzy liczby na potrzeby jednego komunikatu.** W tym samym pliku paleta liczy, ile wartości wpisała i przez ile dni, oraz pamięta datę ostatniego z nich. Po 1000 wartości w 10 różnych dniach pyta jeden raz, czy chcesz wesprzeć projekt, a potem usuwa te trzy liczby z pliku i przestaje liczyć. Nigdzie ich nie wysyła.
- **Pod Waylandem** mały plik w folderze stanu z odpowiedzią pulpitu na pytanie, czy paleta może naciskać klawisze, oraz plik pulpitu, którego pulpit wymaga, zanim zaproponuje programowi skróty, zapisywany dopiero po kliknięciu przycisku.
- **Pliki, o które prosisz.** `nkb new-pack` zapisuje paczkę, którą nazwiesz, a `nkb fmt` plik, który mu podasz. Okno Pack folders tworzy Twój folder paczek, gdy klikniesz Create and open.

Nie prowadzą historii tego, co wpisały ani gdzie.

## Co dostaje asystent AI?

Nic, dopóki nie pozwolisz na to przez `nkb mcp allow` albo w ustawieniach palety i nie połączysz aplikacji przez [`nkb mcp`](/docs/ai-assistants/). Wtedy aplikacja z asystentem uruchamia `nkb` na Twoim komputerze i zadaje mu pytania. `nkb` czyta te pytania, razem z tekstem, który każesz asystentowi obejrzeć albo porównać, i odpowiada z wbudowanych paczek. Nigdy nie pokazuje Twoich własnych paczek ani paczek zespołu i niczego nie zachowuje. Za każdym razem, gdy asystent użyje narzędzia, `nkb` wypisuje jeden wiersz, z nazwą narzędzia i nigdy z oglądanym tekstem, a aplikacja może zachować te wiersze w swoim dzienniku.

Samo `nkb` nadal nie otwiera połączenia sieciowego, ale aplikacja tak. To, co mówisz asystentowi, i to, co odpowie mu `nkb`, trafia do dostawcy asystenta, na zasadach prywatności tego dostawcy.

## Co czyta rozszerzenie przeglądarki?

Słowami, których musi się trzymać (po angielsku, tak jak w README):

> The extension reads only the field you are typing into, or, when you click Check the form, the fields of that form, and only when you press one of its shortcuts or click its panel: what the page declares about a field (its kind, its limits, its label), what the field holds just before and after a value goes in, and what the page then says about it. Where the field is in no form, Check the form takes the fields you can see on the page. What the fields held before the check stays in that page, so that Put back can type it again. It never reads any other field, the text of the page, cookies, or the address past its path, and it never reads what a password field holds. Nothing it reads leaves your browser: it connects to no server, and it writes to the clipboard only when you click Copy or ask for the report block.

Po polsku: rozszerzenie czyta tylko pole, w które wpisujesz, albo, gdy klikniesz Check the form, pola tego formularza, i tylko wtedy, gdy naciśniesz jeden z jego skrótów albo klikniesz jego panel. Czyta to, co strona deklaruje o polu (rodzaj, limity, etykietę), co pole zawiera tuż przed wpisaniem wartości i tuż po nim oraz co strona potem o niej mówi. Gdy pole nie należy do żadnego formularza, Check the form bierze pola widoczne na stronie. To, co pola zawierały przed sprawdzeniem, zostaje w tej stronie, żeby Put back mogło to wpisać z powrotem. Nigdy nie czyta żadnego innego pola, tekstu strony, ciasteczek ani adresu poza jego ścieżką i nigdy nie czyta zawartości pola hasła. Nic z tego, co przeczyta, nie opuszcza przeglądarki: nie łączy się z żadnym serwerem, a schowek zapisuje tylko wtedy, gdy klikniesz Copy albo poprosisz o blok do zgłoszenia.

Okno Tools pracuje na tekście, który do niego wpiszesz albo wkleisz. Wklejony tekst oddaje rozszerzeniu przeglądarka razem z wklejeniem, a samo rozszerzenie nie ma jak odczytać schowka.

## Co zachowuje rozszerzenie przeglądarki?

Wszystko, co zachowuje, leży w pamięci przeglądarki przeznaczonej dla tego rozszerzenia, której żadna strona WWW nie przeczyta:

- **Do usunięcia rozszerzenia:** jego ustawienia, czyli paczka, sposób, w jaki wartość spotyka pole, i wartości wybrane ostatnio w Find a value, oraz kopia paczek zaimportowanych z folderu.
- **Do zamknięcia przeglądarki:** miejsce w paczce i ostatnio wysłana wartość z jej blokiem do zgłoszenia. Blok nazywa stronę, na którą poszła wartość, adresem przyciętym do witryny i ścieżki, oraz pole, jego etykietą. Tak samo długo zostaje ostatnie sprawdzenie formularza, w postaci listy, którą widzisz: strona i jej pola, nazwane w ten sam sposób, wartość wpisana w każde z nich i jej wynik.
- **Do opuszczenia strony:** to, co pola formularza zawierały przed sprawdzeniem, żeby **Put back** mogło wpisać to z powrotem. Zostaje w tej stronie, nie jest nigdzie zapisywane i nigdy nie obejmuje hasła.

Tego, co jest w polach okna Tools, rozszerzenie nie zachowuje wcale: tekst znika razem z zamknięciem panelu. Usunięcie rozszerzenia usuwa całą resztę. W Firefoksie rozszerzenie deklaruje też, w sposób, o który prosi Firefox, że nie zbiera żadnych danych. Sposób, w jaki używa tego, co czyta, jest zgodny z zasadami Chrome Web Store User Data Policy, w tym z wymaganiami Limited Use: dane służą wyłącznie jedynemu celowi rozszerzenia i nie trafiają do nikogo. Każde uprawnienie, o które prosi, i powód wymienia strona [Rozszerzenie przeglądarki](/docs/browser-extension/).

## A schowek?

Programy i rozszerzenie zapisują schowek tylko wtedy, gdy o to poprosisz: blok do zgłoszenia, tryb schowka palety i przyciski Copy. Jedyne miejsce w programach, które go czyta, to pole okna Tools palety, gdy do niego wklejasz. Rozszerzenie nie ma uprawnienia do odczytu schowka. Gdy wklejasz do pola jego okna Tools, przeglądarka daje mu ten jeden tekst, tak jak każdej stronie.

## Co zbiera ta strona WWW?

Strona nie ustawia ciasteczek i nie ładuje niczego z innej witryny. Skrypt działa tylko tam, gdzie jest [narzędzie](/tools/), na przykład wykrywacz niewidocznych znaków. Sprawdza tekst w Twojej przeglądarce, nigdzie go nie wysyła i nie zapisuje, a strona każe przeglądarce odrzucać każde połączenie, więc nie mógłby go wysłać.

Stronę serwuje GitHub Pages, a GitHub zapisuje adres IP każdej wizyty ze względów bezpieczeństwa, jak mówi [jego dokumentacja GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages). Ten zapis należy do GitHuba i obejmuje go [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement). Odnośniki do GitHuba i do strony wsparcia prowadzą na inne witryny, z ich własnymi zasadami.

## Kogo zapytać?

Otwórz [zgłoszenie](https://github.com/donislawdev/Naughty-Keyboard/issues) w repozytorium albo, jeśli wolisz nie pisać publicznie, wyślij [prywatne zgłoszenie](https://github.com/donislawdev/Naughty-Keyboard/security/advisories/new).

## Kiedy ta strona się zmienia?

Gdy program albo rozszerzenie zacznie czytać albo zachowywać coś, czego dziś nie czyta ani nie zachowuje, ta strona zmienia się w tej samej zmianie kodu. Strona jest plikiem w repozytorium, więc [jej historia](https://github.com/donislawdev/Naughty-Keyboard/commits/main/web/content/pl/privacy.md) pokazuje każdą zmianę z datą.
