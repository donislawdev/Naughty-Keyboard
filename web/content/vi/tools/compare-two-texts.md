---
title: So sánh hai đoạn văn bản
url: /vi/cong-cu/so-sanh-hai-doan-van-ban/
seoTitle: So sánh 2 đoạn văn bản online - tìm chỗ khác bị ẩn
description: "Hai văn bản trông giống nhau mà không phải? Dán cả hai và xem từng ký tự khác nhau kèm tên Unicode: chữ na ná, khoảng trắng ẩn, dấu tách rời."
lead: Dành cho hai văn bản trông giống nhau nhưng bị coi là khác nhau. Dán cả hai để biết chúng có giống nhau không, và từng ký tự khác nhau kèm tên của nó.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Khi nào công cụ này có ích?

Khi mắt bạn nói “giống” còn chương trình nói “không”: đăng nhập thất bại dù tên gõ đúng, tìm kiếm không ra một từ nằm ngay đó, hai dòng trong bảng tính không chịu khớp, phép kiểm tra để lọt cùng một tên hai lần. Phép so sánh thông thường chỉ đánh dấu dòng. Công cụ này cho biết đó là ký tự nào, kể cả khi bạn không nhìn thấy nó.

## Vì sao hai văn bản trông giống nhau lại không giống?

Có năm lý do thường gặp, và công cụ cho biết đó là lý do nào:

- **Dấu được viết theo hai cách.** `é` có thể là một ký tự, hoặc là `e` theo sau bởi một dấu riêng. macOS lưu tên tệp theo cách thứ hai, phần lớn bàn phím gõ theo cách thứ nhất. Với chữ tiếng Việt có dấu, chuyện này xảy ra rất thường xuyên.
- **Ký tự ẩn**, như khoảng trắng không độ rộng hoặc khoảng trắng không ngắt đi theo văn bản được sao chép. Trang [Tìm ký tự ẩn trong văn bản](/tools/hidden-characters/) tìm chúng trong một văn bản và xóa đi.
- **Khoảng trắng hoặc ngắt dòng ở đầu hoặc cuối**, thường đi kèm khi sao chép một ô hoặc một dòng.
- **Chữ cái của bảng chữ khác nhưng trông y hệt.** Chữ Kirin `U+0430` trông như chữ `a` Latinh. Địa chỉ ngân hàng giả mạo được tạo ra theo cách đó.
- **Dạng khác của cùng một ký tự**: chữ `Ａ` rộng gõ từ bàn phím tiếng Nhật, hoặc `ﬁ` là một ký hiệu duy nhất sao chép từ tệp PDF.

## Có phân biệt chữ hoa và chữ thường không?

Có. Mọi ký tự đều được tính, nên `Anna` và `anna` khác nhau, và công cụ chỉ ra hai chữ cái đó.

## Văn bản có thể dài bao nhiêu?

Mỗi văn bản tối đa 200.000 ký tự. Khi hai văn bản có quá ít điểm chung thì không có danh sách khác biệt nào hữu ích, và công cụ nói thẳng điều đó thay vì vẽ ra một danh sách.

## Có làm được từ dòng lệnh không?

Có. `nkb tool compare` đưa ra cùng câu trả lời cho hai tệp, và mã thoát cho biết có khác biệt hay không, nên script có thể dùng được. Xem [nkb tool compare](/docs/cli/tool/compare/). Để thử xem hệ thống của chính bạn xử lý những cặp như vậy ra sao, hãy dùng gói [look-alike-pairs](/packs/look-alike-pairs/).
