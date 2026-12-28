+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: フォームを壊すテストデータ"
description = "ショートカット1つで、どの入力欄にもやっかいなテスト値を入力できます。見えない空白、存在しない日付、数式、長い文字列など。無料のオープンソースで、Windows、macOS、Linuxで動きます。"

[hero]
eyebrow = "GUI + CLI"
title = "そのフォームは動いています。"
turn = "誰かがこれを入力するまでは。"
lead = "**Naughty Keyboard**は、ショートカット1つで次のやっかいな値を目の前の入力欄に入力します。カタログには{packs}パック、{values}個の値があり、それぞれに何を壊しやすいかと、正しいアプリならどうするかが書かれています。"
facts = [
  "無料のオープンソース、GPL-3.0",
  "利用状況の収集なし、ネットワーク接続なし",
  "Windows、macOS、Linuxで入力できます",
]
chord_says = "次の値を入力します"
rows_label = "4つの値と、フォームに起こること"
rows = [
  { ref = "magic-values/word-null", says = "空になって戻ってくる" },
  { ref = "export-breakers/formula-equals", says = "数式として出力される" },
  { ref = "dates-impossible/feb-30", says = "3月2日になる" },
  { ref = "whitespace/trailing-space", says = "アカウントが見つからない" },
]

[tools]
eyebrow = "オンラインツール"
title = "インストールせずに、ここでテキストを調べる"
text = "隠れた文字を見つける、文字数を数える、同じに見える2つのテキストを比べる、指定した長さぴったりのテキストを作る。ツールはブラウザーの中で動き、テキストがページの外に出ることはありません。"

[catalogue]
eyebrow = "カタログ"
title = "フォームがまだ出会っていない値"
text = "奇抜でも秘密でもありません。ほとんどは実際のユーザーと実際のデータから来たもので、いくつかはよく知られたエスケープの確認です。手で入力する人がいないのは、退屈だからです。"
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "テキスト入力欄のテストケースを値ごとに" }

[steps]
eyebrow = "使い方"
title = "3ステップで、カーソルは入力欄に残ったまま"
items = [
  { title = "入力欄をクリック", text = "ブラウザー、デスクトップのプログラム、ターミナルなど、どのアプリでもかまいません。" },
  { title = "押す", chord = "Alt+Shift+N", text = "パレットが行を空にして、パックの次の値を入力します。キーボードのフォーカスを奪わないので、カーソルは置いた場所に残ります。" },
  { title = "結果を見る", text = "値が何かを壊したら、[[Alt+Shift+B]]でチケットに貼り付けるレポートをコピーできます。どの値か、どう入力したか、長さはどれだけか、最後まで届いたかがわかります。" },
]

[packs]
eyebrow = "{packs}パック、{values}個の値"
title = "テストする対象に合ったパックを選ぶ"
text = "それぞれの値に、何を壊しやすいかと、正しいアプリならどうするかが書かれています。パックはCC BY 4.0で無料で使えます。"
link = "すべてのパックと値"

[cli]
eyebrow = "コマンドライン"
title = "スクリプトからも使えます"
text = "`nkb`は、どのパックもJSON、CSV、または1行に1つの値として出力します。エスケープすることも、そのまま出すこともできます。値は標準出力へ、報告は標準エラーへ出るので、リダイレクトしたファイルには値だけが残ります。どのコマンドにも終了コードがあり、CIのパイプラインはそれで判断できます。"
link = "すべてのコマンドとオプション"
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
eyebrow = "決してしないこと"
title = "ほかのウィンドウに入力するツールは、信頼に値しなければならない"
text = "どの項目も約束で、ほとんどはリポジトリのテストが見張っています。約束が破られるとビルドが失敗します。"
link = "何を読み、何を書き、どう確かめるか"
items = [
  { title = "ネットワークは使わない", text = "利用状況の収集も更新の確認もなく、動作中に何もダウンロードしません。" },
  { title = "ウィンドウの内容は読まない", text = "見るのは、フォーカスのあるコントロールの種類と、そのプログラムのファイル名だけです。タイトル、テキスト、値は決して読みません。" },
  { title = "クリップボードは頼まれたときだけ", text = "レポート、クリップボードモード、Copyボタンが書き込み、Toolsウィンドウの1つの欄が貼り付けのときに読み取ります。どれもキーを押すかクリックした後だけです。ほかのプログラムに代わりに貼り付けることはありません。" },
  { title = "キーボードを盗み見ない", text = "ショートカットはシステムに登録されていて、システムが知らせるのはその組み合わせだけです。ほかのキーは一切知らされません。" },
  { title = "管理者権限は不要", text = "権限を求めることも、自分で権限を上げることもありません。" },
  { title = "パックは全部使えるか、まったく使えないか", text = "パックのファイルは読み込む前に検査され、間違いが1つでもあれば拒否されます。" },
]

[cta]
title = "ユーザーより先に見つける"
text = "無料で、アカウントも利用状況の収集もありません。Windows、macOS、Linux用のパレットとコマンドライン。"
+++
