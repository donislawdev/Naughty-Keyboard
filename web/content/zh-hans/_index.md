+++
source = "e20a421c1dc0"
title = "Naughty Keyboard：能弄坏表单的测试数据"
description = "一个快捷键，就能在任何输入框里输入棘手的测试值：看不见的空格、不存在的日期、公式、超长文本。免费开源，支持 Windows、macOS 和 Linux。"

[hero]
eyebrow = "GUI + CLI"
title = "你的表单运行正常。"
turn = "直到有人输入这个。"
lead = "**Naughty Keyboard** 用一个快捷键，把下一个棘手的值输入到你面前的输入框里。目录中有 {packs} 个数据集、{values} 个值，每个值都写明它通常会弄坏什么，以及正确的应用会怎么做。"
facts = [
  "免费开源，GPL-3.0",
  "不收集使用数据，不连接网络",
  "可在 Windows、macOS 和 Linux 上输入",
]
chord_says = "输入下一个值"
rows_label = "四个值，以及它们对表单做了什么"
rows = [
  { ref = "magic-values/word-null", says = "取回来是空的" },
  { ref = "export-breakers/formula-equals", says = "被导出成公式" },
  { ref = "dates-impossible/feb-30", says = "变成 3 月 2 日" },
  { ref = "whitespace/trailing-space", says = "找不到账号" },
]

[tools]
eyebrow = "在线工具"
title = "就在这里检查文本，无需安装"
text = "找出隐藏字符，统计字数，对比两段看起来一样的文本，或者生成长度完全符合要求的文本。工具在你的浏览器里运行，文本不会离开这个页面。"

[catalogue]
eyebrow = "目录"
title = "你的表单还没见过的值"
text = "它们既不巧妙，也不神秘。大多数来自真实用户和真实数据，有几个是众所周知的转义检查。没有人手动输入它们，只是因为太枯燥。"
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "文本输入框测试用例，逐个值讲解" }

[steps]
eyebrow = "使用方法"
title = "三个步骤，光标始终留在输入框里"
items = [
  { title = "点击一个输入框", text = "任何应用都可以：浏览器、桌面程序或终端。" },
  { title = "按下", chord = "Alt+Shift+N", text = "面板会清空这一行，然后输入数据集里的下一个值。它从不抢走键盘焦点，所以光标一直停在你放的地方。" },
  { title = "查看结果", text = "如果某个值弄坏了什么，按 [[Alt+Shift+B]] 就能复制一份可以贴进工单的报告：是哪个值、怎样输入的、有多长、有没有完整送达。" },
]

[packs]
eyebrow = "{packs} 个数据集，{values} 个值"
title = "按你要测试的内容选择数据集"
text = "每个值都写明它通常会弄坏什么，以及正确的应用会怎么做。数据集依据 CC BY 4.0 许可免费使用。"
link = "所有数据集和值"

[cli]
eyebrow = "命令行"
title = "同样适合脚本使用"
text = "`nkb` 可以把任何数据集输出为 JSON、CSV 或每行一个值，可以转义，也可以保持原样。值写到标准输出，报告写到标准错误，所以重定向得到的文件里只有值。每条命令都有退出码，CI 流水线可以据此判断。"
link = "所有命令和选项"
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
eyebrow = "它绝不会做的事"
title = "一个会往其他窗口里输入内容的工具，必须值得信任"
text = "每一条都是承诺，其中大多数由代码仓库里的测试守护：承诺一旦被打破，构建就会失败。"
link = "它读取什么、写入什么，以及如何核实"
items = [
  { title = "不使用网络", text = "不收集使用数据，不检查更新，运行时不下载任何东西。" },
  { title = "不读取窗口内容", text = "只看拥有焦点的控件类型和所属程序的文件名。绝不读取标题、文本或值。" },
  { title = "只在你要求时使用剪贴板", text = "报告、剪贴板模式和 Copy 按钮会写入剪贴板，Tools 窗口中有一个输入框会在你粘贴时读取它，而且都只在你按键或点击之后。它从不替你把任何内容粘贴到其他程序里。" },
  { title = "不监听键盘", text = "它的快捷键在系统中注册，系统只会通知它这些组合键，不会通知任何其他按键。" },
  { title = "不需要管理员权限", text = "它不请求这种权限，也不会自行提升权限。" },
  { title = "数据集要么完整可用，要么完全不用", text = "数据集文件在读取之前先接受检查，只要有任何错误就会被拒绝。" },
]

[cta]
title = "赶在用户之前发现问题"
text = "免费，无需账号，不收集使用数据。面板和命令行都支持 Windows、macOS 和 Linux。"
+++
