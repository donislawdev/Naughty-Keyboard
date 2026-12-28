---
title: 給 AI 助理的測試資料 MCP 伺服器
linkTitle: AI 助理 (MCP)
seoTitle: 測試資料 MCP 伺服器 - 用於 Claude Code 和 Codex
description: 讓 Claude Code、VS Code、Codex 或其他 AI 助理在為你撰寫測試時，從 Naughty Keyboard 取得會弄壞表單的值。說明如何加入 MCP 伺服器和怎麼提問。
lead: 讓為你撰寫測試的 AI 助理從 Naughty Keyboard 取值，每個值都附上它會弄壞什麼，以及正確的應用程式會怎麼做。
source: "91a3ee53c583"
---

## 助理能得到什麼？

請它為表單的欄位撰寫測試，它就可以從資料集裡取值，而不是自己編造。每個值都附上它通常會弄壞什麼，以及正確的應用程式會怎麼處理，所以測試能檢查的不只是沒有當掉。沒有人看得見的字元會以跳脫序列的形式出現，例如 `\u200b`，因此不會在進入你程式碼的途中遺失。

連接它們的是 Model Context Protocol，也就是 MCP，大多數帶有助理的應用程式都支援。應用程式在需要時會在你的電腦上啟動 `nkb mcp`，用完後再停止它。

## 怎麼加入它？

你需要比 0.7.0 更新的 Naughty Keyboard 版本。

1. [下載](/download/)命令列程式 `nkb`，並把它放在可以長期保留的位置，因為應用程式會記住它在哪裡。
2. 執行 `nkb mcp allow`。在此之前，助理什麼也得不到，而且只需執行一次，就對所有應用程式生效。面板設定裡的 AI 助理開關作用相同。
3. 執行 `nkb mcp config` 查看它認得哪些應用程式，然後加上你所用應用程式的名稱再執行一次：

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. 照第一行說的做。對大多數應用程式來說，答案是一小段文字，以及要把它放進去的設定檔名稱。`nkb` 自己不會變更任何設定。

它認得 Claude Desktop、Claude Code、VS Code、Codex、Gemini CLI、Grok Build、Kimi Code 和 Qwen Code。對於在你的電腦上啟動 MCP 伺服器的任何其他應用程式，`nkb mcp config other` 會給出命令及其引數。

## 我可以請它做什麼？

像跟人說話那樣寫就行。幾個例子：

- 「為註冊表單的電子郵件欄位寫測試。值從 Naughty Keyboard 裡取。」
- 「留言最多 255 個字元。我應該輸入什麼來試？」
- 「這兩個名字看起來一樣，比對卻失敗了。為什麼？」
- 「這段文字裡藏著什麼嗎？」

然後助理會從七個工具中選擇一個。當應用程式詢問是否可以使用某個工具時，你會看到這些名稱：

| 工具 | 它回答什麼 |
|---|---|
| `list_packs` | 有哪些資料集，每個用來做什麼，適合哪些種類的欄位 |
| `get_values` | 適合某一種欄位的值，例如 `email` 或 `date`，或某個資料集的值 |
| `find_values` | 用英文單字找到的值，例如「leap year」 |
| `boundary_values` | 剛好在限制之內、正好等於限制、剛好超出限制的值：長度、數字範圍或日期範圍 |
| `inspect_text` | 一段文字裡有什麼，包括沒有人看得見的字元 |
| `compare_texts` | 兩段看起來一樣的文字為什麼不相等 |
| `check_pack` | 你正在撰寫的資料集是否遵守規則，與 [`nkb lint`](/docs/cli/lint/) 的結論相同 |

在能夠顯示它們的應用程式裡，還有三段現成的對話：`test_a_field`、`write_field_tests` 和 `why_not_equal`。每一段都會詢問它需要知道的內容，例如欄位和它的限制。

採用助理寫的內容之前，請先讀一遍。模型仍有可能在途中改動某個值。它寫的某行程式碼裡到底有什麼，[隱形字元偵測](/tools/hidden-characters/)可以顯示出來。

你交給它的文字也可能遇到同樣的事。模型重寫你貼上的內容時，不常見的空格很容易變成一般空格，於是它會說兩段文字相同，而你的文字其實並不相同。要確切知道，請[在本網站上比對它們](/tools/compare-two-texts/)：那個頁面會原封不動地接收兩段文字。

## 它看到什麼，這些內容去了哪裡？

- **在你允許之前，它是關閉的。**`nkb mcp deny` 會再次關閉它，對正在執行的應用程式也有效。
- **它在你的電腦上執行**，不開啟任何網路連線。它不寫入檔案，也不開啟助理指定的檔案。
- **它從不在視窗裡輸入內容，也不碰剪貼簿。** 負責輸入的命令 [`nkb send`](/docs/cli/send/) 不在這些工具之中，所以助理在別處讀到的任何文字都無法讓它替你輸入。
- **助理只能得到內建的資料集。** 你自己的資料集和你團隊的資料集都留在你這裡。
- **你對助理說的話會傳送給它的供應商**，包括你請它在這裡檢查或比對的文字。Naughty Keyboard 不會改變這一點。

應用程式通常會為它啟動的伺服器保留記錄檔。每當助理使用一個工具，`nkb` 就在其中寫一行：是哪個工具，以及它有沒有回答。你請它查看的文字絕不會出現在裡面。

## 那些看起來像攻擊的值呢？

有幾個資料集包含眾所周知的跳脫檢查，在面板裡標有 `offensive`。助理得到它們時也帶有同樣的標記，並附上說明：只能用於屬於你的系統，或你獲准測試的系統。這一點對你同樣適用。
