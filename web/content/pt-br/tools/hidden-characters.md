---
title: Detector de caracteres invisíveis
url: /pt-br/ferramentas/detector-de-caracteres-invisiveis/
seoTitle: Detector de caracteres invisíveis - encontrar e remover
description: Cole um texto e encontre espaços de largura zero, espaços inseparáveis e outros caracteres ocultos. Veja onde estão e copie o texto sem eles.
lead: "Cole um texto para ver cada caractere que não aparece: onde ele está, como se chama e o texto sem ele."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## O que é um caractere invisível?

Um caractere que ocupa um lugar no texto e não mostra nada na tela, ou só um vão. A maioria existe por um motivo: um diz onde uma palavra longa pode quebrar, outro junta vários emojis em um só, um terceiro mantém um número e sua unidade na mesma linha. Eles viram problema quando viajam com um texto copiado para um lugar que não os espera. Uma senha com um espaço de largura zero no fim é outra senha. Um nome com um espaço inseparável não é encontrado por uma busca com um espaço comum.

Os mais frequentes:

| Caractere | Nome | De onde costuma vir |
|---|---|---|
| `U+00A0` | espaço inseparável | páginas web, processadores de texto, pontuação francesa |
| `U+200B` | espaço de largura zero | páginas web que deixam quebrar uma palavra longa ou um endereço |
| `U+FEFF` | marca de ordem de bytes (BOM) | o começo de um arquivo salvo por um programa do Windows |
| `U+00AD` | hífen opcional | e-books e páginas web que separam sílabas |
| `U+202F` | espaço estreito inseparável | números com espaços, pontuação francesa, alguns chatbots |
| `U+200E`, `U+200F` | marcas de direção | texto misturado com árabe ou hebraico, datas copiadas do Windows |
| `U+2800` | braille em branco | um nome “vazio” em um jogo ou aplicativo de mensagens |

## O que muda no texto limpo?

- Um caractere que só se esconde **é removido**: um espaço de largura zero, um hífen opcional, uma marca de direção, um caractere de controle.
- Um espaço de outro tipo vira um **espaço comum**, e uma quebra de linha de outro tipo, uma quebra comum, para as palavras não se juntarem.
- Um caractere de que o texto precisa **fica**. Um emoji de família são três emojis unidos por dois caracteres invisíveis, e sem eles se separa em três pessoas. O persa e o híndi escrevem algumas palavras com os mesmos caracteres.

Espaços, tabulações e quebras de linha comuns ficam como estão, também no começo e no fim. Se o texto começa ou termina com um espaço, a ferramenta avisa.

## O ChatGPT coloca caracteres ocultos nos textos?

Às vezes há espaços incomuns neles. Em 2025, o espaço estreito inseparável, `U+202F`, foi encontrado em respostas longas de alguns modelos do ChatGPT. Cole o texto acima e você vai ver se o seu tem algum.

Eles não provam nada sobre quem escreveu o texto. Os mesmos espaços vêm de processadores de texto e páginas web, e o texto de um chatbot muitas vezes não tem nenhum. Removê-los não muda uma palavra e não faz um texto passar por um programa que julga o jeito de escrever.

## Caracteres ocultos podem carregar uma mensagem?

Sim. O Unicode tem um conjunto de caracteres de etiqueta, um para cada letra, que não mostram nada, e uma sequência de seletores de variação depois de um único emoji pode guardar um texto inteiro. Uma pessoa não vê nada. Um programa que lê o texto, inclusive um chatbot, consegue ler tudo, e por isso eles são usados para passar instruções a um chatbot ou palavras por um filtro de e-mail. Quando a ferramenta encontra uma mensagem, mostra o que ela diz.

## O que ela não encontra?

- **Letras parecidas com outras**, como a letra cirílica `U+0430` no lugar do `a` latino. Elas aparecem, então não há nada oculto. [Comparar dois textos](/tools/compare-two-texts/) as encontra.
- **Texto escondido pela aparência**: letras brancas em fundo branco ou fonte de tamanho zero. Colado aqui como texto simples, ele aparece.
- **Quebras de linha, no Firefox para Windows e macOS.** Esse navegador transforma as quebras de linha do Windows em quebras simples antes que qualquer página veja o que foi colado.

Um texto pode ter até 200.000 caracteres.

## Como testo meu próprio formulário com eles?

Digite-os nele e veja o que ele guarda. O pacote [whitespace](/packs/whitespace/) tem esses caracteres como valores prontos, cada um com o que quebra, e as [strings de teste Unicode](/unicode-test-strings/) cobrem o resto dos textos difíceis. Em um terminal, `nkb tool inspect` diz o mesmo sobre um arquivo: [nkb tool inspect](/docs/cli/tool/inspect/).
