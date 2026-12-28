---
title: 下载
seoTitle: 下载 Windows、macOS 和 Linux 版 - 无需安装
description: 下载适用于 Windows、macOS 或 Linux 的 Naughty Keyboard。包含面板和命令行两个程序，在 Windows 和 macOS 上带有数字签名，解压即用，无需安装。
lead: 两个程序，三种系统。解压后直接运行：不安装任何东西，也不需要其他东西。
source: "4b6358b9610b"
---

## 已经有发布版本了吗？

有。所有版本及其文件都在[版本发布页面](https://github.com/donislawdev/Naughty-Keyboard/releases)，最新的始终是[最新版本](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)。项目还很年轻，数据集的格式也没有最终确定：以后的版本可能会改变它，发布说明里会写明怎样改变。

## 我需要哪个文件？

`nkb-gui` 是面板，也就是把值输入到你所在输入框的窗口。`nkb` 是命令行。每个版本为每个程序和每种系统各提供一个压缩包，下面的 `VERSION` 代表版本号，例如 `0.7.0`：

{{< downloads >}}

向其他窗口输入在 Windows、macOS 和 Linux 上都可用，每种系统各有条件：macOS 需要“辅助功能”权限，Linux 需要 X11 会话，或者正在运行 IBus 的 Wayland 会话。其余内容见[程序的限制](/docs/limits/)。

## 有 Windows 安装程序吗？

有，{{< installer >}}，包含两个程序。它会请求管理员权限，因为它为计算机上的所有账号安装：面板以 Naughty Keyboard 的名称出现在“开始”菜单中，`nkb` 会加入系统的 `PATH`，因此在每个新打开的终端里都能使用。新版本会覆盖旧版本安装，通过“设置”里的“应用”卸载时，你的设置会保留下来。

## 有浏览器扩展吗？

有，支持 Chrome {{< oldest-browser "chrome" >}} 或更新版本、Microsoft Edge，以及 Firefox {{< oldest-browser "firefox" >}} 或更新版本。它把同样的数据集中的值输入到网页的输入框里，除了浏览器之外什么都不需要。可以从 [Chrome 应用商店](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc)、[Microsoft Edge 加载项](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)或 [Firefox 附加组件](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)安装。每个版本中它也以三个文件的形式提供：用于 Chrome 和 Edge 的 `nkb-extension_VERSION_chrome.zip`，用于 Firefox 的 `nkb-extension_VERSION_firefox.zip`，以及构建这两者的源代码 `nkb-extension_VERSION_source.tar.gz`。[扩展的页面](/docs/browser-extension/)说明了如何用这些文件安装，以及它会读取什么。

## 压缩包里有什么？

程序、`LICENSE`、`README.md`，以及包含程序中所有组成部分许可证的 `THIRD-PARTY-NOTICES.txt`。文件没有放在文件夹里，所以请把每个压缩包解压到单独的文件夹。

- **Windows.** 程序带有签名和时间戳，所以 Windows 会显示发布者。从终端运行 `nkb.exe`，或者打开 `nkb-gui.exe`。
- **macOS.** 每个程序都是一个应用包，即 `nkb.app` 或 `nkb-gui.app`，经过签名和 Apple 公证，公证票据就在里面。旁边有一个链接，让 `./nkb` 也能运行。请把应用包和链接放在一起。签名针对整个应用包，所以从中取出的程序副本会被系统拒绝。
- **Linux.** 程序没有签名，每个版本附带的证明说明了它们的来源。面板需要桌面会话，X11 或 Wayland。

## 怎样核实下载的文件？

每个版本都给出每个压缩包的 SHA-256 和两份带签名的证明：一份说明它是怎样构建的，另一份说明每个压缩包里有什么。[核实下载的文件](/docs/verify-a-download/)列出了命令，以及每条命令能证明什么。

## 怎样从源代码构建？

需要 [Rust](https://rustup.rs/) {{< rust-version >}} 或更新版本。

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

完成后，命令行位于 `target/release/nkb`，面板位于 `target/release/nkb-gui`。`cargo test --workspace` 会运行所有测试。
