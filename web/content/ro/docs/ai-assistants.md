---
title: Server MCP cu date de test pentru asistenții AI
url: /ro/server-mcp/
linkTitle: Asistenți AI (MCP)
seoTitle: Server MCP cu date de test pentru Claude Code și Codex
description: Lasă Claude Code, VS Code, Codex sau alt asistent AI să ia din Naughty Keyboard valorile care strică formularele atunci când îți scrie testele.
lead: Lasă asistentul AI care îți scrie testele să ia valorile din Naughty Keyboard, fiecare cu ce strică și cu ce face o aplicație corectă.
source: "91a3ee53c583"
---

## Ce primește asistentul?

Cere-i teste pentru un câmp dintr-un formular, iar el poate lua valorile din pachete în loc să le inventeze. Fiecare vine cu ce strică de obicei și cu ce face cu ea o aplicație corectă, așa că testul poate verifica mai mult decât faptul că nimic nu s-a prăbușit. Un caracter pe care nu îl vede nimeni ajunge ca secvență escapată, de exemplu `\u200b`, și nu se pierde pe drumul spre codul tău.

Legătura este Model Context Protocol, MCP, pe care îl vorbesc cele mai multe aplicații cu asistenți. Aplicația pornește `nkb mcp` pe calculatorul tău când are nevoie de el și îl oprește când a terminat.

## Cum îl adaug?

Ai nevoie de o versiune Naughty Keyboard mai nouă decât 0.7.0.

1. [Descarcă](/download/) `nkb`, programul pentru linia de comandă, și pune-l într-un loc unde poate rămâne, pentru că aplicația ține minte unde se află.
2. Rulează `nkb mcp allow`. Până atunci asistenții nu primesc nimic, iar o singură dată ajunge pentru toate aplicațiile. Comutatorul pentru asistenți AI din setările paletei face același lucru.
3. Rulează `nkb mcp config` ca să vezi aplicațiile pe care le cunoaște, apoi încă o dată cu numele aplicației tale:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Fă ce spune primul rând. Pentru cele mai multe aplicații răspunsul este un fragment de text și numele fișierului de setări în care intră. `nkb` nu modifică singur nicio setare.

Cunoaște Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code și Qwen Code. Pentru orice altă aplicație care pornește servere MCP pe calculatorul tău, `nkb mcp config other` dă comanda și argumentul ei.

## Ce pot să cer?

Scrie ca unui om. Câteva exemple:

- „Scrie teste pentru câmpul de e-mail din formularul de înregistrare. Ia valorile din Naughty Keyboard.”
- „Comentariul poate avea până la 255 de caractere. Ce ar trebui să scriu în el?”
- „Aceste două nume arată la fel și compararea eșuează. De ce?”
- „E ceva ascuns în textul acesta?”

Asistentul alege apoi unul dintre cele șapte instrumente. Le vezi numele când aplicația întreabă dacă poate folosi unul:

| Instrument | La ce răspunde |
|---|---|
| `list_packs` | Ce pachete există, la ce folosește fiecare și pentru ce tipuri de câmpuri se potrivește |
| `get_values` | Valorile pentru un tip de câmp, ca `email` sau `date`, ori cele dintr-un pachet |
| `find_values` | Valorile găsite după cuvinte în engleză, ca „leap year” |
| `boundary_values` | Valorile imediat înăuntrul unei limite, exact pe ea și imediat în afara ei: o lungime, un interval de numere sau de date |
| `inspect_text` | Ce se află într-un text, inclusiv caracterele pe care nu le vede nimeni |
| `compare_texts` | De ce două texte care arată la fel nu sunt la fel |
| `check_pack` | Dacă un pachet pe care îl scrii respectă regulile, așa cum spune [`nkb lint`](/docs/cli/lint/) |

Mai sunt și trei conversații gata pregătite, în aplicațiile care le arată: `test_a_field`, `write_field_tests` și `why_not_equal`. Fiecare te întreabă ce are nevoie să știe, de exemplu câmpul și limita lui.

Citește ce a scris asistentul înainte să păstrezi. Un model poate schimba totuși o valoare pe drum. Pagina [Caractere invizibile în text](/tools/hidden-characters/) arată ce se află cu adevărat într-un rând din codul lui.

La fel se poate întâmpla cu un text pe care i-l dai tu. Când un model copiază ce ai lipit, transformă ușor un spațiu neobișnuit într-unul obișnuit, apoi spune că două texte sunt la fel, deși ale tale nu sunt. Pentru siguranță, [compară-le pe acest site](/tools/compare-two-texts/): pagina aceea le ia pe amândouă exact așa cum sunt.

## Ce vede și unde ajunge?

- **Este oprit până când îl permiți.** `nkb mcp deny` îl oprește din nou, și pentru o aplicație care rulează deja.
- **Rulează pe calculatorul tău** și nu deschide nicio conexiune la rețea. Nu scrie fișiere și nu deschide niciunul numit de asistent.
- **Nu scrie niciodată într-o fereastră și nu atinge clipboardul.** Comanda care scrie, [`nkb send`](/docs/cli/send/), nu se află printre instrumente, așa că niciun text citit undeva de asistent nu îl poate face să scrie în locul tău.
- **Asistentul primește doar pachetele incluse în program.** Ale tale și ale echipei tale rămân la tine.
- **Ce îi spui unui asistent ajunge la furnizorul lui**, deci și un text pe care îi ceri să îl examineze sau să îl compare aici. Naughty Keyboard nu schimbă nimic din asta.

Aplicația ține de obicei un jurnal al serverelor ei. `nkb` scrie acolo un rând de fiecare dată când asistentul folosește un instrument: care și dacă a răspuns. Textul pe care l-ai dat la examinat nu apare niciodată acolo.

## Și valorile care arată ca niște atacuri?

Câteva pachete conțin verificările clasice de escapare, marcate în paletă ca `offensive`. Asistentul le primește cu același marcaj și cu indicația de a le folosi doar pe sisteme care sunt ale tale sau pe care ai voie să le testezi. Asta e valabil și pentru tine.
