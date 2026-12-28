---
title: 面向 AI 助手的测试数据 MCP 服务器
linkTitle: AI 助手 (MCP)
seoTitle: 测试数据 MCP 服务器 - 用于 Claude Code 和 Codex
description: 让 Claude Code、VS Code、Codex 或其他 AI 助手在为你编写测试时，从 Naughty Keyboard 获取会弄坏表单的值。介绍如何添加 MCP 服务器和怎样提问。
lead: 让为你编写测试的 AI 助手从 Naughty Keyboard 取值，每个值都附带它会弄坏什么，以及正确的应用会怎么做。
source: "91a3ee53c583"
---

## 助手能得到什么？

让它为表单的输入框编写测试，它就可以从数据集里取值，而不是自己编造。每个值都附带它通常会弄坏什么，以及正确的应用会怎样处理，所以测试能检查的不只是没有崩溃。没有人看得见的字符会以转义序列的形式出现，例如 `\u200b`，因此不会在进入你代码的途中丢失。

连接它们的是 Model Context Protocol，即 MCP，大多数带有助手的应用都支持。应用在需要时会在你的计算机上启动 `nkb mcp`，用完后再停止它。

## 怎样添加它？

你需要比 0.7.0 更新的 Naughty Keyboard 版本。

1. [下载](/download/)命令行程序 `nkb`，并把它放在可以长期保留的位置，因为应用会记住它在哪里。
2. 运行 `nkb mcp allow`。在此之前，助手什么也得不到，而且只需运行一次，就对所有应用生效。面板设置里的 AI 助手开关作用相同。
3. 运行 `nkb mcp config` 查看它认识哪些应用，然后加上你所用应用的名称再运行一次：

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. 按第一行说的做。对大多数应用来说，答案是一小段文本，以及要把它放进去的设置文件的名称。`nkb` 自己不会更改任何设置。

它认识 Claude Desktop、Claude Code、VS Code、Codex、Gemini CLI、Grok Build、Kimi Code 和 Qwen Code。对于在你的计算机上启动 MCP 服务器的任何其他应用，`nkb mcp config other` 会给出命令及其参数。

## 我可以让它做什么？

像跟人说话那样写就行。几个例子：

- “为注册表单的邮箱输入框写测试。值从 Naughty Keyboard 里取。”
- “评论最多 255 个字符。我应该输入什么来试？”
- “这两个名字看起来一样，比较却失败了。为什么？”
- “这段文本里藏着什么吗？”

然后助手会从七个工具中选择一个。当应用询问是否可以使用某个工具时，你会看到这些名称：

| 工具 | 它回答什么 |
|---|---|
| `list_packs` | 有哪些数据集，每个用来做什么，适合哪些种类的输入框 |
| `get_values` | 适合某一种输入框的值，例如 `email` 或 `date`，或者某个数据集的值 |
| `find_values` | 用英文单词找到的值，例如 “leap year” |
| `boundary_values` | 刚好在限制之内、正好等于限制、刚好超出限制的值：长度、数字范围或日期范围 |
| `inspect_text` | 一段文本里有什么，包括没有人看得见的字符 |
| `compare_texts` | 两段看起来一样的文本为什么不相等 |
| `check_pack` | 你正在编写的数据集是否遵守规则，与 [`nkb lint`](/docs/cli/lint/) 的结论相同 |

在能够显示它们的应用里，还有三段现成的对话：`test_a_field`、`write_field_tests` 和 `why_not_equal`。每一段都会询问它需要知道的内容，例如输入框和它的限制。

采用助手写的内容之前，请先读一遍。模型仍有可能在途中改动某个值。它写的某行代码里到底有什么，[不可见字符检测](/tools/hidden-characters/)可以显示出来。

你交给它的文本也可能遇到同样的事。模型重写你粘贴的内容时，不常见的空格很容易变成普通空格，于是它会说两段文本相同，而你的文本其实并不相同。要确切知道，请[在本网站上对比它们](/tools/compare-two-texts/)：那个页面会原封不动地接收两段文本。

## 它看到什么，这些内容去了哪里？

- **在你允许之前，它是关闭的。**`nkb mcp deny` 会再次关闭它，对正在运行的应用也有效。
- **它在你的计算机上运行**，不打开任何网络连接。它不写入文件，也不打开助手指定的文件。
- **它从不向窗口里输入内容，也不碰剪贴板。** 负责输入的命令 [`nkb send`](/docs/cli/send/) 不在这些工具之中，所以助手在别处读到的任何文本都无法让它替你输入。
- **助手只能得到内置的数据集。** 你自己的数据集和你团队的数据集都留在你这里。
- **你对助手说的话会发送给它的提供商**，包括你让它在这里检查或对比的文本。Naughty Keyboard 不会改变这一点。

应用通常会为它启动的服务器保留日志。每当助手使用一个工具，`nkb` 就在其中写一行：是哪个工具，以及它有没有回答。你让它查看的文本绝不会出现在里面。

## 那些看起来像攻击的值呢？

有几个数据集包含众所周知的转义检查，在面板里标有 `offensive`。助手得到它们时也带有同样的标记，并附带说明：只能用于属于你的系统，或者你获准测试的系统。这一点对你同样适用。
