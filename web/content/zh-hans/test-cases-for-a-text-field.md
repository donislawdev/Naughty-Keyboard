---
title: 文本输入框测试用例
url: /zh-hans/guides/test-cases-for-a-text-field/
seoTitle: 输入框测试用例示例 - 每个用例都附真实的值
description: 文本输入框测试用例示例，逐个值讲解：空值和不可见字符、长度边界值、Unicode、数字、日期、文件名，以及只在导出时才出错的值，并说明每个值会弄坏什么。
lead: 测试文本输入框，要用它真正会收到的值，而不只是表单设计时设想的那个值。下面是各种情况，每一种都有真实的值，并说明它通常会弄坏什么。
source: "aa22de773741"
---

## 用什么来测试文本输入框？

除了表单设想的名字之外，用用户和数据真正会放进去的东西：什么也不填、没有人看得见的空格、正好达到长度限制和稍微超出的值、ASCII 以外的字母、用别的写法写的数字和日期、会被解析器读成别的意思的词，以及只在导出时才惹麻烦的字符。下面各节逐一讲解。每个值都来自[目录](/packs/)，写明它通常会弄坏什么，并链接到正确的应用会怎么做。

## 输入每个值之后检查什么？

每次都是同样的五件事：

1. **保存的和输入的一样吗？** 重新打开记录并对比。
2. **浏览器和服务器的判断一致吗？** 表单接受而服务器拒绝的值，或者反过来，是最常发现的问题之一。
3. **提示说明了问题吗？** 对一个只多出一个字符的值提示“输入无效”，这本身就是缺陷。
4. **它能走完全程吗？** 搜索它、编辑它、在列表里查看它。
5. **它能经受导出吗？** 打开应用生成的 CSV 或电子表格。

## 空值、空格和不可见字符

测试空与非空之间的界线。如果一端去掉空格而另一端不去掉，就会出现对这一层为空、对下一层却不为空的值。

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

想知道你手头的文本里是否藏着这样的字符，请把它粘贴到[不可见字符检测](/tools/hidden-characters/)。

## 长度和限制

测试比限制少一个、正好等于限制、多一个，然后再测试远远超出的值。还要弄清限制是按字符还是按字节计算：在 UTF-8 中，ASCII 以外的字母是一个字符，却占两个或更多字节。[指定长度的文本](/character-limit-test-text/)里有现成的文本可以复制。

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## ASCII 以外的字母和 Unicode

测试你的用户名字里真正会出现的字符，以及会改变文本的计数、比较或显示方式的字符。

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## 会被解析器读成别的意思的词

测试那些对输入框和数据库之间的某个程序来说表示“没有值”“假”或“不是数字”的词。

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## 数字

测试输入框接受的最小值和最大值，以及紧挨在外面的数字，数字类型的两端，没有人预料到的负值，以及按其他国家的写法写的数字。针对你自己输入框的范围，[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) 可以生成这些值。

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## 日期

测试输入框接受的第一天和最后一天，以及紧挨在外面的日子，不存在的日期，可以有两种读法的日期，以及超出常见范围的年份。针对你自己输入框的范围，[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) 可以生成这些值。

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## 只在导出时才出错的值

测试表单之后发生的事情。通过校验的值，仍然可能弄坏应用导出的文件，以及打开这个文件的人的电子表格。

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## 文件名

如果输入框的值会成为文件名，就用文件系统会拒绝或者会读成别的名字的名称来测试。

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## 怎样快速测完所有的值？

用面板，每个值只需一次快捷键：点击输入框，按 {{< kbd "Alt+Shift+N" >}}，查看结果，再按一次就是下一个值。当某个值弄坏了什么，按 {{< kbd "Alt+Shift+B" >}} 就能复制一份可以贴进工单的报告。[入门](/docs/getting-started/)大约需要两分钟。

对于自动化测试，`nkb emit` 可以把任何数据集输出为 JSON、CSV 或每行一个值：

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

目录中有 {{< count "value" >}} 个值和 {{< count "pack" >}} 个数据集，都可以在[数据集页面](/packs/)查看。
