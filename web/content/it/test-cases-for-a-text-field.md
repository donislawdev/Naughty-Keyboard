---
title: Casi di test per un campo di testo
url: /it/guide/casi-di-test-campo-di-testo/
seoTitle: Test case per un campo di testo - esempi reali
description: "Esempi di test case per un campo di testo, valore per valore: vuoto e invisibile, limiti di lunghezza, Unicode, numeri, date ed esportazione."
lead: Un campo di testo si prova con i valori che riceverà davvero, non solo con quello per cui il modulo è stato progettato. Ecco i casi, ognuno con un valore reale e con ciò che rompe di solito.
source: "aa22de773741"
---

## Con che cosa va provato un campo di testo?

Con quello che gli utenti e i dati ci mettono davvero, oltre al nome per cui il modulo è stato pensato: niente del tutto, spazi che nessuno vede, un valore esattamente al limite di lunghezza e uno appena oltre, lettere fuori dall'ASCII, numeri e date scritti in un altro modo, parole che un parser legge come qualcos'altro e caratteri che danno problemi solo nell'esportazione. Le sezioni qui sotto li affrontano uno alla volta. Ogni valore viene dal [catalogo](/packs/), con ciò che rompe di solito, e porta a ciò che fa invece un'applicazione corretta.

## Che cosa controllo dopo ogni valore?

Le stesse cinque cose ogni volta:

1. **È stato salvato così com'è?** Riapri il record e confronta.
2. **Il browser e il server sono d'accordo?** Un valore che il modulo accetta e il server rifiuta, o viceversa, è una delle scoperte più comuni.
3. **Il messaggio dice qual è il problema?** «Valore non valido» per un testo con un carattere di troppo è già un difetto.
4. **Sopravvive al giro completo?** Cercalo, modificalo, guardalo in un elenco.
5. **Sopravvive all'esportazione?** Apri il CSV o il foglio di calcolo che l'applicazione produce.

## Vuoto, spazi e caratteri invisibili

Prova il confine tra vuoto e compilato. Un campo che toglie gli spazi da una parte e non dall'altra finisce con un valore vuoto per un livello e pieno per il successivo.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Per sapere se un testo che hai già nasconde un carattere così, incollalo nella pagina [Trova i caratteri invisibili](/tools/hidden-characters/).

## Lunghezza e limiti

Prova un carattere in meno del limite, il limite esatto e uno in più, poi un valore molto oltre. Controlla se il limite conta caratteri o byte: in UTF-8 una lettera fuori dall'ASCII è un carattere e due byte o più. La pagina [Testo di lunghezza esatta](/character-limit-test-text/) ha testi pronti da copiare.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Lettere fuori dall'ASCII e Unicode

Prova le lettere che i tuoi utenti hanno nel nome e i caratteri che cambiano il modo in cui il testo viene contato, confrontato o disegnato.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Parole che un parser legge come qualcos'altro

Prova le parole che significano «nessun valore», «falso» o «non è un numero» per qualche programma tra il campo e il database.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Numeri

Prova il valore più piccolo e il più grande che il campo accetta e i numeri appena fuori, gli estremi del tipo numerico, un valore negativo dove nessuno se lo aspettava e numeri scritti come in un altro paese. Per i limiti del tuo campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) crea i valori.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Date

Prova il primo e l'ultimo giorno che il campo accetta e i giorni appena fuori, date che non esistono, date che si leggono in due modi e anni fuori dall'intervallo solito. Per l'intervallo del tuo campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) crea i valori.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Valori che danno problemi solo nell'esportazione

Prova che cosa succede dopo il modulo. Un valore che supera la validazione può ancora rompere il file che l'applicazione esporta e il foglio di calcolo di chi lo apre.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Nomi di file

Prova un campo il cui valore diventa un nome di file con nomi che un file system rifiuta o legge in un altro modo.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Come li provo tutti in fretta?

Con la palette, una scorciatoia per valore: fai clic nel campo, premi {{< kbd "Alt+Shift+N" >}}, guarda il risultato e premi di nuovo per il successivo. Quando un valore rompe qualcosa, {{< kbd "Alt+Shift+B" >}} copia un blocco di segnalazione per il ticket. La guida [per iniziare](/docs/getting-started/) richiede circa due minuti.

Per un test automatico, `nkb emit` stampa qualsiasi pacchetto come JSON, CSV o un valore per riga:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Il catalogo contiene {{< count "value" >}} valori in {{< count "pack" >}} pacchetti, e [le pagine dei pacchetti](/packs/) li mostrano tutti.
