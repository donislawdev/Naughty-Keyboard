---
title: Compară două texte
url: /ro/instrumente/compara-doua-texte/
seoTitle: Comparare texte online - găsește diferența ascunsă
description: "Două texte par la fel și nu sunt? Lipește-le și vezi fiecare caracter care diferă, cu numele lui Unicode: litere asemănătoare, spații ascunse, accente."
lead: Pentru două texte care arată la fel și sunt tratate ca diferite. Lipește-le pe amândouă ca să vezi dacă sunt la fel și fiecare caracter care diferă, cu numele lui.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Când ajută?

Când ochii tăi spun „la fel”, iar un program spune „nu”: o autentificare care eșuează cu un nume scris corect, o căutare care nu găsește un cuvânt aflat chiar acolo, două rânduri dintr-o foaie de calcul care nu vor să se potrivească, o verificare care lasă același nume să treacă de două ori. O comparare obișnuită marchează rândul. Aceasta spune care este caracterul, chiar și când nu se vede.

## De ce două texte care arată la fel nu sunt la fel?

Sunt cinci motive obișnuite, iar instrumentul spune care este:

- **Un accent scris în două feluri.** `é` poate fi un singur caracter sau un `e` urmat de un accent separat. macOS păstrează numele fișierelor în al doilea fel, iar cele mai multe tastaturi îl scriu pe primul.
- **Un caracter ascuns**, cum ar fi un spațiu de lățime zero sau un spațiu neseparabil venit cu un text copiat. Pagina [Caractere invizibile în text](/tools/hidden-characters/) le găsește într-un singur text și le elimină.
- **Un spațiu sau un sfârșit de rând la început sau la sfârșit**, adus adesea de o celulă sau de un rând copiat.
- **O literă din alt alfabet care arată la fel.** Litera chirilică `U+0430` arată ca `a` latin. Așa se construiește adresa falsă a unei bănci.
- **Altă formă a aceluiași caracter**: un `Ａ` lat scris de la o tastatură japoneză sau `ﬁ` ca un singur semn, copiat dintr-un PDF.

## Contează literele mari?

Da. Fiecare caracter contează, deci `Anna` și `anna` sunt diferite, iar instrumentul arată cele două litere.

## Cât de lungi pot fi textele?

Până la 200.000 de caractere fiecare. Când cele două au puține lucruri în comun, o listă utilă a diferențelor nu există, iar instrumentul spune asta în loc să deseneze una.

## Se poate și din linia de comandă?

Da. `nkb tool compare` dă același răspuns despre două fișiere, iar codul lui de ieșire spune dacă există o diferență, așa că îl poate întreba un script. Vezi [nkb tool compare](/docs/cli/tool/compare/). Ca să testezi cum tratează propriul tău sistem astfel de perechi, folosește pachetul [look-alike-pairs](/packs/look-alike-pairs/).
