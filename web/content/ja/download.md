---
title: ダウンロード
seoTitle: Windows、macOS、Linux版のダウンロード - インストール不要
description: Naughty KeyboardをWindows、macOS、Linux用にダウンロード。パレットとコマンドラインの2つのプログラムで、WindowsとmacOSでは署名済み、インストールは不要です。
lead: 3つのシステムに2つのプログラム。アーカイブを展開して起動するだけです。何もインストールされず、ほかに必要なものもありません。
source: "4b6358b9610b"
---

## もうリリースはありますか

はい。すべてのリリースとそのファイルは[リリースのページ](https://github.com/donislawdev/Naughty-Keyboard/releases)にあり、いちばん新しいものはいつも[最新リリース](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)です。プロジェクトはまだ若く、パックの形式も確定していません。今後のリリースで変わることがあり、その場合はリリースノートに説明があります。

## どのファイルが必要ですか

`nkb-gui`はパレット、つまり今いる入力欄に値を入力するウィンドウです。`nkb`はコマンドラインです。リリースごとに、プログラムとシステムの組み合わせごとのアーカイブが1つずつあり、下の`VERSION`には`0.7.0`のようなリリース番号が入ります。

{{< downloads >}}

ほかのウィンドウへの入力はWindows、macOS、Linuxで動き、システムごとに条件があります。macOSではアクセシビリティの許可が、LinuxではX11セッション、またはIBusが動いているWaylandセッションが必要です。そのほかは[プログラムの制限](/docs/limits/)で説明しています。

## Windows用のインストーラーはありますか

はい、両方のプログラムが入った{{< installer >}}です。コンピューターのすべてのアカウントにインストールするため、管理者権限を求めます。パレットはスタートメニューにNaughty Keyboardという名前で現れ、`nkb`はシステムの`PATH`に追加されるので、新しく開くどのターミナルでも動きます。新しいリリースは古いものに上書きでインストールされ、設定のアプリから削除しても、あなたの設定は残ります。

## ブラウザーの拡張機能はありますか

はい、Chrome {{< oldest-browser "chrome" >}}以降、Microsoft Edge、Firefox {{< oldest-browser "firefox" >}}以降で使えます。同じパックの値をウェブページの入力欄に入力し、ブラウザー以外には何も必要ありません。[Chromeウェブストア](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc)、[Microsoft Edgeアドオン](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)、[Firefoxアドオン](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)からインストールしてください。どのリリースにも3つのファイルとして入っています。ChromeとEdge用の`nkb-extension_VERSION_chrome.zip`、Firefox用の`nkb-extension_VERSION_firefox.zip`、そして両方の元になったソースコードの`nkb-extension_VERSION_source.tar.gz`です。[拡張機能のページ](/docs/browser-extension/)で、これらのファイルからのインストール方法と、何を読み取るかを説明しています。

## アーカイブには何が入っていますか

プログラム、`LICENSE`、`README.md`、そしてプログラムに含まれるすべてのもののライセンスを収めた`THIRD-PARTY-NOTICES.txt`です。ファイルはフォルダーに入っていないので、アーカイブごとに別のフォルダーへ展開してください。

- **Windows.** プログラムはタイムスタンプ付きで署名されているため、Windowsに発行元が表示されます。ターミナルから`nkb.exe`を実行するか、`nkb-gui.exe`を開いてください。
- **macOS.** 各プログラムは`nkb.app`または`nkb-gui.app`というアプリバンドルで、署名とAppleの公証を受けていて、公証のチケットも中に入っています。隣には`./nkb`でも動くようにリンクがあります。バンドルとリンクは一緒に置いてください。署名はバンドル全体に対するものなので、バンドルから取り出したプログラムのコピーはシステムに拒否されます。
- **Linux.** プログラムは署名されていません。どこから来たものかは、各リリースに付いている構成証明でわかります。パレットにはX11またはWaylandのデスクトップセッションが必要です。

## ダウンロードしたファイルを確かめるには

どのリリースにも、各アーカイブのSHA-256と、署名された2つの構成証明があります。1つはどう作られたか、もう1つは各アーカイブに何が入っているかを示します。[ダウンロードの確認](/docs/verify-a-download/)に、コマンドと、それぞれが何を証明するかがあります。

## ソースからビルドするには

[Rust](https://rustup.rs/) {{< rust-version >}}以降が必要です。

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

これでコマンドラインは`target/release/nkb`に、パレットは`target/release/nkb-gui`にできます。`cargo test --workspace`ですべてのテストを実行できます。
