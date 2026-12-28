---
title: Trova i caratteri invisibili
url: /it/strumenti/caratteri-invisibili/
seoTitle: Caratteri invisibili nel testo - trovali ed eliminali
description: "Incolla un testo e trova i caratteri invisibili: spazi a larghezza zero, spazi unificatori e altri. Guarda dove sono e copia il testo pulito."
lead: "Incolla un testo per vedere ogni carattere che non si vede: dove si trova, come si chiama e il testo senza di esso."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Che cos'è un carattere invisibile?

Un carattere che occupa un posto nel testo e sullo schermo non mostra niente, o solo uno spazio vuoto. Quasi tutti esistono per un motivo: uno dice dove una parola lunga può andare a capo, un altro unisce più emoji in uno solo, un terzo tiene sulla stessa riga un numero e la sua unità. Diventano un problema quando viaggiano con un testo copiato verso un posto che non se li aspetta. Una password con uno spazio a larghezza zero alla fine è un'altra password. Un nome con uno spazio unificatore dentro non si trova cercandolo con uno spazio normale.

I più frequenti:

| Carattere | Nome | Da dove arriva di solito |
|---|---|---|
| `U+00A0` | spazio unificatore | pagine web, programmi di scrittura, punteggiatura francese |
| `U+200B` | spazio a larghezza zero | pagine web che lasciano andare a capo una parola lunga o un indirizzo |
| `U+FEFF` | indicatore dell'ordine dei byte (BOM) | l'inizio di un file salvato da un programma Windows |
| `U+00AD` | trattino facoltativo | e-book e pagine web che dividono le parole |
| `U+202F` | spazio unificatore stretto | numeri con spazi, punteggiatura francese, alcuni chatbot |
| `U+200E`, `U+200F` | segni di direzione | testo misto con arabo o ebraico, date copiate da Windows |
| `U+2800` | braille vuoto | un nome «vuoto» in un gioco o in un'app di messaggi |

## Che cosa cambia nel testo pulito?

- Un carattere che si nasconde e basta **viene tolto**: uno spazio a larghezza zero, un trattino facoltativo, un segno di direzione, un carattere di controllo.
- Uno spazio di altro tipo diventa uno **spazio normale**, e un a capo di altro tipo un a capo normale, così le parole non si attaccano.
- Un carattere che serve al testo **resta**. Un emoji famiglia è fatto di tre emoji tenuti insieme da due caratteri invisibili, e senza di essi si divide in tre persone. Il persiano e l'hindi scrivono alcune parole con gli stessi caratteri.

Spazi, tabulazioni e a capo normali restano come sono, anche all'inizio e alla fine. Se il testo inizia o finisce con uno spazio, lo strumento lo dice.

## ChatGPT mette caratteri nascosti nei testi?

A volte ci sono spazi insoliti. Nel 2025 lo spazio unificatore stretto, `U+202F`, è stato trovato in risposte lunghe di alcuni modelli di ChatGPT. Incolla il testo qui sopra e vedrai se il tuo ne ha.

Non dimostrano niente su chi ha scritto il testo. Gli stessi spazi arrivano da programmi di scrittura e pagine web, e il testo di un chatbot spesso non ne ha nessuno. Toglierli non cambia una parola e non fa superare a un testo un programma che giudica il modo di scrivere.

## I caratteri nascosti possono contenere un messaggio?

Sì. Unicode ha una serie di caratteri tag, uno per ogni lettera, che non mostrano niente, e una sequenza di selettori di variante dopo un solo emoji può contenere un testo intero. Una persona non vede niente. Un programma che legge il testo, chatbot compresi, può leggere tutto, e per questo si usano per passare istruzioni a un chatbot o parole attraverso un filtro di posta. Quando lo strumento ne trova uno, mostra che cosa dice.

## Che cosa non trova?

- **Lettere che somigliano ad altre**, come la lettera cirillica `U+0430` al posto della `a` latina. Si vedono, quindi non c'è niente di nascosto. Le trova la pagina [Confronta due testi](/tools/compare-two-texts/).
- **Testo nascosto dal suo aspetto**: lettere bianche su sfondo bianco o caratteri di dimensione zero. Incollato qui come testo semplice, si vede e basta.
- **Gli a capo, in Firefox su Windows e macOS.** Quel browser trasforma gli a capo di Windows in quelli semplici prima che una pagina veda il testo incollato.

Un testo può avere fino a 200.000 caratteri.

## Come provo il mio modulo con questi caratteri?

Digitali nel modulo e guarda che cosa conserva. Il pacchetto [whitespace](/packs/whitespace/) ha questi caratteri come valori pronti, ognuno con ciò che rompe, e le [stringhe di test Unicode](/unicode-test-strings/) coprono il resto dei testi difficili. In un terminale, `nkb tool inspect` dice lo stesso di un file: [nkb tool inspect](/docs/cli/tool/inspect/).
