---
title: Confronta due testi
url: /it/strumenti/confronta-due-testi/
seoTitle: Confronta testi online - trova la differenza nascosta
description: "Due testi sembrano uguali e non lo sono? Incollali e vedi ogni carattere diverso con il suo nome Unicode: lettere simili, spazi nascosti, accenti."
lead: Per due testi che sembrano uguali e vengono trattati come diversi. Incollali entrambi per vedere se sono uguali e ogni carattere diverso, con il suo nome.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Quando serve?

Quando i tuoi occhi dicono «uguali» e un programma dice «no»: un accesso che fallisce con un nome scritto bene, una ricerca che non trova una parola che è proprio lì, due righe di un foglio che non vogliono corrispondere, un controllo che lascia passare due volte lo stesso nome. Un confronto normale segna la riga. Questo dice quale carattere è, anche quando non si vede.

## Perché due testi che sembrano uguali non lo sono?

I motivi soliti sono cinque, e lo strumento dice qual è:

- **Un accento scritto in due modi.** `é` può essere un solo carattere, oppure una `e` seguita da un accento separato. macOS salva i nomi dei file nel secondo modo, quasi tutte le tastiere scrivono il primo.
- **Un carattere nascosto**, come uno spazio a larghezza zero o uno spazio unificatore arrivato con un testo copiato. La pagina [Trova i caratteri invisibili](/tools/hidden-characters/) li trova in un singolo testo e li toglie.
- **Uno spazio o un a capo all'inizio o alla fine**, che una cella o una riga copiata porta spesso con sé.
- **Una lettera di un altro alfabeto che appare uguale.** La lettera cirillica `U+0430` sembra la `a` latina. È così che si costruisce l'indirizzo falso di una banca.
- **Un'altra forma dello stesso carattere**: una `Ａ` larga scritta con una tastiera giapponese, o `ﬁ` come segno unico, copiato da un PDF.

## Le maiuscole contano?

Sì. Ogni carattere conta, quindi `Anna` e `anna` sono diversi, e lo strumento mostra le due lettere.

## Quanto possono essere lunghi i testi?

Fino a 200.000 caratteri ciascuno. Quando i due hanno poco in comune, un elenco utile delle differenze non esiste, e lo strumento lo dice invece di disegnarne uno.

## Posso farlo dalla riga di comando?

Sì. `nkb tool compare` dà la stessa risposta su due file, e il suo codice di uscita dice se c'è una differenza, quindi uno script può interrogarlo. Vedi [nkb tool compare](/docs/cli/tool/compare/). Per provare come il tuo sistema tratta coppie così, usa il pacchetto [look-alike-pairs](/packs/look-alike-pairs/).
