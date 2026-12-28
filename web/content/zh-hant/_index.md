+++
source = "e20a421c1dc0"
title = "Naughty Keyboard：會弄壞表單的測試資料"
description = "一個快速鍵，就能在任何輸入欄位裡輸入棘手的測試值：看不見的空格、不存在的日期、公式、超長文字。免費開源，支援 Windows、macOS 和 Linux。"

[hero]
eyebrow = "GUI + CLI"
title = "你的表單運作正常。"
turn = "直到有人輸入這個。"
lead = "**Naughty Keyboard** 用一個快速鍵，把下一個棘手的值輸入到你眼前的欄位裡。目錄中有 {packs} 個資料集、{values} 個值，每個值都寫明它通常會弄壞什麼，以及正確的應用程式會怎麼做。"
facts = [
  "免費開源，GPL-3.0",
  "不收集使用資料，不連線網路",
  "可在 Windows、macOS 和 Linux 上輸入",
]
chord_says = "輸入下一個值"
rows_label = "四個值，以及它們對表單做了什麼"
rows = [
  { ref = "magic-values/word-null", says = "取回來是空的" },
  { ref = "export-breakers/formula-equals", says = "被匯出成公式" },
  { ref = "dates-impossible/feb-30", says = "變成 3 月 2 日" },
  { ref = "whitespace/trailing-space", says = "找不到帳號" },
]

[tools]
eyebrow = "線上工具"
title = "就在這裡檢查文字，不必安裝"
text = "找出隱藏字元，統計字數，比對兩段看起來一樣的文字，或產生長度完全符合要求的文字。工具在你的瀏覽器裡執行，文字不會離開這個頁面。"

[catalogue]
eyebrow = "目錄"
title = "你的表單還沒見過的值"
text = "它們既不巧妙，也不神祕。大多來自真實的使用者和真實的資料，有幾個是眾所周知的跳脫檢查。沒有人手動輸入它們，只是因為太枯燥。"
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "文字欄位測試案例，逐一說明每個值" }

[steps]
eyebrow = "使用方式"
title = "三個步驟，游標始終留在欄位裡"
items = [
  { title = "點一下某個欄位", text = "任何應用程式都可以：瀏覽器、桌面程式或終端機。" },
  { title = "按下", chord = "Alt+Shift+N", text = "面板會清空這一行，然後輸入資料集裡的下一個值。它從不搶走鍵盤焦點，所以游標一直停在你放的地方。" },
  { title = "查看結果", text = "如果某個值弄壞了什麼，按 [[Alt+Shift+B]] 就能複製一份可以貼進工單的報告：是哪個值、怎麼輸入的、有多長、有沒有完整送達。" },
]

[packs]
eyebrow = "{packs} 個資料集，{values} 個值"
title = "依照你要測試的內容選擇資料集"
text = "每個值都寫明它通常會弄壞什麼，以及正確的應用程式會怎麼做。資料集依 CC BY 4.0 授權免費使用。"
link = "所有資料集和值"

[cli]
eyebrow = "命令列"
title = "也適合指令碼使用"
text = "`nkb` 可以把任何資料集輸出成 JSON、CSV 或每行一個值，可以跳脫，也可以保持原樣。值寫到標準輸出，報告寫到標準錯誤，所以重新導向得到的檔案裡只有值。每個命令都有結束代碼，CI 流程可以據此判斷。"
link = "所有命令和選項"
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
eyebrow = "它絕不會做的事"
title = "會在其他視窗裡輸入內容的工具，必須值得信任"
text = "每一條都是承諾，其中大多由程式碼儲存庫裡的測試守護：承諾一旦被打破，建置就會失敗。"
link = "它讀取什麼、寫入什麼，以及如何查證"
items = [
  { title = "不使用網路", text = "不收集使用資料，不檢查更新，執行時不下載任何東西。" },
  { title = "不讀取視窗內容", text = "只看擁有焦點的控制項類型和所屬程式的檔名。絕不讀取標題、文字或值。" },
  { title = "只在你要求時使用剪貼簿", text = "報告、剪貼簿模式和 Copy 按鈕會寫入剪貼簿，Tools 視窗中有一個輸入框會在你貼上時讀取它，而且都只在你按鍵或點按之後。它從不替你把任何內容貼到其他程式裡。" },
  { title = "不監聽鍵盤", text = "它的快速鍵在系統中註冊，系統只會通知它這些組合鍵，不會通知任何其他按鍵。" },
  { title = "不需要系統管理員權限", text = "它不要求這種權限，也不會自行提升權限。" },
  { title = "資料集要嘛完整可用，要嘛完全不用", text = "資料集檔案在讀取之前會先接受檢查，只要有任何錯誤就會被拒絕。" },
]

[cta]
title = "搶在使用者之前發現問題"
text = "免費，不需要帳號，不收集使用資料。面板和命令列都支援 Windows、macOS 和 Linux。"
+++
