---
title: Đếm ký tự
url: /vi/cong-cu/dem-ky-tu/
seoTitle: Đếm ký tự online - có và không có khoảng trắng, số từ
description: Đếm số ký tự của văn bản có và không có khoảng trắng, số từ, số dòng, số byte, và xem văn bản có vừa giới hạn không. Ngay trong trình duyệt của bạn.
lead: Nhập hoặc dán văn bản để xem có bao nhiêu ký tự, từ và dòng. Nhập thêm giới hạn, bạn sẽ thấy văn bản có vừa hay không theo cách đếm của trình duyệt, cơ sở dữ liệu hoặc con người.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Mỗi con số đếm cái gì?

- **Ký tự** là thứ bạn nhìn thấy như một: một chữ cái, một chữ số, một khoảng trắng, một dấu xuống dòng. Emoji ghép từ nhiều phần tính là một, chữ cái có dấu cũng vậy.
- **Không tính khoảng trắng** bỏ qua khoảng trắng, tab và dấu xuống dòng.
- **Từ** là các phần nằm giữa những khoảng trắng, nên “xin chào” tính là hai từ, và một dấu gạch đứng riêng cũng tính là một.
- **Dòng** là những dòng bạn tạo bằng phím Enter. Một dòng dài tự xuống hàng cho vừa ô nhập vẫn là một dòng.

Các con số thay đổi khi bạn gõ. Văn bản có thể dài tới khoảng một triệu ký tự.

## Vì sao công cụ khác lại đếm ra con số khác?

Vì chương trình đếm thứ nó lưu, không phải thứ bạn nhìn thấy. Một ký tự trên màn hình có thể gồm nhiều phần bên trong:

| Trông như một ký tự | Điểm mã | Đơn vị UTF-16 | Byte |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, một chữ cái và một dấu riêng | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Và mỗi chương trình chọn một trong các cách:

| Đếm theo | Ai đếm như vậy |
|---|---|
| ký tự như con người nhìn thấy | người viết “tối đa 50 ký tự” trong bản đặc tả |
| điểm mã | `varchar(n)` trong PostgreSQL, `len()` trong Python |
| đơn vị UTF-16 | `maxlength` trong trình duyệt, `length` trong JavaScript và Java, `nvarchar(n)` trong SQL Server |
| byte | `varchar(n)` trong SQL Server, `strlen()` trong PHP, `len()` trong Go |

Vì vậy biểu mẫu có thể nhận một văn bản mà sau đó cơ sở dữ liệu phía sau lại cắt bớt. Dấu xuống dòng là một cái bẫy riêng: với `maxlength` nó là một ký tự, còn khi gửi biểu mẫu nó là hai.

## Đếm ký tự trong Excel và Word như thế nào?

- **Trong Excel**, gõ **=LEN(A1)** vào một ô trống để có độ dài văn bản trong ô A1, kể cả khoảng trắng. Nhiều emoji tính là hai, hoặc là một trong sổ làm việc có [phiên bản tương thích 2](https://support.microsoft.com/excel/compatibility-versions).
- **Trong Word**, bấm vào số từ trên thanh ở cuối cửa sổ. Một cửa sổ nhỏ mở ra với số ký tự, có và không có khoảng trắng, và số dòng.

## Làm sao kiểm thử giới hạn trong biểu mẫu?

Trang này cho biết văn bản dài bao nhiêu. Để xem ô nhập cắt ở đâu, bạn cần điều ngược lại, văn bản có độ dài chính xác: một văn bản ngay dưới giới hạn, một văn bản đúng giới hạn và một văn bản vượt quá. [Tạo tại đây](/character-limit-test-text/), với cùng bốn cách đếm. Nếu văn bản của bạn lấy từ trang web hoặc chatbot và con số có vẻ quá lớn, hãy tìm [ký tự ẩn](/tools/hidden-characters/) trong đó.
