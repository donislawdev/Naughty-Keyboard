---
title: Testo di 1000 caratteri o di qualsiasi lunghezza esatta
url: /it/guide/testo-di-1000-caratteri/
linkTitle: Testo di lunghezza esatta
seoTitle: Testo di 1000 caratteri per provare i limiti di un campo
description: Copia un testo di 10, 50, 100, 255, 500 o 1000 caratteri esatti, o creane uno fino a 100.000, per provare il limite di un campo e vedere dove taglia.
lead: "Per provare un limite di caratteri servono testi di lunghezza esatta: uno appena sotto il limite, uno proprio al limite e uno che lo supera di un carattere. Crea qui un testo di qualsiasi lunghezza o copiane uno per i limiti più comuni."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Come provo un limite di caratteri?

Con tre lunghezze: una in meno del limite, esattamente il limite e una in più. È l'analisi dei valori limite applicata alla lunghezza, e il difetto si nasconde sul bordo: un campo che conserva 49 e 50 caratteri e ne taglia 51 senza dirlo sembra corretto con qualsiasi testo più breve. Il campo deve conservare interi i primi due. Il terzo può rifiutarlo con un messaggio, o smettere di accettare testo al limite in modo visibile, ma mai conservare un valore tagliato senza dirlo.

## Che cos'è un counterstring?

Un testo fatto di numeri e asterischi, come `*3*5*7*10*`, in cui ogni numero è la posizione dell'asterisco che lo segue. Quando un campo taglia il testo, l'ultimo numero dice dove: un valore salvato che finisce con `*48*` significa che il campo ha conservato 48 caratteri. Ogni testo qui sotto è un counterstring della lunghezza esatta indicata.

## 10 caratteri

{{< limit-text 10 >}}

## 50 caratteri

{{< limit-text 50 >}}

## 100 caratteri

{{< limit-text 100 >}}

## 255 caratteri

{{< limit-text 255 >}}

## 500 caratteri

{{< limit-text 500 >}}

## 1000 caratteri

{{< limit-text 1000 >}}

## 50 caratteri sono sempre 50?

No. «50 caratteri» è un numero diverso per ogni parte di un'applicazione. Il `maxlength` di un browser conta unità UTF-16, quindi un emoji vale due. Una colonna di database può contare caratteri o byte, e una lettera fuori dall'ASCII, come la «è», occupa due byte o più. Una persona conta quello che vede. Gli stessi 50 caratteri, fatti di lettere diverse:

{{< limit-fills >}}

Un campo che conserva cinquanta lettere `a` e taglia uno degli altri testi ti ha detto che cosa conta davvero. [nkb boundary](/docs/cli/boundary/) spiega quale parte di un'applicazione conta che cosa.

## Come ottengo un testo per un altro limite?

Nella palette, **Length limit**, nella finestra dei valori, accetta qualsiasi limite, contato in caratteri, punti di codice, unità UTF-16 o byte. Poi le scorciatoie digitano i suoi valori uno alla volta: in lettere, caratteri di più byte, emoji e counterstring. Dalla riga di comando:

```console
$ nkb boundary --max-length 72 --format lines
```

I testi di questa pagina vengono dalla stessa funzione, quindi sono esattamente quelli che digita la palette. Per gli altri valori da provare in un campo di testo, vedi i [casi di test per un campo di testo](/test-cases-for-a-text-field/).
