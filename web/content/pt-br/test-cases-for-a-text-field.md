---
title: Casos de teste para um campo de texto
url: /pt-br/guias/casos-de-teste-campo-de-texto/
seoTitle: Casos de teste para um campo de texto - exemplos reais
description: "Exemplos de casos de teste para um campo de texto, valor por valor: vazio e invisível, limites de tamanho, Unicode, números, datas e exportação."
lead: Um campo de texto se testa com os valores que ele vai receber de verdade, não só com aquele para o qual o formulário foi pensado. Estes são os casos, cada um com um valor real e o que ele costuma quebrar.
source: "aa22de773741"
---

## Com o que um campo de texto deve ser testado?

Com o que usuários e dados colocam nele de verdade, além do nome para o qual o formulário foi pensado: nada, espaços que ninguém vê, um valor exatamente no limite de tamanho e outro logo acima, letras fora do ASCII, números e datas escritos de outro jeito, palavras que um analisador lê como outra coisa e caracteres que só dão problema na exportação. As seções abaixo tratam deles um por um. Cada valor vem do [catálogo](/packs/), com o que costuma quebrar, e leva ao que um aplicativo correto faz no lugar.

## O que verifico depois de cada valor?

As mesmas cinco coisas, sempre:

1. **Foi salvo como digitado?** Abra o registro de novo e compare.
2. **O navegador e o servidor concordam?** Um valor que o formulário aceita e o servidor recusa, ou o contrário, é um dos achados mais comuns.
3. **A mensagem diz qual é o problema?** “Entrada inválida” para um valor com um caractere a mais já é um defeito.
4. **Ele sobrevive ao caminho completo?** Busque, edite, veja em uma lista.
5. **Ele sobrevive à exportação?** Abra o CSV ou a planilha que o aplicativo gera.

## Vazio, espaços e caracteres invisíveis

Teste a fronteira entre vazio e preenchido. Um campo que remove espaços de um lado e não do outro termina com um valor vazio para uma camada e preenchido para a seguinte.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Para saber se um texto que você já tem esconde um caractere assim, cole-o no [detector de caracteres invisíveis](/tools/hidden-characters/).

## Tamanho e limites

Teste um caractere a menos que o limite, o próprio limite e um a mais, e depois um valor muito acima. Verifique se o limite conta caracteres ou bytes: em UTF-8, uma letra fora do ASCII é um caractere e dois bytes ou mais. A página [texto de tamanho exato](/character-limit-test-text/) tem textos prontos para copiar.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Letras fora do ASCII e Unicode

Teste as letras que os seus usuários têm no nome e os caracteres que mudam como o texto é contado, comparado ou desenhado.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Palavras que um analisador lê como outra coisa

Teste as palavras que significam “sem valor”, “falso” ou “não é um número” para algum programa entre o campo e o banco de dados.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Números

Teste o menor e o maior valor que o campo aceita e os números logo fora deles, os extremos do tipo numérico, um valor negativo onde ninguém esperava e números escritos como em outro país. Para os limites do seu próprio campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) gera os valores.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Datas

Teste o primeiro e o último dia que o campo aceita e os dias logo fora deles, datas que não existem, datas que podem ser lidas de duas formas e anos fora do intervalo comum. Para o intervalo do seu próprio campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) gera os valores.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Valores que só quebram na exportação

Teste o que acontece depois do formulário. Um valor que passa pela validação ainda pode quebrar o arquivo que o aplicativo exporta e a planilha de quem o abrir.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Nomes de arquivos

Teste um campo cujo valor vira nome de arquivo com nomes que um sistema de arquivos recusa ou lê de outro jeito.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Como passo por todos rapidamente?

Com a paleta, um atalho por valor: clique no campo, pressione {{< kbd "Alt+Shift+N" >}}, veja o resultado e pressione de novo para o próximo. Quando um valor quebra algo, {{< kbd "Alt+Shift+B" >}} copia um bloco de relatório para o ticket. O guia de [primeiros passos](/docs/getting-started/) leva cerca de dois minutos.

Para um teste automatizado, `nkb emit` imprime qualquer pacote como JSON, CSV ou um valor por linha:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

O catálogo tem {{< count "value" >}} valores em {{< count "pack" >}} pacotes, e [as páginas dos pacotes](/packs/) mostram todos eles.
