---
title: 文字欄位測試案例
url: /zh-hant/guides/test-cases-for-a-text-field/
seoTitle: 文字欄位測試案例範例 - 每個案例都附真實的值
description: 文字欄位測試案例範例，逐一說明每個值：空值和隱形字元、長度邊界值、Unicode、數字、日期、檔名，以及只在匯出時才出錯的值，並說明每個值會弄壞什麼。
lead: 測試文字欄位，要用它真正會收到的值，而不只是表單設計時設想的那個值。下面是各種情況，每一種都有真實的值，並說明它通常會弄壞什麼。
source: "aa22de773741"
---

## 用什麼來測試文字欄位？

除了表單設想的名字之外，用使用者和資料真正會放進去的東西：什麼也不填、沒有人看得見的空格、正好達到長度限制和稍微超出的值、ASCII 以外的字母、用別的寫法寫的數字和日期、會被剖析器讀成別的意思的詞，以及只在匯出時才惹麻煩的字元。下面各節逐一說明。每個值都來自[目錄](/packs/)，寫明它通常會弄壞什麼，並連結到正確的應用程式會怎麼做。

## 輸入每個值之後檢查什麼？

每次都是同樣的五件事：

1. **儲存的和輸入的一樣嗎？** 重新開啟記錄並比對。
2. **瀏覽器和伺服器的判斷一致嗎？** 表單接受而伺服器拒絕的值，或反過來，是最常發現的問題之一。
3. **提示說明了問題嗎？** 對一個只多出一個字元的值提示「輸入無效」，這本身就是缺陷。
4. **它能走完全程嗎？** 搜尋它、編輯它、在清單裡查看它。
5. **它能經得起匯出嗎？** 開啟應用程式產生的 CSV 或試算表。

## 空值、空格和隱形字元

測試空與非空之間的界線。如果一端去掉空格而另一端不去掉，就會出現對這一層是空的、對下一層卻不是空的值。

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

想知道你手邊的文字裡是否藏著這樣的字元，請把它貼到[隱形字元偵測](/tools/hidden-characters/)。

## 長度和限制

測試比限制少一個、正好等於限制、多一個，然後再測試遠遠超出的值。還要弄清楚限制是以字元還是以位元組計算：在 UTF-8 中，ASCII 以外的字母是一個字元，卻占兩個或更多位元組。[指定長度的文字](/character-limit-test-text/)裡有現成的文字可以複製。

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## ASCII 以外的字母和 Unicode

測試你的使用者名字裡真正會出現的字元，以及會改變文字的計數、比較或顯示方式的字元。

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## 會被剖析器讀成別的意思的詞

測試那些對欄位和資料庫之間的某個程式來說表示「沒有值」、「假」或「不是數字」的詞。

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## 數字

測試欄位接受的最小值和最大值，以及緊接在外面的數字，數字型別的兩端，沒有人預料到的負值，以及用其他國家的寫法寫的數字。針對你自己欄位的範圍，[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) 可以產生這些值。

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## 日期

測試欄位接受的第一天和最後一天，以及緊接在外面的日子，不存在的日期，可以有兩種讀法的日期，以及超出常見範圍的年份。針對你自己欄位的範圍，[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) 可以產生這些值。

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## 只在匯出時才出錯的值

測試表單之後發生的事情。通過驗證的值，仍然可能弄壞應用程式匯出的檔案，以及開啟這個檔案的人的試算表。

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## 檔名

如果欄位的值會成為檔名，就用檔案系統會拒絕或會讀成別的名稱的名字來測試。

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## 怎麼快速測完所有的值？

用面板，每個值只需一次快速鍵：點一下欄位，按 {{< kbd "Alt+Shift+N" >}}，查看結果，再按一次就是下一個值。當某個值弄壞了什麼，按 {{< kbd "Alt+Shift+B" >}} 就能複製一份可以貼進工單的報告。[入門](/docs/getting-started/)大約需要兩分鐘。

對於自動化測試，`nkb emit` 可以把任何資料集輸出成 JSON、CSV 或每行一個值：

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

目錄中有 {{< count "value" >}} 個值和 {{< count "pack" >}} 個資料集，都可以在[資料集頁面](/packs/)查看。
