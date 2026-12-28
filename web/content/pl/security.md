---
title: Bezpieczeństwo
slug: bezpieczenstwo
seoTitle: Bezpieczeństwo - co czyta, co zapisuje i jak to sprawdzić
description: Naughty Keyboard pisze w oknie, na które patrzysz. Co czyta, żeby to zrobić, czego nie czyta nigdy, gdzie zapisuje i jakie testy pilnują każdej obietnicy.
lead: "Naughty Keyboard wpisuje tekst w okno, na które patrzysz. To jest cały produkt. Wszystko niżej wynika z tego zdania."
---

## Co czyta?

Na Windows, zanim wyśle wartość, czyta rodzaj kontrolki, która ma fokus klawiatury, z zamkniętej listy właściwości, nazwę pliku programu, do którego należy okno, nigdy jego tytuł, i jedną liczbę: czy ten program działa z wyższymi uprawnieniami niż on sam. Nie czyta tytułu, tekstu ani wartości żadnej kontrolki i nie śledzi, które okno wychodzi na wierzch. Testy `field_reads_only_kinds` i `program_reads_only_its_name` trzymają te odczyty w liście, więc nowy odczyt zatrzymuje budowanie, dopóki ktoś świadomie nie zmieni listy. Na macOS i Linuksie czyta rodzaj kontrolki, która ma fokus klawiatury, przez interfejs dostępności systemu, z zamkniętej listy, nigdy tytuł, tekst ani wartość żadnej kontrolki. Testy `ax_reads_only_kinds` i `atspi_reads_only_kinds` trzymają te odczyty w liście tak samo.

## Jakie klawisze wysyła?

Znaki wartości i nic więcej. Jedyny wyjątek to wyczyszczenie wiersza przed wpisaniem klawiszami Home, Shift+End i Delete, które paleta robi domyślnie, a `nkb send` tylko z `--clear`. Test `keystrokes_have_named_doors` nie przechodzi, jeśli wywołanie wysyłające klawisze pojawi się gdziekolwiek poza miejscami, które nazywa. Pod Waylandem te trzy klawisze idą przez portal zdalnego pulpitu, więc pulpit pyta raz, w osobnym oknie, czy ten program może naciskać klawisze. Odpowiedź jest zapisana w małym pliku w Twoim folderze stanu, a sesja z portalem jest otwarta tylko na czas czyszczenia wiersza.

## Kiedy odmawia?

Tam, gdzie klawisze by przepadły albo zostały źle odczytane. Okno działające z wyższymi uprawnieniami odrzuciłoby je bez słowa, więc dla takiego okna paleta używa schowka. Nie wysyła niczego, gdy wciśnięty jest Ctrl, Alt, Shift albo Win, żeby wartość nie zamieniła się w skróty, ani gdy fokus jest na przycisku, odnośniku albo elemencie listy. Gdy nie potrafi rozpoznać, co ma fokus, wysyła i mówi o tym.

## Czy używa schowka?

Tylko po Twoim naciśnięciu albo kliknięciu. Zapisuje do niego w trzech miejscach: blok do zgłoszenia, tryb schowka i przyciski Copy palety. Czyta go w jednym: w polu [okna Tools](/docs/tools/), gdy do tego pola wklejasz. Nigdy nie wkleja za Ciebie do innego programu. Test `clipboard_has_named_doors` nazywa te miejsca.

## Czy instaluje hak klawiatury?

Nie. Skróty rejestruje systemowym wywołaniem do skrótów globalnych, na X11 przechwyceniem klawisza, a pod Waylandem przez portal skrótów globalnych pulpitu, i każde z nich mówi mu tylko tyle, że naciśnięto jedną z jego własnych kombinacji. Przy wysyłaniu pyta system, czy wciśnięte są Ctrl, Alt, Shift, Win i Escape i czy klawisze, które właśnie wysłał, dotarły, i nic więcej o klawiaturze.

Pod Waylandem jedna rzecz jest inna. Żeby przekazać tekst do pola, `nkb send` i paleta robią własny, mały silnik metody wprowadzania aktywnym na czas wysyłania, bo tak pulpit przyjmuje tekst do pola. Każdy klawisz, który w tym czasie naciskasz, przechodzi przez ten silnik i wraca do aplikacji bez zmian, z dwoma wyjątkami: Escape, który przerywa wysyłanie i zostaje zabrany, oraz, w czasie czyszczenia wiersza, jedyny klawisz, który program właśnie wysłał, zabierany, gdy trzymany jest modyfikator. Silnik istnieje tylko tak długo, jak program. Jeśli wysyłanie zostanie zabite, pulpit zostaje bez silnika i raz przełączasz źródło wprowadzania.

## Czy potrzebuje uprawnień administratora?

Nie. Programy nie mają manifestu, który by o nie prosił, i żaden z nich sam nie podnosi swoich uprawnień.

## Czy łączy się z internetem?

Nie. Bez telemetrii, bez sprawdzania aktualizacji, nic nie jest pobierane w trakcie działania. Test `nothing_reaches_the_network` czyta źródła każdego pakietu i widoku i nie przechodzi przy gnieździe sieciowym, zapytaniu DNS, kliencie HTTP albo zależności zakazanej jako klient sieciowy. Test `links_nothing_off_the_machine` czyta tabelę importów obu zbudowanych programów i nie przechodzi, jeśli którykolwiek łączy się z biblioteką sieciową. Na Linuksie biblioteka graficzna palety rozmawia z serwerem X i sesyjną szyną D-Bus wskazanymi przez Twój pulpit. To gniazda na tym komputerze, chyba że pulpit ustawiono tak, żeby sięgał do nich przez sieć. Własne połączenia programów z serwerem X, szyną sesji, demonem IBus i szyną dostępności są zawsze z plikiem gniazda na tym komputerze, a adres, który wskazuje sieciowe, jest odrzucany.

## Gdzie zapisuje?

Ustawienia palety trafiają do `settings.toml` w Twoim folderze konfiguracji, zapisywanego przez plik tymczasowy. `nkb new-pack` zapisuje jeden plik w bieżącym folderze i nigdy nie nadpisuje istniejącego. `nkb fmt` przepisuje tylko plik, który dostał, a gdy zmiana zmieniłaby wartość, odmawia i nic nie zapisuje. Pod Waylandem paleta zapisuje też zgodę portalu w małym pliku w Twoim folderze stanu, a wpis pulpitu, którego pulpit potrzebuje, zanim zaoferuje programowi skróty, zapisuje dopiero po kliknięciu przycisku do tego. Drugi przycisk go zabiera.

## Czy kod `unsafe` jest odizolowany?

Tak. Obszar roboczy zakazuje `unsafe`, a `nkb-sys`, pakiet, który woła system operacyjny, jest jedynym, w którym taki kod się kompiluje. Test `unsafe_lives_here_only` nie przechodzi, jeśli inny pakiet dostanie to prawo.

## A rozszerzenie przeglądarki?

Wpisuje w pole, w którym jesteś, na stronie z przodu, po tym, jak naciśniesz tam jeden z jego skrótów, i czyta tylko to pole. Gdy klikniesz **Check the form** w jego panelu, robi to samo z każdym polem tego formularza i do końca sprawdzania nie pozwala przeglądarce go wysłać. Jego skrypty na stronie mogą sięgać wyłącznie po te elementy strony, które wymienia zamknięta lista w jego budowie, a budowa zatrzymuje się na każdym innym. Jego własne strony nie sięgają po nic poza plikami rozszerzenia, a budowa zatrzymuje się na skrypcie, który nazywa jakąkolwiek drogę do sieci. Przyjmuje wiadomości tylko od własnych stron, więc żadna strona WWW ani inne rozszerzenie nie może nim sterować. Nie prosi o dostęp do żadnej witryny na stałe. Każde uprawnienie, o które prosi, i powód wymienia strona [Rozszerzenie przeglądarki](/docs/browser-extension/), a co trzyma i jak długo, strona [Prywatność](/privacy/).

## A asystenci AI?

Aplikacja z asystentem, którą połączysz przez [`nkb mcp`](/docs/ai-assistants/), dostaje wbudowane paczki i odpowiedzi o tekście, który sama przyśle, i nic więcej, a i to dopiero wtedy, gdy na to pozwolisz przez `nkb mcp allow` albo w ustawieniach palety. Gdy pliku ustawień nie da się odczytać, odpowiedź brzmi nie. Polecenie nie nasłuchuje na żadnym porcie, nie zapisuje plików i nie otwiera pliku, który wskaże asystent. Wpisywania w okna i schowka nie ma wśród jego narzędzi, więc tekst, który asystent gdzieś przeczyta, nie sprawi, że Naughty Keyboard zrobi coś dla autora tego tekstu. Test `every_command_has_a_tool_for_an_assistant_or_a_reason_why_not` wymienia, co daje asystentowi każde polecenie i czemu `nkb send` nie daje niczego.

## Jak zgłosić problem z bezpieczeństwem?

Prywatnie, przez [prywatne zgłaszanie podatności na GitHubie](https://github.com/donislawdev/Naughty-Keyboard/security/advisories/new), a nie w publicznym zgłoszeniu. [SECURITY.md](https://github.com/donislawdev/Naughty-Keyboard/blob/main/SECURITY.md) mówi po angielsku, co jest w zakresie i co dołączyć. Program, który pisze w oknie na wierzchu, to sam produkt, więc zgłoszenie musi pokazać, że pisze w oknie, którego nikt nie wybrał, wysyła klawisze, o których mówi, że ich nie wysyła, albo czyta więcej, niż mówi, że czyta.

## Skąd wiem, że pobrany plik jest prawdziwy?

[Weryfikacja pobrania](/docs/verify-a-download/) ma polecenia, odciski certyfikatów podpisujących i mówi, czego dowodzi każde sprawdzenie.
