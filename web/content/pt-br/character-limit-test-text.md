---
title: Texto com 1000 caracteres ou qualquer tamanho exato
url: /pt-br/guias/texto-com-1000-caracteres/
linkTitle: Texto de tamanho exato
seoTitle: Texto com 1000 caracteres para testar limites de campos
description: Copie um texto com exatos 10, 50, 100, 255, 500 ou 1000 caracteres, ou crie um de até 100.000, para testar o limite de um campo e ver onde ele corta.
lead: "Para testar um limite de caracteres você precisa de textos de tamanho exato: um logo abaixo do limite, um exatamente no limite e um que passa dele por um caractere. Crie aqui um texto de qualquer tamanho ou copie um para os limites mais comuns."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Como testo um limite de caracteres?

Com três tamanhos: um a menos que o limite, exatamente o limite e um a mais. É a análise de valor limite aplicada ao tamanho, e o defeito se esconde na borda: um campo que guarda 49 e 50 caracteres e corta 51 sem avisar parece correto com qualquer texto mais curto. O campo precisa guardar os dois primeiros inteiros. O terceiro ele pode recusar com uma mensagem, ou parar de aceitar texto no limite de forma visível, mas nunca guardar um valor cortado sem dizer.

## O que é um counterstring?

Um texto de números e asteriscos, como `*3*5*7*10*`, em que cada número é a posição do asterisco que vem depois dele. Quando um campo corta o texto, o último número diz onde: um valor salvo que termina em `*48*` significa que o campo guardou 48 caracteres. Cada texto abaixo é um counterstring do tamanho exato indicado.

## 10 caracteres

{{< limit-text 10 >}}

## 50 caracteres

{{< limit-text 50 >}}

## 100 caracteres

{{< limit-text 100 >}}

## 255 caracteres

{{< limit-text 255 >}}

## 500 caracteres

{{< limit-text 500 >}}

## 1000 caracteres

{{< limit-text 1000 >}}

## 50 caracteres são sempre 50?

Não. “50 caracteres” é um número diferente para cada parte de um aplicativo. O `maxlength` de um navegador conta unidades UTF-16, então um emoji vale duas. Uma coluna de banco de dados pode contar caracteres ou bytes, e uma letra fora do ASCII, como o ã, ocupa dois bytes ou mais. Uma pessoa conta o que vê. Os mesmos 50 caracteres, feitos de letras diferentes:

{{< limit-fills >}}

Um campo que guarda cinquenta letras `a` e corta um dos outros textos mostrou o que ele conta de verdade. [nkb boundary](/docs/cli/boundary/) explica qual parte de um aplicativo conta o quê.

## Como consigo texto para outro limite?

Na paleta, **Length limit**, na janela de valores, aceita qualquer limite, contado em caracteres, pontos de código, unidades UTF-16 ou bytes. Depois os atalhos digitam os valores um a um: letras, caracteres de vários bytes, emojis e counterstrings. Na linha de comando:

```console
$ nkb boundary --max-length 72 --format lines
```

Os textos desta página vêm da mesma função, então são exatamente os que a paleta digita. Para outros valores que vale a pena testar em um campo de texto, veja os [casos de teste para um campo de texto](/test-cases-for-a-text-field/).
