---
title: Numărător de caractere
url: /ro/instrumente/numarator-de-caractere/
seoTitle: Numărător de caractere online - cu și fără spații, cuvinte
description: Numără caracterele unui text cu și fără spații, cuvintele, rândurile și octeții, și vezi dacă încape într-o limită. În browserul tău, nimic nu este trimis.
lead: Scrie sau lipește un text ca să vezi câte caractere, cuvinte și rânduri are. Introdu o limită și vezi și dacă textul încape în ea, după cum numără un browser, o bază de date sau un om.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Ce înseamnă fiecare număr?

- **Caracterele** sunt ceea ce vezi ca unul singur: o literă, o cifră, un spațiu, un sfârșit de rând. Un emoji făcut din mai multe părți este unul, la fel și o literă cu semnul ei diacritic.
- **Fără spații** lasă deoparte spațiile, taburile și sfârșiturile de rând.
- **Cuvintele** sunt bucățile dintre spații, deci „prim-ministru” este un cuvânt, la fel și o liniuță singură.
- **Rândurile** sunt cele pe care le faci cu tasta Enter. Un rând lung care se împarte ca să încapă în casetă rămâne unul.

Numerele se schimbă pe măsură ce scrii. Un text poate avea până la aproximativ un milion de caractere.

## De ce dă alt numărător un număr diferit?

Pentru că programele numără ce păstrează, nu ce vezi tu. Un caracter de pe ecran poate fi format din mai multe:

| Arată ca un caracter | Puncte de cod | Unități UTF-16 | Octeți |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, o literă și un accent separat | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Și fiecare program alege unul dintre moduri:

| Măsurat în | Cine numără așa |
|---|---|
| caractere, așa cum le vede un om | persoana care a scris „cel mult 50 de caractere” într-o specificație |
| puncte de cod | `varchar(n)` în PostgreSQL, `len()` în Python |
| unități UTF-16 | `maxlength` într-un browser, `length` în JavaScript și Java, `nvarchar(n)` în SQL Server |
| octeți | `varchar(n)` în SQL Server, `strlen()` în PHP, `len()` în Go |

De aceea un formular poate primi un text pe care baza de date din spatele lui îl taie apoi. Sfârșitul de rând este o capcană aparte: este un caracter pentru `maxlength` și două când formularul este trimis.

## Cum număr caracterele în Excel și Word?

- **În Excel**, scrie **=LEN(A1)** într-o celulă goală ca să afli lungimea textului din celula A1, cu tot cu spații. Multe emoji se numără ca două, sau ca unul într-un registru de lucru cu [versiunea de compatibilitate 2](https://support.microsoft.com/excel/compatibility-versions).
- **În Word**, dă clic pe numărul de cuvinte din bara din partea de jos a ferestrei. Se deschide o fereastră mică cu caracterele, cu și fără spații, și cu rândurile.

## Cum testez o limită într-un formular?

Pagina aceasta îți spune cât de lung este un text. Ca să vezi unde taie un câmp, ai nevoie de opusul, un text de lungime exactă: unul imediat sub limită, unul exact la limită și unul peste ea. [Creează-l aici](/character-limit-test-text/), cu aceleași patru moduri de a număra. Dacă textul tău vine de pe o pagină web sau de la un chatbot și numărul pare prea mare, caută în el [caractere invizibile](/tools/hidden-characters/).
