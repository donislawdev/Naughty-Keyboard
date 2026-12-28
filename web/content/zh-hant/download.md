---
title: 下載
seoTitle: 下載 Windows、macOS 和 Linux 版 - 免安裝
description: 下載適用於 Windows、macOS 或 Linux 的 Naughty Keyboard。包含面板和命令列兩個程式，在 Windows 和 macOS 上帶有數位簽章，解壓縮即可使用，不必安裝。
lead: 兩個程式，三種系統。解壓縮後直接執行：不安裝任何東西，也不需要其他東西。
source: "4b6358b9610b"
---

## 已經有發佈的版本了嗎？

有。所有版本及其檔案都在[版本發佈頁面](https://github.com/donislawdev/Naughty-Keyboard/releases)，最新的始終是[最新版本](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)。專案還很年輕，資料包的格式也還沒有定案：以後的版本可能會改變它，版本說明裡會寫明怎麼改變。

## 我需要哪個檔案？

`nkb-gui` 是面板，也就是把值輸入到你所在欄位的視窗。`nkb` 是命令列。每個版本為每個程式和每種系統各提供一個壓縮檔，下面的 `VERSION` 代表版本號碼，例如 `0.7.0`：

{{< downloads >}}

在其他視窗裡輸入的功能在 Windows、macOS 和 Linux 上都能使用，每種系統各有條件：macOS 需要「輔助使用」權限，Linux 需要 X11 工作階段，或正在執行 IBus 的 Wayland 工作階段。其餘內容請見[程式的限制](/docs/limits/)。

## 有 Windows 安裝程式嗎？

有，{{< installer >}}，包含兩個程式。它會要求系統管理員權限，因為它為電腦上的所有帳號安裝：面板以 Naughty Keyboard 的名稱出現在「開始」功能表中，`nkb` 會加入系統的 `PATH`，因此在每個新開啟的終端機裡都能使用。新版本會直接安裝在舊版本之上，從「設定」的「應用程式」解除安裝時，你的設定會保留下來。

## 有瀏覽器擴充功能嗎？

有，支援 Chrome {{< oldest-browser "chrome" >}} 或更新版本、Microsoft Edge，以及 Firefox {{< oldest-browser "firefox" >}} 或更新版本。它把同樣的資料包中的值輸入到網頁的欄位裡，除了瀏覽器之外什麼都不需要。可以從 [Chrome 線上應用程式商店](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc)、[Microsoft Edge 附加元件](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)或 [Firefox 附加元件](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)安裝。每個版本中它也以三個檔案的形式提供：用於 Chrome 和 Edge 的 `nkb-extension_VERSION_chrome.zip`，用於 Firefox 的 `nkb-extension_VERSION_firefox.zip`，以及建置這兩者的原始碼 `nkb-extension_VERSION_source.tar.gz`。[擴充功能的頁面](/docs/browser-extension/)說明了如何用這些檔案安裝，以及它會讀取什麼。

## 壓縮檔裡有什麼？

程式、`LICENSE`、`README.md`，以及包含程式中所有組成部分授權條款的 `THIRD-PARTY-NOTICES.txt`。檔案沒有放在資料夾裡，所以請把每個壓縮檔解壓縮到各自的資料夾。

- **Windows.** 程式帶有簽章和時間戳記，所以 Windows 會顯示發行者。從終端機執行 `nkb.exe`，或開啟 `nkb-gui.exe`。
- **macOS.** 每個程式都是一個應用程式套件，即 `nkb.app` 或 `nkb-gui.app`，經過簽章和 Apple 公證，公證票證就在裡面。旁邊有一個連結，讓 `./nkb` 也能執行。請把套件和連結放在一起。簽章涵蓋整個套件，所以從中取出的程式副本會被系統拒絕。
- **Linux.** 程式沒有簽章，每個版本附帶的證明說明了它們的來源。面板需要桌面工作階段，X11 或 Wayland。

## 怎麼驗證下載的檔案？

每個版本都列出每個壓縮檔的 SHA-256 和兩份帶簽章的證明：一份說明它是怎麼建置的，另一份說明每個壓縮檔裡有什麼。[驗證下載的檔案](/docs/verify-a-download/)列出了命令，以及每個命令能證明什麼。

## 怎麼從原始碼建置？

需要 [Rust](https://rustup.rs/) {{< rust-version >}} 或更新版本。

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

完成後，命令列位於 `target/release/nkb`，面板位於 `target/release/nkb-gui`。`cargo test --workspace` 會執行所有測試。
