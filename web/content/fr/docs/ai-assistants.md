---
title: Serveur MCP de données de test pour les assistants IA
url: /fr/serveur-mcp/
linkTitle: Assistants IA (MCP)
seoTitle: Serveur MCP de données de test pour Claude Code et Codex
description: Laissez Claude Code, VS Code, Codex ou un autre assistant IA prendre dans Naughty Keyboard les valeurs qui cassent les formulaires quand il écrit vos tests.
lead: Laissez l'assistant IA qui écrit vos tests prendre ses valeurs dans Naughty Keyboard, chacune avec ce qu'elle casse et ce que fait une application correcte.
source: "91a3ee53c583"
---

## Que reçoit l'assistant&nbsp;?

Demandez-lui des tests pour un champ de formulaire, et il peut prendre les valeurs dans les paquets au lieu de les inventer. Chacune arrive avec ce qu'elle casse d'habitude et ce qu'en fait une application correcte, le test peut donc vérifier plus que l'absence de plantage. Un caractère que personne ne voit arrive sous forme échappée, par exemple `\u200b`, et ne se perd pas en route vers votre code.

La connexion passe par le Model Context Protocol, MCP, que parlent la plupart des applications d'assistants. L'application démarre `nkb mcp` sur votre ordinateur quand elle en a besoin et l'arrête quand elle a fini.

## Comment l'ajouter&nbsp;?

Il vous faut une version de Naughty Keyboard plus récente que la 0.7.0.

1. [Téléchargez](/download/) `nkb`, le programme en ligne de commande, et placez-le là où il peut rester, car l'application retient son emplacement.
2. Lancez `nkb mcp allow`. Avant cela, les assistants ne reçoivent rien, et une seule fois suffit pour toutes les applications. L'interrupteur des assistants IA dans les réglages de la palette fait la même chose.
3. Lancez `nkb mcp config` pour voir les applications qu'il connaît, puis encore une fois avec le nom de la vôtre&nbsp;:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Faites ce que dit la première ligne. Pour la plupart des applications, la réponse est un morceau de texte et le nom du fichier de réglages où le mettre. `nkb` ne modifie lui-même aucun réglage.

Il connaît Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code et Qwen Code. Pour toute autre application qui démarre des serveurs MCP sur votre ordinateur, `nkb mcp config other` donne la commande et son argument.

## Que puis-je demander&nbsp;?

Écrivez comme à une personne. Quelques exemples&nbsp;:

- «&nbsp;Écris des tests pour le champ e-mail du formulaire d'inscription. Prends les valeurs dans Naughty Keyboard.&nbsp;»
- «&nbsp;Le commentaire accepte jusqu'à 255 caractères. Que faut-il y taper&nbsp;?&nbsp;»
- «&nbsp;Ces deux noms semblent identiques et la comparaison échoue. Pourquoi&nbsp;?&nbsp;»
- «&nbsp;Y a-t-il quelque chose de caché dans ce texte&nbsp;?&nbsp;»

L'assistant choisit alors l'un des sept outils. Vous voyez leurs noms quand l'application demande s'il peut en utiliser un&nbsp;:

| Outil | À quoi il répond |
|---|---|
| `list_packs` | Quels paquets existent, à quoi sert chacun et à quels types de champs il convient |
| `get_values` | Les valeurs pour un type de champ, comme `email` ou `date`, ou celles d'un paquet |
| `find_values` | Les valeurs que trouvent des mots en anglais, comme «&nbsp;leap year&nbsp;» |
| `boundary_values` | Les valeurs juste en deçà, exactement au bord et juste au-delà d'une limite&nbsp;: une longueur, une plage de nombres ou de dates |
| `inspect_text` | Ce que contient un texte, avec les caractères que personne ne voit |
| `compare_texts` | Pourquoi deux textes d'apparence identique ne sont pas égaux |
| `check_pack` | Si un paquet que vous écrivez respecte les règles, comme le dit [`nkb lint`](/docs/cli/lint/) |

Il y a aussi trois conversations toutes prêtes, dans les applications qui les affichent&nbsp;: `test_a_field`, `write_field_tests` et `why_not_equal`. Chacune vous demande ce qu'il lui faut, comme le champ et sa limite.

Lisez ce que l'assistant a écrit avant de le garder. Un modèle peut encore changer une valeur en route. Le [détecteur de caractères invisibles](/tools/hidden-characters/) montre ce que contient vraiment une ligne de son code.

La même chose peut arriver à un texte que vous lui donnez. Quand un modèle recopie ce que vous avez collé, il change facilement une espace inhabituelle en espace ordinaire, puis dit que deux textes sont égaux alors que les vôtres ne le sont pas. Pour en avoir le cœur net, [comparez-les vous-même](/tools/compare-two-texts/)&nbsp;: cette page prend les deux tels quels.

## Que voit-il, et où vont les données&nbsp;?

- **Il est désactivé tant que vous ne l'autorisez pas.** `nkb mcp deny` le désactive de nouveau, même pour une application déjà ouverte.
- **Il tourne sur votre ordinateur** et n'ouvre aucune connexion réseau. Il n'écrit aucun fichier et n'ouvre aucun fichier nommé par l'assistant.
- **Il ne tape jamais dans une fenêtre et ne touche jamais au presse-papiers.** La commande qui tape, [`nkb send`](/docs/cli/send/), ne fait pas partie des outils. Aucun texte lu par l'assistant ne peut donc le faire taper à votre place.
- **L'assistant ne reçoit que les paquets intégrés.** Vos propres paquets et ceux de votre équipe restent chez vous.
- **Ce que vous dites à un assistant part chez son fournisseur**, et donc aussi un texte que vous lui demandez d'examiner ou de comparer ici. Naughty Keyboard n'y change rien.

L'application tient en général un journal de ses serveurs. `nkb` y écrit une ligne chaque fois que l'assistant utilise un outil&nbsp;: lequel, et s'il a répondu. Le texte que vous lui avez fait regarder n'y figure jamais.

## Et les valeurs qui ressemblent à des attaques&nbsp;?

Certains paquets contiennent les vérifications classiques de l'échappement, marquées `offensive` dans la palette. L'assistant les reçoit avec la même marque et la consigne de ne les utiliser que sur des systèmes qui vous appartiennent ou que vous avez le droit de tester. Cela vaut aussi pour vous.
