---
title: nkb boundary
command: boundary
layout: command
seoTitle: nkb boundary - wartości graniczne długości, liczb i dat
description: "nkb boundary tworzy wartości graniczne dla reguły pola: limitu długości, zakresu liczb albo zakresu dat - tuż pod granicą, na niej i tuż za nią."
lead: "Podajesz regułę, którą deklaruje pole, i dostajesz wartości, które ją testują: pustą, tuż pod granicą, dokładnie na niej i tuż za nią. Reguła mówi, jak długi może być tekst, jakie liczby przyjmuje pole albo jakie dni."
---

## Co tworzy?

Wartości dla jednej reguły naraz, jednej z trzech, które może mieć pole:

- **Jak długi może być tekst**, z `--max-length`, `--min-length` albo obiema opcjami. Dla najwyżej 50 znaków: wartość pusta, a potem wartości o długości 49, 50 i 51 w każdym z sześciu wypełnień. Długość wspólna dla dwóch granic pojawia się raz.
- **Jakie liczby przyjmuje**, z `--min-number`, `--max-number` albo obiema. Dla zakresu od 1 do 100: 0, 1, 2, 99, 100 i 101, a potem jedna liczba zapisana na inne sposoby.
- **Jakie dni przyjmuje**, z `--min-date`, `--max-date` albo obiema. Pierwszy i ostatni dzień, dni tuż obok nich, dzień, którego nie ma w kalendarzu, i jeden dzień zapisany na inne sposoby.

Paczki to listy nietypowych wartości. To polecenie odpowiada na jedno zdanie, które specyfikacja mówi o polu.

Żeby wpisać jedną z tych wartości w pole, podaj [nkb send](/docs/cli/send/) tę samą regułę i miejsce wartości w tej kolejności: `nkb send --max-length 50 --index 4` wpisuje `letters-51`.

## Dlaczego sześć wypełnień?

Bo „50 znaków” to jedna z czterech liczb, a rzadko wiadomo, którą z nich liczy aplikacja:

- `maxlength` w przeglądarce jest mierzony tak, jak [JavaScript mierzy napis](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length), w jednostkach UTF-16. Emoji to dwie.
- `varchar(n)` w PostgreSQL mieści [n znaków, nie bajtów](https://www.postgresql.org/docs/current/datatype-character.html).
- `varchar(n)` w SQL Server [liczy bajty](https://learn.microsoft.com/sql/t-sql/data-types/char-and-varchar-transact-sql), a `nvarchar(n)` pary bajtów.
- Autor specyfikacji liczy to, co widzi.

Pięćdziesiąt liter `a` to pięćdziesiąt w każdej jednostce, więc nie odróżni jednej od drugiej. Pięćdziesiąt liter dwubajtowych to pięćdziesiąt znaków i sto bajtów, pięćdziesiąt emoji to sto jednostek UTF-16, a pięćdziesiąt emoji rodziny to dla oka pięćdziesiąt znaków i dwieście pięćdziesiąt punktów kodowych. Pole, które przyjmuje pięćdziesiąt liter `a`, a odrzuca albo ucina którąś z pozostałych wartości, właśnie powiedziało, co liczy.

Żaden z tych znaków nie zmienia się w żadnej postaci normalnej Unicode, więc pole, które normalizuje tekst, nadal dostaje długość, o którą chodziło.

## Przykłady dla limitu długości

Jedna wartość na wiersz, do wklejania albo dla testu:

```console
$ nkb boundary --max-length 50 --format lines > limit-50.txt
nkb boundary: 19 values, 1500 code points, 4350 bytes
```

CSV, z czterema rozmiarami każdej wartości obok siebie:

```console
$ nkb boundary --max-length 50 --format csv
nkb boundary: 19 values, 1500 code points, 4350 bytes
id,name,value,fill,length,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,0,true,0,0,0,0
letters-49,49 x a,aaaaa...,letters,49,true,49,49,49,49
letters-50,50 x a,aaaaa...,letters,50,true,50,50,50,50
letters-51,51 x a,aaaaa...,letters,51,false,51,51,51,51
...
two-byte-50,50 x U+0142,...,two-byte,50,true,50,50,50,100
four-byte-50,50 x U+1F600,...,four-byte,50,true,50,50,100,200
cluster-50,50 x U+1F468 U+200D U+1F469 U+200D U+1F467,...,cluster,50,true,50,250,400,900
```

Limit liczony w bajtach. Każda wartość ma dokładnie tyle bajtów, ile mówi jej wiersz, z literą `a` z przodu tam, gdzie całe znaki nie dają tej liczby:

```console
$ nkb boundary --max-length 50 --unit bytes --format csv
...
two-byte-49,1 x a + 24 x U+0142,...,two-byte,49,true,25,25,25,49
two-byte-50,25 x U+0142,...,two-byte,50,true,25,25,25,50
two-byte-51,1 x a + 25 x U+0142,...,two-byte,51,false,26,26,26,51
```

## O którą jednostkę poprosić?

Zacznij bez `--unit`. Wartości są wtedy liczone tak, jak liczy człowiek, a odpowiedź aplikacji na cięższe wypełnienia pokazuje, co liczy ona.

Potem uruchom polecenie jeszcze raz, w tej jednostce. Wartość o 51 bajtach z litery dwubajtowej to jedno `a` i dwadzieścia pięć liter, więc pole, które tnie na 50 bajtach, przecina ostatnią literę w połowie. W `utf16` to samo spotyka emoji, a zostaje pół znaku: tekst, który przestaje się wyświetlać, zapis, który się nie udaje, albo błąd daleko od pola. Wartość z całych znaków aż do limitu nigdy tego nie wywoła i dlatego dopełnienie stoi z przodu.

## Jak czytać counterstring?

Przed każdą gwiazdką stoi numer jej własnego miejsca. To counterstring o długości 51:

```text
*3*5*7*9*12*15*18*21*24*27*30*33*36*39*42*45*48*51*
```

Jeśli w polu zostało `...42*45*48*51`, ostatnia gwiazdka stoi na miejscu 48 i są po niej dwa znaki, więc weszło 50. Miejsce cięcia czytasz z samego pola, bez liczenia i bez drugiego narzędzia.

Counterstring to cyfry i gwiazdki. Pole, które przyjmuje same litery, odrzuci go z tego powodu i od tego jest wypełnienie `letters`. Pole, które renderuje Markdown, może połknąć gwiazdki.

## Co, jeśli pole przyjmuje tylko adresy e-mail albo adresy stron?

Pięćdziesiąt liter `a` nie powie nic o limicie pola na adres e-mail, bo pole odrzuci je za to, że nie są adresem. `--content email` tworzy całe adresy dokładnie takiej długości, a `--content url` całe adresy stron:

```console
$ nkb boundary --max-length 50 --content email --format lines
nkb boundary: 4 values, 150 code points, 150 bytes

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com
```

Pusty wiersz to wartość pusta, a adresy mają 49, 50 i 51 znaków. Każdy jest w domenie `example.com`, [zarezerwowanej na przykłady](https://www.rfc-editor.org/rfc/rfc2606#section-3). Gdy limit ma na to miejsce, dochodzą dwa adresy z 64 i 65 znakami przed małpą, bo [standard pozwala na 64](https://www.rfc-editor.org/rfc/rfc5321#section-4.5.3.1.1). Adresy stron są podane drugi raz z literą dwubajtową w ścieżce, dla pola, które liczy bajty.

## Jak przetestować zakres liczb?

Podaj granice, które deklaruje pole, z kropką jako znakiem dziesiętnym:

```console
$ nkb boundary --min-number 1 --max-number 100 --format csv
nkb boundary: 14 values, 40 code points, 40 bytes
id,name,value,number,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,,0,0,0,0
below-min,Just under the least,0,0,false,1,1,1,1
min,The least,1,1,true,1,1,1,1
above-min,Just over the least,2,2,true,1,1,1,1
below-max,Just under the most,99,99,true,2,2,2,2
max,The most,100,100,true,3,3,3,3
above-max,Just over the most,101,101,false,3,3,3,3
negated,The other sign,\u002D100,-100,false,4,4,4,4
...
exponent,With a power of ten,1e2,100,,3,3,3,3
```

To, jak daleko jest „tuż pod granicą”, zależy od granic. Dla zakresu od 1 do 100 to jedna liczba całkowita, a dla zakresu od 0.01 do 999.99 to 0.01. Jeśli pole ma krok, podaj go, na przykład `--step 5`. Liczby obok granicy są wtedy oddalone od niej o krok, a liczbę między dwoma krokami pole powinno odrzucić, a nie zaokrąglić.

Pięć ostatnich wartości to jedna liczba, tutaj 100, zapisana z zerami z przodu, z plusem, z potęgą dziesięciu, z dodatkowym zerem po znaku dziesiętnym i z drugim znakiem dziesiętnym. Pole może je przyjąć albo odrzucić. Nie wolno mu zapisać innej liczby, na przykład 1000 zamiast `100,0`.

Dla pola, które zapisuje 0,01, a nie 0.01, dodaj `--decimal-separator comma`. Granice nadal podajesz z kropką.

## Jak przetestować zakres dat?

Podaj pierwszy i ostatni dzień, zawsze w postaci rok-miesiąc-dzień, i powiedz, jak pole zapisuje datę:

```console
$ nkb boundary --min-date 2026-01-01 --max-date 2028-12-31 --date-format dotted --format csv
nkb boundary: 15 values, 145 code points, 145 bytes
id,name,value,day,within,graphemes,code_points,utf16_units,bytes
empty,Empty value,,,,0,0,0,0
before-first,The day before the first,31.12.2025,2025-12-31,false,10,10,10,10
first,The first day,01.01.2026,2026-01-01,true,10,10,10,10
after-first,The day after the first,02.01.2026,2026-01-02,true,10,10,10,10
before-last,The day before the last,30.12.2028,2028-12-30,true,10,10,10,10
last,The last day,31.12.2028,2028-12-31,true,10,10,10,10
after-last,The day after the last,01.01.2029,2029-01-01,false,10,10,10,10
leap-day,29 February,29.02.2028,2028-02-29,true,10,10,10,10
no-such-day,A day in no calendar,29.02.2027,,false,10,10,10,10
...
end-of-day,The last second of the last day,31.12.2028 23:59:59,2028-12-31,,19,19,19,19
```

29 lutego pojawia się tylko wtedy, gdy zakres go zawiera. Pominięte tu wiersze to jeden dzień zapisany na inne sposoby: od roku, z ukośnikami, z dwiema cyframi roku i bez zer z przodu. To dzień taki jak 8 września, w którym dzień da się odczytać jako miesiąc i odwrotnie, więc pole, które je zamienia, zapisze 9 sierpnia i samo się zdradzi.

`--date-format` przyjmuje `iso` dla 2026-12-31, czyli to, co dostajesz bez tej opcji, `dotted` dla 31.12.2026, `day-first` dla 31/12/2026 i `month-first` dla 12/31/2026.

## Co obiecuje „within”?

To, co rozstrzyga podana reguła, i nic więcej: `true` to wartość, którą pole powinno przyjąć, a `false` taka, którą powinno odrzucić. Komórka jest pusta, a w JSON stoi `null`, gdy reguła tego nie mówi. Czy pole odczyta `1e2` jako 100 i czy przyjmie datę zapisaną inaczej, zależy od aplikacji.

Dla limitu długości znaczy to, że długość wartości mieści się w limicie, w podanej jednostce. Pole wymagane nadal odrzuci wartość pustą, a pole przyjmujące same litery nadal odrzuci emoji. Gdy wartość mieszcząca się w limicie zostaje odrzucona z powodu długości, to albo aplikacja liczy w innej jednostce, albo limit jest inny, niż mówi specyfikacja. Jedno i drugie warto zgłosić.
