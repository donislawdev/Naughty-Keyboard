---
title: Contador de caracteres
url: /pt-br/ferramentas/contador-de-caracteres/
seoTitle: Contador de caracteres online - com e sem espaços, bytes
description: Conte os caracteres de um texto com e sem espaços, as palavras, as linhas e os bytes, e veja se ele cabe em um limite. No seu navegador, nada é enviado.
lead: Digite ou cole um texto para ver quantos caracteres, palavras e linhas ele tem. Informe um limite e você também vê se o texto cabe nele quando quem conta é um navegador, um banco de dados ou uma pessoa.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## O que cada número conta?

- **Caracteres** são o que você vê como um só: uma letra, um algarismo, um espaço, uma quebra de linha. Um emoji feito de várias partes é um, e uma letra com o seu acento também.
- **Sem espaços** deixa de fora os espaços, as tabulações e as quebras de linha.
- **Palavras** são os trechos entre espaços, então “guarda-chuva” é uma palavra, e um traço sozinho também.
- **Linhas** são as que você faz com a tecla Enter. Uma linha longa que se divide para caber na caixa continua sendo uma.

Os números mudam enquanto você digita. Um texto pode ter até cerca de um milhão de caracteres.

## Por que outro contador dá um número diferente?

Porque os programas contam o que guardam, não o que você vê. Um caractere na tela pode ser vários por dentro:

| Parece um caractere | Pontos de código | Unidades UTF-16 | Bytes |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, uma letra e um acento separado | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

E cada programa escolhe um dos jeitos de contar:

| Contado em | Quem conta assim |
|---|---|
| caracteres como uma pessoa os vê | quem escreveu “no máximo 50 caracteres” em uma especificação |
| pontos de código | `varchar(n)` no PostgreSQL, `len()` em Python |
| unidades UTF-16 | `maxlength` em um navegador, `length` em JavaScript e Java, `nvarchar(n)` no SQL Server |
| bytes | `varchar(n)` no SQL Server, `strlen()` em PHP, `len()` em Go |

É por isso que um formulário pode aceitar um texto que o banco de dados depois corta. A quebra de linha é uma armadilha à parte: ela vale um caractere para o `maxlength` e dois quando o formulário é enviado.

## Como contar caracteres no Excel e no Word?

- **No Excel**, digite **=NÚM.CARACT(A1)** em uma célula vazia para ver o tamanho do texto da célula A1, com os espaços. Muitos emojis contam como dois, ou como um em uma pasta de trabalho com a [versão de compatibilidade 2](https://support.microsoft.com/excel/compatibility-versions).
- **No Word**, clique no número de palavras na barra da parte de baixo da janela. Uma janela pequena mostra os caracteres, com e sem espaços, e as linhas.

## Como testar um limite em um formulário?

Esta página diz o tamanho de um texto. Para ver onde um campo corta, você precisa do contrário, um texto de tamanho exato: um logo abaixo do limite, um exatamente no limite e um acima dele. [Crie um aqui](/character-limit-test-text/), com os mesmos quatro jeitos de contar. Se o seu texto veio de uma página da web ou de um chatbot e o número parece alto demais, procure [caracteres invisíveis](/tools/hidden-characters/) nele.
