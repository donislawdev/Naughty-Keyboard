---
title: Tìm ký tự ẩn trong văn bản
url: /vi/cong-cu/ky-tu-an/
seoTitle: Ký tự ẩn, ký tự tàng hình - tìm và xóa trong văn bản
description: "Dán văn bản để tìm mọi ký tự ẩn: khoảng trắng không độ rộng, khoảng trắng không ngắt và các loại khác. Xem chúng nằm ở đâu và sao chép văn bản sạch."
lead: "Dán một đoạn văn bản để thấy mọi ký tự vốn không nhìn thấy được: nó nằm ở đâu, tên là gì, và văn bản khi không còn nó."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Ký tự ẩn là gì?

Là ký tự chiếm một vị trí trong văn bản nhưng không hiện gì trên màn hình, hoặc chỉ hiện một khoảng hở. Phần lớn tồn tại vì có lý do: ký tự này cho biết từ dài được phép ngắt ở đâu, ký tự kia ghép nhiều emoji thành một, ký tự khác giữ con số và đơn vị của nó trên cùng một dòng. Chúng trở thành vấn đề khi đi theo văn bản được sao chép đến nơi không ngờ tới chúng. Mật khẩu có khoảng trắng không độ rộng ở cuối là một mật khẩu khác. Tên chứa khoảng trắng không ngắt sẽ không được tìm thấy khi bạn tìm bằng khoảng trắng thường.

Những ký tự hay gặp nhất:

| Ký tự | Tên | Thường đến từ đâu |
|---|---|---|
| `U+00A0` | khoảng trắng không ngắt | trang web, trình soạn thảo, dấu câu tiếng Pháp |
| `U+200B` | khoảng trắng không độ rộng | trang web cho phép ngắt từ dài hoặc địa chỉ |
| `U+FEFF` | dấu thứ tự byte (BOM) | đầu tệp do một chương trình Windows lưu |
| `U+00AD` | dấu gạch nối mềm | sách điện tử và trang web có ngắt từ |
| `U+202F` | khoảng trắng hẹp không ngắt | số có khoảng cách, dấu câu tiếng Pháp, một số chatbot |
| `U+200E`, `U+200F` | dấu chỉ hướng | văn bản lẫn tiếng Ả Rập hoặc Do Thái, ngày tháng sao chép từ Windows |
| `U+2800` | ô Braille trống | cái tên “trống” trong trò chơi hoặc ứng dụng nhắn tin |

## Văn bản sạch khác gì so với bản gốc?

- Ký tự chỉ biết ẩn nấp **bị xóa**: khoảng trắng không độ rộng, dấu gạch nối mềm, dấu chỉ hướng, ký tự điều khiển.
- Khoảng trắng loại khác trở thành **khoảng trắng thường**, và ngắt dòng loại khác thành ngắt dòng thường, để các từ không dính vào nhau.
- Ký tự mà văn bản cần thì **được giữ lại**. Một emoji gia đình gồm ba emoji nối với nhau bằng hai ký tự ẩn, và không có chúng nó tách thành ba người. Tiếng Ba Tư và tiếng Hindi viết một số từ bằng chính những ký tự này.

Khoảng trắng, tab và ngắt dòng thường được giữ nguyên, kể cả ở đầu và ở cuối. Nếu văn bản bắt đầu hoặc kết thúc bằng khoảng trắng, công cụ sẽ cho biết.

## ChatGPT có chèn ký tự ẩn vào văn bản không?

Đôi khi trong đó có những khoảng trắng lạ. Năm 2025, khoảng trắng hẹp không ngắt, `U+202F`, được tìm thấy trong các câu trả lời dài của một số mô hình ChatGPT. Dán văn bản vào ô bên trên và bạn sẽ thấy văn bản của mình có hay không.

Chúng không chứng minh được ai đã viết văn bản. Những khoảng trắng đó cũng đến từ trình soạn thảo và trang web, còn văn bản của chatbot thường không có ký tự nào như vậy. Xóa chúng không làm thay đổi từ nào, và không giúp văn bản qua mặt một chương trình đánh giá lối viết.

## Ký tự ẩn có thể mang thông điệp không?

Có. Unicode có một bộ ký tự thẻ, mỗi chữ cái một ký tự, không hiện gì cả, và một chuỗi bộ chọn biến thể đứng sau một emoji có thể chứa cả một đoạn văn. Con người không thấy gì. Một chương trình đọc văn bản, kể cả chatbot, có thể đọc hết, và vì thế chúng được dùng để tuồn chỉ dẫn cho chatbot hoặc đưa từ ngữ lọt qua bộ lọc thư. Khi công cụ tìm thấy một thông điệp như vậy, nó hiện nội dung ra.

## Công cụ không tìm thấy gì?

- **Chữ trông giống chữ khác**, như chữ Kirin `U+0430` thay cho chữ `a` Latinh. Chúng nhìn thấy được, nên không có gì bị ẩn. Trang [So sánh hai đoạn văn bản](/tools/compare-two-texts/) sẽ tìm ra chúng.
- **Văn bản bị giấu bằng cách trình bày**: chữ trắng trên nền trắng hoặc cỡ chữ bằng không. Khi dán vào đây dưới dạng văn bản thuần, nó hiện ra bình thường.
- **Ngắt dòng, trong Firefox trên Windows và macOS.** Trình duyệt này đổi ngắt dòng của Windows thành loại thường trước khi trang web nhìn thấy văn bản được dán.

Một văn bản có thể dài đến 200.000 ký tự.

## Làm sao thử các ký tự này trên biểu mẫu của tôi?

Hãy gõ chúng vào và xem biểu mẫu giữ lại gì. Gói [whitespace](/packs/whitespace/) có sẵn các ký tự này dưới dạng giá trị, mỗi giá trị kèm điều nó làm hỏng, và [chuỗi kiểm thử Unicode](/unicode-test-strings/) lo phần văn bản khó còn lại. Trong terminal, `nkb tool inspect` cho biết điều tương tự về một tệp: [nkb tool inspect](/docs/cli/tool/inspect/).
