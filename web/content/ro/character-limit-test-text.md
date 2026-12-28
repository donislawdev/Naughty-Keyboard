---
title: Text de 1000 de caractere sau de orice lungime exactă
url: /ro/ghiduri/text-de-1000-de-caractere/
linkTitle: Text de lungime exactă
seoTitle: Text de 1000 de caractere - generator de text pentru teste
description: Copiază un text de exact 10, 50, 100, 255, 500 sau 1000 de caractere, sau creează unul de până la 100.000, ca să testezi limita unui câmp.
lead: "Ca să testezi o limită de caractere ai nevoie de texte de lungime exactă: unul imediat sub limită, unul exact la limită și unul care o depășește cu un caracter. Creează aici un text de orice lungime sau copiază unul pentru cele mai obișnuite limite."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Cum testez o limită de caractere?

Cu trei lungimi: cu unul sub limită, exact limita și cu unul peste. Este analiza valorilor limită aplicată lungimii, iar defectul se ascunde pe margine: un câmp care păstrează 49 și 50 de caractere și taie fără să spună la 51 pare corect cu orice text mai scurt. Pe primele două câmpul trebuie să le păstreze întregi. Pe al treilea îl poate refuza cu un mesaj sau poate înceta vizibil să mai accepte text la limită, dar nu are voie niciodată să păstreze o valoare tăiată fără să o spună.

## Ce este un counterstring?

Un text din numere și asteriscuri, ca `*3*5*7*10*`, în care fiecare număr este poziția asteriscului de după el. Când un câmp taie textul, ultimul număr spune unde: o valoare salvată care se termină cu `*48*` înseamnă că acel câmp a păstrat 48 de caractere. Fiecare text de mai jos este un counterstring de exact lungimea indicată.

## 10 caractere

{{< limit-text 10 >}}

## 50 de caractere

{{< limit-text 50 >}}

## 100 de caractere

{{< limit-text 100 >}}

## 255 de caractere

{{< limit-text 255 >}}

## 500 de caractere

{{< limit-text 500 >}}

## 1000 de caractere

{{< limit-text 1000 >}}

## 50 de caractere înseamnă mereu 50?

Nu. „50 de caractere” este alt număr pentru fiecare parte a unei aplicații. `maxlength` al unui browser numără unități UTF-16, deci un emoji înseamnă două. O coloană dintr-o bază de date poate număra caractere sau octeți, iar o literă din afara ASCII, ca ș, are doi octeți sau mai mulți. Un om numără ce vede. Aceleași 50 de caractere, făcute din litere diferite:

{{< limit-fills >}}

Un câmp care păstrează cincizeci de litere `a` și taie unul dintre celelalte texte ți-a spus ce numără de fapt. [nkb boundary](/docs/cli/boundary/) explică ce numără fiecare parte a unei aplicații.

## Cum obțin text pentru altă limită?

În paletă, **Length limit**, în fereastra cu valori, primește orice limită, măsurată în caractere, puncte de cod, unități UTF-16 sau octeți. Apoi scurtăturile îi scriu valorile una câte una: litere, caractere de mai mulți octeți, emoji și counterstring-uri. Din linia de comandă:

```console
$ nkb boundary --max-length 72 --format lines
```

Textele de pe această pagină vin din aceeași funcție, așa că sunt exact cele pe care le scrie paleta. Pentru celelalte valori care merită încercate într-un câmp de text, vezi [cazurile de test pentru un câmp de text](/test-cases-for-a-text-field/).
