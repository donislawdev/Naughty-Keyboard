---
title: Server MCP con dati di test per gli assistenti IA
url: /it/server-mcp/
linkTitle: Assistenti IA (MCP)
seoTitle: Server MCP con dati di test per Claude Code e Codex
description: Lascia che Claude Code, VS Code, Codex o un altro assistente IA prenda da Naughty Keyboard i valori che rompono i moduli quando scrive i tuoi test.
lead: Lascia che l'assistente IA che scrive i tuoi test prenda i valori da Naughty Keyboard, ognuno con ciò che rompe e con ciò che fa un'applicazione corretta.
source: "91a3ee53c583"
---

## Che cosa riceve l'assistente?

Chiedigli i test per un campo di un modulo, e potrà prendere i valori dai pacchetti invece di inventarli. Ognuno arriva con ciò che rompe di solito e con ciò che ne fa un'applicazione corretta, quindi il test può controllare più della semplice assenza di un crash. Un carattere che nessuno vede arriva come sequenza di escape, per esempio `\u200b`, e non si perde lungo la strada verso il tuo codice.

Il collegamento è il Model Context Protocol, MCP, che quasi tutte le app di assistenti parlano. L'app avvia `nkb mcp` sul tuo computer quando le serve e lo ferma quando ha finito.

## Come lo aggiungo?

Serve una versione di Naughty Keyboard successiva alla 0.7.0.

1. [Scarica](/download/) `nkb`, il programma da riga di comando, e mettilo dove può restare, perché l'app ricorda dove si trova.
2. Esegui `nkb mcp allow`. Prima di allora gli assistenti non ricevono nulla. Basta farlo una sola volta, e vale per ogni app. L'interruttore per gli assistenti IA nelle impostazioni della palette fa la stessa cosa.
3. Esegui `nkb mcp config` per vedere le app che conosce, e ancora una volta con il nome della tua:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Fai quello che dice la prima riga. Per quasi tutte le app la risposta è un pezzo di testo e il nome del file di impostazioni in cui va messo. `nkb` non modifica da solo nessuna impostazione.

Conosce Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code e Qwen Code. Per qualsiasi altra app che avvia server MCP sul tuo computer, `nkb mcp config other` dà il comando e il suo argomento.

## Che cosa posso chiedere?

Scrivi come a una persona. Qualche esempio:

- «Scrivi i test per il campo e-mail del modulo di registrazione. Prendi i valori da Naughty Keyboard.»
- «Il commento accetta fino a 255 caratteri. Che cosa dovrei digitarci?»
- «Questi due nomi sembrano uguali e il confronto fallisce. Perché?»
- «C'è qualcosa di nascosto in questo testo?»

L'assistente sceglie allora uno dei sette strumenti. Vedi i loro nomi quando l'app chiede se può usarne uno:

| Strumento | A che cosa risponde |
|---|---|
| `list_packs` | Quali pacchetti ci sono, a che cosa serve ciascuno e a quali tipi di campo si adatta |
| `get_values` | I valori per un tipo di campo, come `email` o `date`, o quelli di un pacchetto |
| `find_values` | I valori trovati da parole in inglese, come «leap year» |
| `boundary_values` | I valori appena dentro, esattamente sul bordo e appena fuori da un limite: una lunghezza, un intervallo di numeri o di date |
| `inspect_text` | Che cosa contiene un testo, compresi i caratteri che nessuno vede |
| `compare_texts` | Perché due testi che sembrano uguali non lo sono |
| `check_pack` | Se un pacchetto che stai scrivendo rispetta le regole, come dice [`nkb lint`](/docs/cli/lint/) |

Ci sono anche tre conversazioni pronte, nelle app che le mostrano: `test_a_field`, `write_field_tests` e `why_not_equal`. Ognuna ti chiede quello che le serve, come il campo e il suo limite.

Leggi quello che ha scritto l'assistente prima di tenerlo. Un modello può ancora cambiare un valore per strada. La pagina [Trova i caratteri invisibili](/tools/hidden-characters/) mostra che cosa c'è davvero in una riga del suo codice.

Lo stesso può succedere a un testo che gli dai tu. Quando un modello ricopia quello che hai incollato, trasforma facilmente uno spazio insolito in uno normale, e poi dice che due testi sono uguali quando i tuoi non lo sono. Per averne la certezza, [confrontali su questo sito](/tools/compare-two-texts/): quella pagina prende i due testi così come sono.

## Che cosa vede, e dove finisce?

- **È disattivato finché non lo consenti.** `nkb mcp deny` lo disattiva di nuovo, anche per un'app già in esecuzione.
- **Funziona sul tuo computer** e non apre nessuna connessione di rete. Non scrive file e non apre quelli nominati dall'assistente.
- **Non digita mai in una finestra e non tocca mai gli appunti.** Il comando che digita, [`nkb send`](/docs/cli/send/), non è tra gli strumenti, quindi nessun testo letto da qualche parte dall'assistente può farlo digitare al posto tuo.
- **L'assistente riceve solo i pacchetti incorporati.** I tuoi e quelli del tuo team restano con te.
- **Quello che dici a un assistente va al suo fornitore**, e quindi anche un testo che gli chiedi di esaminare o confrontare qui. Naughty Keyboard non cambia niente di tutto questo.

L'app di solito tiene un registro dei suoi server. Lì `nkb` scrive una riga ogni volta che l'assistente usa uno strumento: quale, e se ha risposto. Il testo che gli hai fatto guardare non c'è mai.

## E i valori che sembrano attacchi?

Alcuni pacchetti contengono i controlli classici dell'escaping, segnati come `offensive` nella palette. L'assistente li riceve con lo stesso segno e con l'indicazione di usarli solo su sistemi tuoi o che hai il permesso di provare. Vale anche per te.
