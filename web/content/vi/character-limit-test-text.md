---
title: Văn bản 1000 ký tự hoặc độ dài chính xác bất kỳ
url: /vi/huong-dan/van-ban-1000-ky-tu/
linkTitle: Văn bản có độ dài chính xác
seoTitle: Tạo văn bản 1000 ký tự để kiểm thử giới hạn ô nhập
description: Sao chép văn bản đúng 10, 50, 100, 255, 500 hoặc 1000 ký tự, hoặc tạo văn bản dài đến 100.000 ký tự, để kiểm thử giới hạn và xem ô cắt ở đâu.
lead: "Để kiểm thử giới hạn ký tự, bạn cần văn bản có độ dài chính xác: một văn bản ngay dưới giới hạn, một văn bản đúng giới hạn và một văn bản vượt một ký tự. Hãy tạo văn bản dài bao nhiêu tùy ý tại đây, hoặc sao chép bản có sẵn cho các giới hạn phổ biến."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Làm sao kiểm thử giới hạn ký tự?

Bằng ba độ dài: dưới giới hạn một ký tự, đúng giới hạn và vượt một ký tự. Đây là phân tích giá trị biên áp dụng cho độ dài, và lỗi nằm ngay ở mép: một ô lưu được 49 và 50 ký tự nhưng âm thầm cắt 51 trông vẫn đúng với mọi văn bản ngắn hơn. Hai độ dài đầu ô phải lưu trọn vẹn. Độ dài thứ ba ô có thể từ chối kèm thông báo, hoặc ngừng nhận thêm chữ ở giới hạn một cách rõ ràng, nhưng không bao giờ được lưu giá trị bị cắt mà không nói.

## Counterstring là gì?

Là văn bản gồm các con số và dấu sao, như `*3*5*7*10*`, trong đó mỗi con số là vị trí của dấu sao đứng sau nó. Khi một ô cắt văn bản, con số cuối cùng cho biết cắt ở đâu: giá trị đã lưu kết thúc bằng `*48*` nghĩa là ô giữ lại 48 ký tự. Mỗi văn bản bên dưới là một counterstring có đúng độ dài đã ghi.

## 10 ký tự

{{< limit-text 10 >}}

## 50 ký tự

{{< limit-text 50 >}}

## 100 ký tự

{{< limit-text 100 >}}

## 255 ký tự

{{< limit-text 255 >}}

## 500 ký tự

{{< limit-text 500 >}}

## 1000 ký tự

{{< limit-text 1000 >}}

## 50 ký tự có luôn là 50 không?

Không. “50 ký tự” là một con số khác nhau với từng phần của ứng dụng. `maxlength` của trình duyệt đếm đơn vị UTF-16, nên một emoji tính là hai. Cột cơ sở dữ liệu có thể đếm ký tự hoặc byte, và một chữ ngoài ASCII, như ệ, chiếm từ hai byte trở lên. Con người đếm thứ mình nhìn thấy. Vẫn là 50 ký tự, tạo từ những chữ khác nhau:

{{< limit-fills >}}

Một ô lưu được năm mươi chữ `a` nhưng cắt một trong các văn bản còn lại đã cho bạn biết nó thực sự đếm gì. [nkb boundary](/docs/cli/boundary/) giải thích phần nào của ứng dụng đếm cái gì.

## Làm sao lấy văn bản cho giới hạn khác?

Trong bảng nhỏ, mục **Length limit** ở cửa sổ giá trị nhận bất kỳ giới hạn nào, đếm theo ký tự, điểm mã, đơn vị UTF-16 hoặc byte. Sau đó các phím tắt gõ lần lượt từng giá trị: chữ cái, ký tự nhiều byte, emoji và counterstring. Từ dòng lệnh:

```console
$ nkb boundary --max-length 72 --format lines
```

Các văn bản trên trang này do cùng một hàm tạo ra, nên chúng giống hệt những gì bảng nhỏ gõ. Những giá trị khác đáng thử trong ô nhập văn bản có trong [test case mẫu cho ô nhập văn bản](/test-cases-for-a-text-field/).
