---
title: MCP server với dữ liệu kiểm thử cho trợ lý AI
url: /vi/mcp-server/
linkTitle: Trợ lý AI (MCP)
seoTitle: MCP server với dữ liệu kiểm thử cho Claude Code và Codex
description: Để Claude Code, VS Code, Codex hoặc trợ lý AI khác lấy từ Naughty Keyboard những giá trị làm hỏng biểu mẫu khi viết bài kiểm thử cho bạn.
lead: Để trợ lý AI viết bài kiểm thử cho bạn lấy giá trị từ Naughty Keyboard, mỗi giá trị kèm điều nó làm hỏng và điều một ứng dụng đúng sẽ làm.
source: "91a3ee53c583"
---

## Trợ lý nhận được gì?

Hãy nhờ nó viết bài kiểm thử cho một ô của biểu mẫu, và nó có thể lấy giá trị từ các gói thay vì tự bịa ra. Mỗi giá trị đi kèm điều nó thường làm hỏng và điều một ứng dụng đúng làm với nó, nên bài kiểm thử có thể xác nhận nhiều hơn việc không có gì bị sập. Ký tự không ai nhìn thấy được gửi dưới dạng chuỗi escape, ví dụ `\u200b`, và không bị mất trên đường đến mã của bạn.

Cầu nối là Model Context Protocol, MCP, mà phần lớn ứng dụng trợ lý đều hiểu. Ứng dụng khởi chạy `nkb mcp` trên máy của bạn khi cần và dừng nó khi xong việc.

## Làm sao thêm nó vào?

Bạn cần phiên bản Naughty Keyboard mới hơn 0.7.0.

1. [Tải xuống](/download/) `nkb`, chương trình dòng lệnh, và đặt nó ở nơi cố định, vì ứng dụng ghi nhớ vị trí đó.
2. Chạy `nkb mcp allow`. Trước đó trợ lý không nhận được gì, và chỉ cần chạy một lần cho mọi ứng dụng. Công tắc trợ lý AI trong phần cài đặt của chương trình cũng có tác dụng như vậy.
3. Chạy `nkb mcp config` để xem các ứng dụng nó biết, rồi chạy lần nữa với tên ứng dụng của bạn:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Làm theo dòng đầu tiên. Với phần lớn ứng dụng, câu trả lời là một đoạn văn bản và tên tệp cài đặt cần đặt nó vào. `nkb` không tự thay đổi cài đặt nào.

Nó biết Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code và Qwen Code. Với ứng dụng khác có thể khởi chạy MCP server trên máy của bạn, `nkb mcp config other` đưa ra lệnh và tham số.

## Tôi có thể hỏi gì?

Hãy viết như nói với một người. Vài ví dụ:

- “Viết bài kiểm thử cho ô email của biểu mẫu đăng ký. Lấy giá trị từ Naughty Keyboard.”
- “Bình luận được dài đến 255 ký tự. Tôi nên gõ gì vào đó?”
- “Hai cái tên này trông giống nhau mà so sánh lại thất bại. Vì sao?”
- “Có gì bị giấu trong văn bản này không?”

Khi đó trợ lý chọn một trong bảy công cụ. Bạn thấy tên của chúng khi ứng dụng hỏi có được dùng hay không:

| Công cụ | Trả lời câu hỏi gì |
|---|---|
| `list_packs` | Có những gói nào, mỗi gói để làm gì và hợp với loại ô nào |
| `get_values` | Các giá trị cho một loại ô, như `email` hoặc `date`, hoặc của một gói |
| `find_values` | Các giá trị tìm theo từ tiếng Anh, như “leap year” |
| `boundary_values` | Các giá trị ngay bên trong, đúng tại và ngay bên ngoài một giới hạn: độ dài, khoảng số hoặc khoảng ngày |
| `inspect_text` | Trong văn bản có gì, kể cả những ký tự không ai nhìn thấy |
| `compare_texts` | Vì sao hai văn bản trông giống nhau lại không giống |
| `check_pack` | Gói bạn đang viết có theo đúng quy tắc không, như [`nkb lint`](/docs/cli/lint/) trả lời |

Ngoài ra có ba cuộc trò chuyện soạn sẵn, trong những ứng dụng có hiển thị chúng: `test_a_field`, `write_field_tests` và `why_not_equal`. Mỗi cuộc sẽ hỏi bạn điều nó cần biết, như ô nhập và giới hạn của ô.

Hãy đọc những gì trợ lý viết trước khi giữ lại. Mô hình vẫn có thể làm thay đổi một giá trị giữa chừng. Trang [Tìm ký tự ẩn trong văn bản](/tools/hidden-characters/) cho thấy thực sự có gì trong một dòng mã của nó.

Điều tương tự có thể xảy ra với văn bản bạn đưa cho nó. Khi mô hình chép lại thứ bạn đã dán, một khoảng trắng lạ dễ biến thành khoảng trắng thường, rồi nó nói hai văn bản giống nhau trong khi văn bản của bạn thì không. Để chắc chắn, [hãy so sánh trên trang này](/tools/compare-two-texts/): trang đó nhận cả hai văn bản nguyên vẹn.

## Nó thấy gì, và dữ liệu đi đâu?

- **Nó tắt cho đến khi bạn cho phép.** `nkb mcp deny` tắt nó trở lại, kể cả với ứng dụng đang chạy.
- **Nó chạy trên máy của bạn** và không mở kết nối mạng nào. Nó không ghi tệp và không mở tệp nào do trợ lý chỉ định.
- **Nó không bao giờ gõ vào cửa sổ và không bao giờ chạm vào bộ nhớ tạm.** Lệnh dùng để gõ, [`nkb send`](/docs/cli/send/), không nằm trong các công cụ, nên không văn bản nào trợ lý đọc được ở đâu đó có thể khiến nó gõ thay bạn.
- **Trợ lý chỉ nhận các gói có sẵn trong chương trình.** Gói của bạn và của nhóm bạn vẫn ở chỗ bạn.
- **Điều bạn nói với trợ lý sẽ đến nhà cung cấp của nó**, kể cả văn bản bạn nhờ nó xem hoặc so sánh ở đây. Naughty Keyboard không thay đổi điều đó.

Ứng dụng thường giữ nhật ký về các server của nó. `nkb` ghi vào đó một dòng mỗi khi trợ lý dùng một công cụ: công cụ nào, và nó có trả lời hay không. Văn bản bạn nhờ xem không bao giờ nằm trong đó.

## Còn những giá trị trông như tấn công thì sao?

Một vài gói chứa các phép thử escape kinh điển, được đánh dấu `offensive` trong bảng nhỏ. Trợ lý nhận chúng với cùng dấu hiệu đó và lời dặn chỉ dùng trên hệ thống của bạn hoặc hệ thống bạn được phép kiểm thử. Điều đó cũng áp dụng cho bạn.
