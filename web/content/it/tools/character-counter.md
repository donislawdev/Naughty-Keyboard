---
title: Contatore di caratteri
url: /it/strumenti/contatore-caratteri/
seoTitle: Conta caratteri online - con e senza spazi, parole, byte
description: Conta i caratteri di un testo con e senza spazi, le parole, le righe e i byte, e scopri se rientra in un limite. Nel tuo browser, non viene inviato niente.
lead: Scrivi o incolla un testo per vedere quanti caratteri, parole e righe ha. Indica un limite e vedrai anche se il testo ci sta quando a contare è un browser, un database o una persona.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Che cosa conta ogni numero?

- **I caratteri** sono quello che vedi come uno solo: una lettera, una cifra, uno spazio, un a capo. Un emoji fatto di più parti è uno, e anche una lettera con il suo accento.
- **Senza spazi** lascia fuori gli spazi, le tabulazioni e gli a capo.
- **Le parole** sono i pezzi tra uno spazio e l'altro, quindi «socio-economico» è una parola, e anche un trattino da solo.
- **Le righe** sono quelle che crei con il tasto Invio. Una riga lunga che si spezza per stare nel riquadro resta una.

I numeri cambiano mentre scrivi. Un testo può avere fino a circa un milione di caratteri.

## Perché un altro contatore dà un numero diverso?

Perché i programmi contano quello che salvano, non quello che vedi. Un carattere sullo schermo può essere fatto di più parti:

| Sembra un carattere | Punti di codice | Unità UTF-16 | Byte |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, una lettera e un accento separato | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

E ogni programma sceglie uno dei modi:

| Contato in | Chi conta così |
|---|---|
| caratteri come li vede una persona | chi ha scritto «al massimo 50 caratteri» in una specifica |
| punti di codice | `varchar(n)` in PostgreSQL, `len()` in Python |
| unità UTF-16 | `maxlength` in un browser, `length` in JavaScript e Java, `nvarchar(n)` in SQL Server |
| byte | `varchar(n)` in SQL Server, `strlen()` in PHP, `len()` in Go |

Per questo un modulo può accettare un testo che poi il database taglia. L'a capo è una trappola a parte: è un carattere per `maxlength` e due quando il modulo viene inviato.

## Come si contano i caratteri in Excel e Word?

- **In Excel** scrivi **=LUNGHEZZA(A1)** in una cella vuota e ottieni la lunghezza del testo nella cella A1, spazi compresi. Molti emoji contano per due, o per uno in una cartella di lavoro con la [versione di compatibilità 2](https://support.microsoft.com/excel/compatibility-versions).
- **In Word** fai clic sul numero di parole nella barra in fondo alla finestra. Si apre una piccola finestra con i caratteri, con e senza spazi, e le righe.

## Come provo un limite in un modulo?

Questa pagina ti dice quanto è lungo un testo. Per vedere dove taglia un campo serve il contrario, un testo di lunghezza esatta: uno appena sotto il limite, uno proprio al limite e uno sopra. [Crealo qui](/character-limit-test-text/), con gli stessi quattro modi di contare. Se il tuo testo viene da una pagina web o da un chatbot e il numero sembra troppo alto, cerca al suo interno i [caratteri invisibili](/tools/hidden-characters/).
