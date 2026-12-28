---
title: 다운로드
seoTitle: Windows, macOS, Linux용 다운로드 - 설치 불필요
description: Windows, macOS, Linux용 Naughty Keyboard를 내려받으세요. 팔레트와 명령줄 두 프로그램이며, Windows와 macOS에서는 서명되어 있고 설치가 필요 없습니다.
lead: 세 가지 시스템을 위한 두 프로그램입니다. 압축을 풀고 실행하면 됩니다. 설치되는 것도, 더 필요한 것도 없습니다.
source: "4b6358b9610b"
---

## 이미 나온 릴리스가 있나요?

네. 모든 릴리스와 파일은 [릴리스 페이지](https://github.com/donislawdev/Naughty-Keyboard/releases)에 있고, 가장 새로운 것은 언제나 [최신 릴리스](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)입니다. 프로젝트는 아직 초기이고 팩 형식도 확정되지 않았습니다. 이후 릴리스에서 바뀔 수 있으며, 어떻게 바뀌는지는 릴리스 노트에 적힙니다.

## 어떤 파일이 필요한가요?

`nkb-gui`는 팔레트, 즉 지금 있는 입력란에 값을 입력하는 창입니다. `nkb`는 명령줄입니다. 릴리스마다 프로그램과 시스템별로 압축 파일이 하나씩 있으며, 아래의 `VERSION` 자리에는 `0.7.0` 같은 릴리스 번호가 들어갑니다.

{{< downloads >}}

다른 창에 입력하는 기능은 Windows, macOS, Linux에서 동작하며 시스템마다 조건이 있습니다. macOS에서는 손쉬운 사용 권한이 필요하고, Linux에서는 X11 세션이나 IBus가 실행 중인 Wayland 세션이 필요합니다. 나머지는 [프로그램의 한계](/docs/limits/) 페이지에 있습니다.

## Windows용 설치 프로그램이 있나요?

네, 두 프로그램이 모두 들어 있는 {{< installer >}}입니다. 컴퓨터의 모든 계정에 설치하므로 관리자 권한을 요구합니다. 팔레트는 시작 메뉴에 Naughty Keyboard라는 이름으로 나타나고, `nkb`는 시스템 `PATH`에 추가되어 새로 여는 모든 터미널에서 동작합니다. 새 릴리스는 이전 릴리스 위에 설치되며, 설정의 앱에서 제거해도 사용자 설정은 남습니다.

## 브라우저 확장 프로그램이 있나요?

네, Chrome {{< oldest-browser "chrome" >}} 이상, Microsoft Edge, Firefox {{< oldest-browser "firefox" >}} 이상에서 쓸 수 있습니다. 같은 팩의 값을 웹페이지의 입력란에 입력하며 브라우저 외에는 아무것도 필요하지 않습니다. [Chrome 웹 스토어](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Microsoft Edge 추가 기능](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb), [Firefox 부가 기능](https://addons.mozilla.org/firefox/addon/naughty-keyboard/)에서 설치하세요. 릴리스마다 파일 세 개로도 들어 있습니다. Chrome과 Edge용 `nkb-extension_VERSION_chrome.zip`, Firefox용 `nkb-extension_VERSION_firefox.zip`, 그리고 두 파일을 만든 소스 코드인 `nkb-extension_VERSION_source.tar.gz`입니다. [확장 프로그램 페이지](/docs/browser-extension/)에서 이 파일로 설치하는 방법과 무엇을 읽는지 설명합니다.

## 압축 파일에는 무엇이 들어 있나요?

프로그램, `LICENSE`, `README.md`, 그리고 프로그램에 포함된 모든 것의 라이선스를 담은 `THIRD-PARTY-NOTICES.txt`입니다. 파일이 폴더에 들어 있지 않으므로 압축 파일마다 별도의 폴더에 푸세요.

- **Windows.** 프로그램은 타임스탬프와 함께 서명되어 있어 Windows에 게시자가 표시됩니다. 터미널에서 `nkb.exe`를 실행하거나 `nkb-gui.exe`를 여세요.
- **macOS.** 각 프로그램은 `nkb.app` 또는 `nkb-gui.app`이라는 앱 번들이며, 서명과 Apple 공증을 받았고 공증 티켓이 안에 들어 있습니다. 옆에는 `./nkb`로도 실행할 수 있게 링크가 있습니다. 번들과 링크를 함께 두세요. 서명은 번들 전체에 적용되므로, 번들에서 꺼낸 프로그램 사본은 시스템이 거부합니다.
- **Linux.** 프로그램은 서명되어 있지 않으며, 어디서 왔는지는 릴리스마다 함께 제공되는 증명이 알려 줍니다. 팔레트에는 X11 또는 Wayland 데스크톱 세션이 필요합니다.

## 내려받은 파일은 어떻게 확인하나요?

릴리스마다 모든 압축 파일의 SHA-256과 서명된 증명 두 개가 있습니다. 하나는 어떻게 만들어졌는지, 다른 하나는 압축 파일마다 무엇이 들어 있는지 알려 줍니다. [내려받은 파일 확인](/docs/verify-a-download/) 페이지에 명령과 각 명령이 무엇을 증명하는지 나와 있습니다.

## 소스에서 빌드하려면 어떻게 하나요?

[Rust](https://rustup.rs/) {{< rust-version >}} 이상이 필요합니다.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

그러면 명령줄은 `target/release/nkb`에, 팔레트는 `target/release/nkb-gui`에 만들어집니다. `cargo test --workspace`는 모든 테스트를 실행합니다.
