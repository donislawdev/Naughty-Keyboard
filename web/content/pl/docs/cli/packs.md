---
title: nkb packs
command: packs
layout: command
seoTitle: nkb packs - lista paczek wartości testowych
description: nkb packs wypisuje każdą paczkę wartości testowych, którą program może zaoferować, liczbę jej wartości oraz to, które źródła paczek przeczytał, a których nie.
lead: "Wypisuje paczki, które ta wersja programu może zaoferować, z liczbą wartości w każdej z nich."
---

## Co wypisuje?

Jeden wiersz na paczkę: jej nazwę do wpisania, liczbę wartości i tytuł. Potem wiersz, który je wszystkie liczy, a potem to, skąd paczki pochodzą. Lista z jednego źródła wygląda dokładnie tak samo jak pełna, więc każde uruchomienie mówi też, które źródła zostały przeczytane, a które nie.

```console
$ nkb packs
whitespace                12 values  Whitespace
unicode-text              12 values  Unicode and text
length-bombs              12 values  Length bombs
magic-values              12 values  Magic values
numbers-extreme           12 values  Extreme numbers
dates-impossible          12 values  Impossible dates
export-breakers           12 values  Export breakers
locale-pl                  6 values  Polish locale
filenames-paths           28 values  File names and paths
look-alike-pairs          12 values  Look-alike pairs
emoji-complex             12 values  Complex emoji
encoding-mojibake         11 values  Encoding and mojibake
pasted-from-word          12 values  Pasted from a document
emails-urls               12 values  E-mail addresses and URLs
names-identity            12 values  Names and identity
time-zones                12 values  Time and time zones
currency-separators       12 values  Money and separators
pseudolocalization        10 values  Pseudolocalisation
json-payloads             12 values  JSON request bodies
injections                11 values  Injections  (offensive)
passwords                 17 values  Passwords
search-queries            17 values  Search queries
digits-non-latin          11 values  Digits from other scripts
case-folding              14 values  Letter case beyond ASCII
sorting-order             13 values  Sort order
versions                  14 values  Version numbers
usernames                 14 values  User names
scunthorpe                13 values  Profanity filter false alarms
range-pairs               16 values  From and to fields
log-forging                9 values  Log forging  (offensive)

30 of 30 packs loaded, 384 values.
Read these pack sources: built-in.
Not read: team - the settings file has no key for this folder yet, so it cannot be named.
Not read: own - the settings file has no key for this folder yet, so it cannot be named.
```

Nazwa z pierwszej kolumny to to, co przyjmują inne polecenia: `nkb show whitespace`, `nkb emit magic-values`. Strona [Paczki](/packs/) pokazuje każdą z nich z każdą wartością.
