---
title: テキスト入力欄のテストケース
url: /ja/guides/test-cases-for-a-text-field/
seoTitle: テキスト入力欄のテストケース例 - 実際の値つき
description: テキスト入力欄のテストケースの例を、実際の値つきで紹介。空と見えない文字、長さの境界値、Unicode、数値、日付、そして出力のときに壊れる値まで。
lead: テキスト入力欄は、フォームが想定した値だけでなく、実際に入ってくる値でテストします。ここにその場合をまとめました。どれにも実際の値と、それが壊しやすいものが付いています。
source: "aa22de773741"
---

## テキスト入力欄は何でテストしますか

フォームが想定した名前のほかに、ユーザーとデータが実際に入れるものでテストします。何も入れない場合、誰にも見えない空白、長さの制限ちょうどの値とそれを少し超える値、ASCII以外の文字、別の書き方の数値と日付、パーサーが別の意味に読む単語、出力のときだけ問題になる文字です。下の各節で順に取り上げます。どの値も[カタログ](/packs/)にあるもので、壊しやすいものが書かれていて、正しいアプリならどうするかへのリンクが付いています。

## 値を入れるたびに何を確かめますか

毎回同じ5つです。

1. **入力したとおりに保存されましたか。** レコードを開き直して比べます。
2. **ブラウザーとサーバーの判断は同じですか。** フォームが受け入れてサーバーが拒否する値、またはその逆は、最もよく見つかる不具合の1つです。
3. **メッセージは問題を伝えていますか。** 1文字長いだけの値に「入力が正しくありません」としか出ないなら、それ自体が不具合です。
4. **最後まで無事ですか。** 検索し、編集し、一覧で見てみます。
5. **出力しても無事ですか。** アプリが作ったCSVや表計算ファイルを開きます。

## 空、空白、見えない文字

空と入力済みの境目をテストします。片側では空白を取り除き、もう片側では取り除かない入力欄では、ある層では空なのに次の層では入力済みという値が生まれます。

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

手元のテキストにこのような文字が隠れているかどうかは、[見えない文字を見つける](/tools/hidden-characters/)に貼り付ければわかります。

## 長さと制限

制限より1つ少ない、ちょうど制限、1つ多い、の順にテストし、次にはるかに長い値を試します。制限が文字数を数えているのか、バイト数を数えているのかも確かめてください。UTF-8では、ASCII以外の文字は1文字でも2バイト以上です。[文字数ぴったりのテキスト](/character-limit-test-text/)に、コピーして使えるテキストがあります。

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## ASCII以外の文字とUnicode

ユーザーの名前に実際に含まれる文字と、テキストの数え方、比べ方、描き方を変える文字をテストします。

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## パーサーが別の意味に読む単語

入力欄とデータベースの間にあるどれかのプログラムにとって「値なし」「偽」「数値ではない」を意味する単語をテストします。

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## 数値

入力欄が受け入れる最小値と最大値、そのすぐ外側の数、数値型の両端、誰も想定していない場所での負の値、別の国の書き方の数値をテストします。自分の入力欄の範囲に合わせた値は[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers)で作れます。

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## 日付

入力欄が受け入れる最初の日と最後の日、そのすぐ外側の日、存在しない日付、2通りに読める日付、普通の範囲を外れた年をテストします。自分の入力欄の範囲に合わせた値は[nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates)で作れます。

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## 出力のときだけ壊れる値

フォームの後に起こることをテストします。入力チェックを通った値でも、アプリが出力するファイルや、それを開く人の表計算ソフトを壊すことがあります。

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## ファイル名

入力欄の値がファイル名になるなら、ファイルシステムが拒否する名前や、別の名前として読む名前でテストします。

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## 全部を手早く試すには

パレットを使えば、値1つにつきショートカット1回です。入力欄をクリックし、{{< kbd "Alt+Shift+N" >}}を押し、結果を見て、次の値のためにもう一度押します。値が何かを壊したら、{{< kbd "Alt+Shift+B" >}}でチケットに貼り付けるレポートをコピーできます。[はじめに](/docs/getting-started/)は2分ほどで終わります。

自動テストには、`nkb emit`がどのパックもJSON、CSV、または1行に1つの値として出力します。

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

カタログには{{< count "value" >}}個の値と{{< count "pack" >}}個のパックがあり、[パックのページ](/packs/)ですべて見られます。
