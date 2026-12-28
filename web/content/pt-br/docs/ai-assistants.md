---
title: Servidor MCP com dados de teste para assistentes de IA
url: /pt-br/servidor-mcp/
linkTitle: Assistentes de IA (MCP)
seoTitle: Servidor MCP com dados de teste para Claude Code e Codex
description: Deixe o Claude Code, VS Code, Codex ou outro assistente de IA pegar do Naughty Keyboard os valores que quebram formulários ao escrever seus testes.
lead: Deixe o assistente de IA que escreve seus testes pegar os valores do Naughty Keyboard, cada um com o que ele quebra e o que um aplicativo correto faz.
source: "91a3ee53c583"
---

## O que o assistente recebe?

Peça testes para um campo de formulário, e ele pode pegar os valores dos pacotes em vez de inventá-los. Cada um vem com o que costuma quebrar e o que um aplicativo correto faz com ele, então o teste pode verificar mais do que a ausência de uma falha total. Um caractere que ninguém vê chega como sequência de escape, por exemplo `\u200b`, e não se perde no caminho até o seu código.

A conexão é o Model Context Protocol, MCP, que a maioria dos aplicativos de assistentes fala. O aplicativo inicia `nkb mcp` no seu computador quando precisa e o encerra quando termina.

## Como adiciono?

Você precisa de uma versão do Naughty Keyboard mais recente que a 0.7.0.

1. [Baixe](/download/) o `nkb`, o programa de linha de comando, e coloque-o onde ele possa ficar, porque o aplicativo guarda o lugar.
2. Execute `nkb mcp allow`. Antes disso os assistentes não recebem nada, e uma vez basta para todos os aplicativos. A opção de assistentes de IA nas configurações da paleta faz o mesmo.
3. Execute `nkb mcp config` para ver os aplicativos que ele conhece, e de novo com o nome do seu:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Faça o que a primeira linha diz. Para a maioria dos aplicativos, a resposta é um trecho de texto e o nome do arquivo de configuração onde ele entra. O `nkb` não muda nenhuma configuração por conta própria.

Ele conhece Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code e Qwen Code. Para qualquer outro aplicativo que inicie servidores MCP no seu computador, `nkb mcp config other` dá o comando e o argumento.

## O que posso pedir?

Escreva como para uma pessoa. Alguns exemplos:

- “Escreva testes para o campo de e-mail do formulário de cadastro. Pegue os valores do Naughty Keyboard.”
- “O comentário aceita até 255 caracteres. O que devo digitar nele?”
- “Esses dois nomes parecem iguais e a comparação falha. Por quê?”
- “Há algo oculto neste texto?”

O assistente então escolhe uma das sete ferramentas. Você vê os nomes quando o aplicativo pergunta se pode usar uma:

| Ferramenta | O que ela responde |
|---|---|
| `list_packs` | Quais pacotes existem, para que serve cada um e a quais tipos de campo ele se aplica |
| `get_values` | Os valores para um tipo de campo, como `email` ou `date`, ou os de um pacote |
| `find_values` | Os valores encontrados por palavras em inglês, como “leap year” |
| `boundary_values` | Os valores logo dentro, exatamente na borda e logo fora de um limite: um tamanho, um intervalo de números ou de datas |
| `inspect_text` | O que há em um texto, incluindo os caracteres que ninguém vê |
| `compare_texts` | Por que dois textos que parecem iguais não são |
| `check_pack` | Se um pacote que você está escrevendo segue as regras, como diz o [`nkb lint`](/docs/cli/lint/) |

Há também três conversas prontas, nos aplicativos que as mostram: `test_a_field`, `write_field_tests` e `why_not_equal`. Cada uma pergunta o que precisa saber, como o campo e o limite dele.

Leia o que o assistente escreveu antes de guardar. Um modelo ainda pode mudar um valor no caminho. O [detector de caracteres invisíveis](/tools/hidden-characters/) mostra o que há de verdade em uma linha do código dele.

O mesmo pode acontecer com um texto que você dá a ele. Quando um modelo copia o que você colou, ele transforma com facilidade um espaço incomum em um comum, e depois diz que dois textos são iguais quando os seus não são. Para ter certeza, [compare os dois neste site](/tools/compare-two-texts/): aquela página recebe os dois como eles são.

## O que ele vê e para onde isso vai?

- **Ele fica desativado até você permitir.** `nkb mcp deny` o desativa de novo, também para um aplicativo que já está aberto.
- **Ele roda no seu computador** e não abre nenhuma conexão de rede. Não grava arquivos e não abre nenhum que o assistente indicar.
- **Ele nunca digita em uma janela e nunca toca na área de transferência.** O comando que digita, [`nkb send`](/docs/cli/send/), não está entre as ferramentas, então nenhum texto que o assistente leia por aí pode fazer com que ele digite por você.
- **O assistente recebe só os pacotes embutidos.** Os seus e os da sua equipe ficam com você.
- **O que você diz a um assistente vai para o fornecedor dele**, e isso inclui um texto que você peça para examinar ou comparar aqui. O Naughty Keyboard não muda nada disso.

O aplicativo costuma manter um registro dos servidores dele. Ali o `nkb` escreve uma linha cada vez que o assistente usa uma ferramenta: qual, e se ela respondeu. O texto que você pediu para ele olhar nunca aparece.

## E os valores que parecem ataques?

Alguns pacotes contêm as verificações clássicas de escape, marcadas como `offensive` na paleta. O assistente as recebe com a mesma marca e com a orientação de usá-las só em sistemas que são seus ou que você tem permissão para testar. Isso vale para você também.
