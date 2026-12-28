---
title: Comparar dois textos
url: /pt-br/ferramentas/comparar-dois-textos/
seoTitle: Comparar dois textos online - ache a diferença oculta
description: "Dois textos parecem iguais e não são? Cole os dois e veja cada caractere que difere, com seu nome Unicode: letras parecidas, espaços ocultos, acentos."
lead: Para dois textos que parecem iguais e são tratados como diferentes. Cole os dois para ver se são iguais e cada caractere que difere, com o nome dele.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Quando isso ajuda?

Quando seus olhos dizem “iguais” e um programa diz “não”: um login que falha com um nome digitado certo, uma busca que não encontra uma palavra que está bem ali, duas linhas de uma planilha que não batem, uma verificação que deixa passar o mesmo nome duas vezes. Uma comparação comum marca a linha. Esta diz qual é o caractere, mesmo quando ele não aparece.

## Por que dois textos que parecem iguais não são?

Há cinco motivos comuns, e a ferramenta diz qual é:

- **Um acento escrito de duas formas.** `é` pode ser um só caractere ou um `e` seguido de um acento separado. O macOS guarda nomes de arquivos da segunda forma, e a maioria dos teclados digita a primeira.
- **Um caractere oculto**, como um espaço de largura zero ou um espaço inseparável que veio com um texto copiado. O [detector de caracteres invisíveis](/tools/hidden-characters/) encontra e remove esses caracteres em um único texto.
- **Um espaço ou uma quebra de linha no começo ou no fim**, que uma célula ou linha copiada costuma trazer.
- **Uma letra de outro alfabeto com a mesma aparência.** A letra cirílica `U+0430` parece o `a` latino. É assim que se monta o endereço falso de um banco.
- **Outra forma do mesmo caractere**: um `Ａ` largo digitado em um teclado japonês, ou `ﬁ` como um só sinal, copiado de um PDF.

## Maiúsculas e minúsculas são diferentes?

Sim. Cada caractere conta, então `Anna` e `anna` são diferentes, e a ferramenta mostra as duas letras.

## Qual pode ser o tamanho dos textos?

Até 200.000 caracteres cada um. Quando os dois têm pouco em comum, não existe uma lista útil de diferenças, e a ferramenta diz isso em vez de desenhar uma.

## Dá para fazer isso pela linha de comando?

Sim. `nkb tool compare` dá a mesma resposta sobre dois arquivos, e o código de saída diz se há diferença, então um script pode consultá-lo. Veja [nkb tool compare](/docs/cli/tool/compare/). Para testar como o seu próprio sistema trata esses pares, use o pacote [look-alike-pairs](/packs/look-alike-pairs/).
