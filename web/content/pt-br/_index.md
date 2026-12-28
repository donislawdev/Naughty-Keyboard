+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: dados de teste que quebram formulários"
description = "Digite valores de teste difíceis em qualquer campo com um atalho: espaços invisíveis, datas impossíveis, fórmulas, textos longos. Grátis e sem conexão."

[hero]
eyebrow = "GUI + CLI"
title = "Seu formulário funciona."
turn = "Até alguém digitar isto."
lead = "**Naughty Keyboard** digita o próximo valor difícil no campo à sua frente, com um único atalho. São {values} valores em {packs} pacotes, e cada um diz o que costuma quebrar e o que um aplicativo correto faz no lugar."
facts = [
  "Grátis e de código aberto, GPL-3.0",
  "Sem telemetria e sem conexão de rede",
  "Digita no Windows, macOS e Linux",
]
chord_says = "digita o próximo valor"
rows_label = "Quatro valores e o que eles fazem com um formulário"
rows = [
  { ref = "magic-values/word-null", says = "volta vazio" },
  { ref = "export-breakers/formula-equals", says = "é exportado como fórmula" },
  { ref = "dates-impossible/feb-30", says = "vira 2 de março" },
  { ref = "whitespace/trailing-space", says = "conta não encontrada" },
]

[tools]
eyebrow = "Ferramentas online"
title = "Confira um texto aqui mesmo, sem instalar nada"
text = "Encontre caracteres ocultos, conte os que você vê, compare dois textos que parecem iguais ou crie um texto de tamanho exato. As ferramentas rodam no seu navegador e o texto não sai da página."

[catalogue]
eyebrow = "O catálogo"
title = "Valores que seu formulário nunca viu"
text = "Eles não são engenhosos nem secretos. A maioria vem de usuários e dados reais, alguns são verificações clássicas de escape, e ninguém os digita à mão porque é cansativo."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Casos de teste para um campo de texto, valor por valor" }

[steps]
eyebrow = "Como funciona"
title = "Três passos, e o cursor não sai do campo"
items = [
  { title = "Clique em um campo", text = "Em qualquer aplicativo: um navegador, um programa de desktop, um terminal." },
  { title = "Pressione", chord = "Alt+Shift+N", text = "A paleta limpa a linha e digita o próximo valor do pacote. Ela nunca toma o foco do teclado, então o cursor fica onde você o deixou." },
  { title = "Veja o resultado", text = "Quando um valor quebra algo, [[Alt+Shift+B]] copia um bloco de relatório para o ticket: qual valor, como foi digitado, qual o tamanho e se chegou inteiro." },
]

[packs]
eyebrow = "{packs} pacotes, {values} valores"
title = "Escolha um pacote conforme o que você está testando"
text = "Cada valor diz o que costuma quebrar e o que um aplicativo correto faz. Os pacotes podem ser usados de graça sob a licença CC BY 4.0."
link = "Todos os pacotes e valores"

[cli]
eyebrow = "Linha de comando"
title = "Feito também para scripts"
text = "`nkb` imprime qualquer pacote como JSON, CSV ou um valor por linha, com escape ou puro. Os valores vão para a saída padrão e o resumo vai para a saída de erro, então um arquivo redirecionado contém só valores. Cada comando tem códigos de saída que um pipeline pode verificar."
link = "Todos os comandos e opções"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "O que ele nunca faz"
title = "Uma ferramenta que digita em outras janelas precisa merecer confiança"
text = "Cada item é uma promessa, e a maioria é vigiada por um teste no repositório que faz a compilação falhar se ela for quebrada."
link = "O que ele lê, o que grava e como verificar"
items = [
  { title = "Nenhuma conexão de rede", text = "Sem telemetria, sem busca por atualizações, nada é baixado enquanto ele roda." },
  { title = "Não lê o conteúdo das janelas", text = "Só o tipo de controle que está com o foco e o nome do arquivo do programa. Nunca um título, um texto ou um valor." },
  { title = "Área de transferência só quando você pede", text = "O bloco de relatório, o modo de área de transferência e os botões Copy gravam nela, e uma caixa da janela Tools a lê quando você cola algo, sempre depois de uma tecla ou de um clique. Ele nunca cola nada em outro programa por você." },
  { title = "Sem interceptar o teclado", text = "Os atalhos são registrados no sistema, que só avisa sobre essas combinações e sobre nenhuma outra tecla." },
  { title = "Sem direitos de administrador", text = "Ele não pede e não eleva os próprios privilégios." },
  { title = "Um pacote vale inteiro ou não vale", text = "Um arquivo de pacote é verificado antes de ser lido e recusado em qualquer erro." },
]

[cta]
title = "Encontre antes dos seus usuários"
text = "Grátis, sem conta e sem telemetria. A paleta e a linha de comando, para Windows, macOS e Linux."
+++
