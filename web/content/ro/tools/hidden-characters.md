---
title: Caractere invizibile în text
url: /ro/instrumente/caractere-invizibile/
seoTitle: Caractere invizibile în text - găsește-le și elimină-le
description: "Lipește un text și găsește orice caracter invizibil: spații de lățime zero, spații neseparabile și altele. Vezi unde sunt și copiază textul curat."
lead: "Lipește un text ca să vezi fiecare caracter care nu se vede: unde se află, cum se numește și cum arată textul fără el."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Ce este un caracter invizibil?

Un caracter care ocupă un loc în text și nu arată nimic pe ecran, sau doar un gol. Cele mai multe există cu un motiv: unul spune unde poate fi rupt un cuvânt lung, altul unește mai multe emoji într-unul singur, al treilea ține un număr și unitatea lui pe același rând. Devin o problemă când călătoresc cu un text copiat într-un loc care nu le așteaptă. O parolă cu un spațiu de lățime zero la sfârșit este altă parolă. Un nume cu un spațiu neseparabil în el nu este găsit de o căutare cu un spațiu obișnuit.

Cele mai frecvente:

| Caracter | Nume | De unde vine de obicei |
|---|---|---|
| `U+00A0` | spațiu neseparabil | pagini web, editoare de text, punctuația franceză |
| `U+200B` | spațiu de lățime zero | pagini web care permit ruperea unui cuvânt lung sau a unei adrese |
| `U+FEFF` | marcaj de ordine a octeților (BOM) | începutul unui fișier salvat de un program Windows |
| `U+00AD` | cratimă opțională | cărți electronice și pagini web care despart cuvintele |
| `U+202F` | spațiu neseparabil îngust | numere cu spații, punctuația franceză, unele chatboturi |
| `U+200E`, `U+200F` | marcaje de direcție | text amestecat cu arabă sau ebraică, date copiate din Windows |
| `U+2800` | caracter Braille gol | un nume „gol” într-un joc sau într-o aplicație de mesaje |

## Ce se schimbă în textul curat?

- Un caracter care doar se ascunde **este eliminat**: un spațiu de lățime zero, o cratimă opțională, un marcaj de direcție, un caracter de control.
- Un spațiu de alt fel devine un **spațiu obișnuit**, iar un sfârșit de rând de alt fel, unul obișnuit, ca să nu se lipească cuvintele.
- Un caracter de care textul are nevoie **rămâne**. Un emoji cu o familie este format din trei emoji ținute împreună de două caractere invizibile, iar fără ele se desface în trei oameni. Persana și hindi scriu unele cuvinte cu aceleași caractere.

Spațiile, taburile și sfârșiturile de rând obișnuite rămân cum sunt, și la început, și la sfârșit. Dacă textul începe sau se termină cu un spațiu, instrumentul spune asta.

## Pune ChatGPT caractere ascunse în texte?

Uneori există în ele spații neobișnuite. În 2025, spațiul neseparabil îngust, `U+202F`, a fost găsit în răspunsuri lungi ale unor modele ChatGPT. Lipește textul mai sus și vei vedea dacă al tău are vreunul.

Ele nu dovedesc nimic despre cine a scris textul. Aceleași spații vin din editoare de text și pagini web, iar textul unui chatbot adesea nu are niciunul. Eliminarea lor nu schimbă niciun cuvânt și nu ajută un text să treacă de un program care judecă felul de a scrie.

## Pot caracterele ascunse să poarte un mesaj?

Da. Unicode are un set de caractere-etichetă, câte unul pentru fiecare literă, care nu arată nimic, iar un șir de selectoare de variație după un singur emoji poate purta un text întreg. Un om nu vede nimic. Un program care citește textul, inclusiv un chatbot, poate citi tot, și de aceea sunt folosite pentru a strecura instrucțiuni unui chatbot sau cuvinte printr-un filtru de e-mail. Când instrumentul găsește un astfel de mesaj, arată ce spune.

## Ce nu găsește?

- **Litere care seamănă cu altele**, ca litera chirilică `U+0430` în locul lui `a` latin. Ele se văd, deci nu e nimic ascuns. Le găsește pagina [Compară două texte](/tools/compare-two-texts/).
- **Text ascuns prin aspectul lui**: litere albe pe fond alb sau mărimea zero a fontului. Lipit aici ca text simplu, pur și simplu se vede.
- **Sfârșiturile de rând, în Firefox pe Windows și macOS.** Acest browser transformă sfârșiturile de rând din Windows în unele obișnuite înainte ca o pagină să vadă textul lipit.

Un text poate avea până la 200.000 de caractere.

## Cum îmi testez propriul formular cu ele?

Scrie-le în el și uită-te ce păstrează. Pachetul [whitespace](/packs/whitespace/) are aceste caractere ca valori gata făcute, fiecare cu ce strică, iar [șirurile de test Unicode](/unicode-test-strings/) acoperă restul textelor dificile. Într-un terminal, `nkb tool inspect` spune același lucru despre un fișier: [nkb tool inspect](/docs/cli/tool/inspect/).
