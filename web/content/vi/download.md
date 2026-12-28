---
title: Tải xuống
url: /vi/tai-xuong/
seoTitle: Tải xuống cho Windows, macOS và Linux - không cần cài đặt
description: Tải Naughty Keyboard cho Windows, macOS hoặc Linux. Hai chương trình, bảng nhỏ và dòng lệnh, được ký trên Windows và macOS, không cần cài đặt.
lead: "Hai chương trình cho ba hệ điều hành. Giải nén rồi chạy: không cài gì vào máy và không cần gì thêm."
source: "4b6358b9610b"
---

## Đã có phiên bản phát hành chưa?

Rồi. Mọi phiên bản cùng các tệp của chúng nằm trên [trang phiên bản](https://github.com/donislawdev/Naughty-Keyboard/releases), và bản mới nhất luôn ở [phiên bản mới nhất](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Dự án còn non trẻ và định dạng của gói chưa chốt: một phiên bản sau có thể thay đổi nó, và ghi chú phát hành sẽ nói rõ thay đổi ra sao.

## Tôi cần tệp nào?

`nkb-gui` là bảng nhỏ, cửa sổ gõ giá trị vào ô bạn đang đứng. `nkb` là dòng lệnh. Mỗi phiên bản có một tệp nén cho mỗi chương trình và mỗi hệ điều hành, và `VERSION` bên dưới thay cho số phiên bản, ví dụ `0.7.0`:

{{< downloads >}}

Việc gõ vào cửa sổ khác hoạt động trên Windows, macOS và Linux, và mỗi hệ điều hành có điều kiện riêng: macOS cần quyền Trợ năng, còn Linux cần phiên X11 hoặc phiên Wayland có IBus đang chạy. [Giới hạn của chương trình](/docs/limits/) nói rõ phần còn lại.

## Có bộ cài đặt cho Windows không?

Có, {{< installer >}}, gồm cả hai chương trình. Nó yêu cầu quyền quản trị vì cài cho mọi tài khoản trên máy: bảng nhỏ xuất hiện trong menu Start với tên Naughty Keyboard và `nkb` được thêm vào `PATH` của hệ thống, nên dùng được trong mọi terminal mới. Phiên bản mới hơn cài đè lên bản cũ, và khi bạn gỡ cài đặt trong Cài đặt, Ứng dụng, các thiết lập của bạn vẫn được giữ lại.

## Có tiện ích cho trình duyệt không?

Có, cho Chrome {{< oldest-browser "chrome" >}} trở lên, Microsoft Edge và Firefox {{< oldest-browser "firefox" >}} trở lên. Tiện ích gõ giá trị từ chính các gói đó vào một ô trên trang web và không cần gì ngoài trình duyệt. Cài đặt từ [Cửa hàng Chrome trực tuyến](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [tiện ích bổ sung của Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) hoặc [tiện ích của Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Mỗi phiên bản cũng kèm nó trong ba tệp: `nkb-extension_VERSION_chrome.zip` cho Chrome và Edge, `nkb-extension_VERSION_firefox.zip` cho Firefox, và `nkb-extension_VERSION_source.tar.gz`, mã nguồn tạo ra cả hai. [Trang về tiện ích](/docs/browser-extension/) giải thích cách cài từ các tệp này và tiện ích đọc những gì.

## Trong tệp nén có gì?

Chương trình, `LICENSE`, `README.md` và `THIRD-PARTY-NOTICES.txt`, ghi giấy phép của mọi thứ có trong chương trình. Các tệp không nằm trong thư mục nào, nên hãy giải nén mỗi tệp nén vào một thư mục riêng.

- **Windows.** Các chương trình được ký, có dấu thời gian, nên Windows hiện tên nhà phát hành. Chạy `nkb.exe` từ terminal hoặc mở `nkb-gui.exe`.
- **macOS.** Mỗi chương trình là một gói ứng dụng, `nkb.app` hoặc `nkb-gui.app`, được ký và được Apple công chứng, kèm sẵn vé xác nhận. Bên cạnh có một liên kết để `./nkb` cũng chạy được. Hãy giữ gói ứng dụng và liên kết cạnh nhau. Hệ thống từ chối bản sao chương trình bị lấy ra khỏi gói, vì chữ ký bao trùm cả gói.
- **Linux.** Các chương trình không được ký, và các chứng thực đi kèm mỗi phiên bản cho biết chúng đến từ đâu. Bảng nhỏ cần một phiên màn hình nền, X11 hoặc Wayland.

## Làm sao kiểm tra tệp đã tải?

Mỗi phiên bản ghi SHA-256 của từng tệp nén và hai chứng thực có chữ ký: một về cách nó được dựng, một về nội dung của từng tệp. [Kiểm tra tệp đã tải](/docs/verify-a-download/) có các lệnh và cho biết mỗi lệnh chứng minh điều gì.

## Làm sao tự dựng từ mã nguồn?

Bạn cần [Rust](https://rustup.rs/) {{< rust-version >}} trở lên.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Sau đó dòng lệnh nằm ở `target/release/nkb` và bảng nhỏ ở `target/release/nkb-gui`. `cargo test --workspace` chạy toàn bộ bài kiểm thử.
