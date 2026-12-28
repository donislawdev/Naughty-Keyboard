---
title: Test case mẫu cho ô nhập văn bản
url: /vi/huong-dan/test-case-o-nhap-van-ban/
seoTitle: Test case mẫu cho ô nhập văn bản - ví dụ với giá trị thật
description: "Test case mẫu cho ô nhập văn bản, từng giá trị một: để trống và ký tự ẩn, giới hạn độ dài, Unicode, số, ngày tháng và giá trị hỏng khi xuất tệp."
lead: Ô nhập văn bản được kiểm thử bằng những giá trị nó sẽ thực sự nhận, không chỉ bằng giá trị mà biểu mẫu được thiết kế cho. Dưới đây là các trường hợp, mỗi trường hợp có một giá trị thật và điều nó thường làm hỏng.
source: "aa22de773741"
---

## Nên kiểm thử ô nhập văn bản bằng gì?

Bằng thứ mà người dùng và dữ liệu thực sự đưa vào, ngoài cái tên mà biểu mẫu được nghĩ ra để nhận: không có gì cả, khoảng trắng không ai thấy, giá trị đúng ở giới hạn độ dài và giá trị vượt qua nó một chút, chữ ngoài ASCII, số và ngày tháng viết theo cách khác, những từ mà bộ phân tích hiểu thành thứ khác, và những ký tự chỉ gây rắc rối khi xuất tệp. Các phần bên dưới xét lần lượt từng loại. Mỗi giá trị lấy từ [danh mục](/packs/), kèm điều nó thường làm hỏng, và dẫn đến điều mà một ứng dụng đúng sẽ làm.

## Sau mỗi giá trị cần kiểm tra gì?

Lần nào cũng năm điều sau:

1. **Có được lưu đúng như đã gõ không?** Mở lại bản ghi và so sánh.
2. **Trình duyệt và máy chủ có thống nhất không?** Giá trị được biểu mẫu chấp nhận mà máy chủ từ chối, hoặc ngược lại, là một trong những phát hiện thường gặp nhất.
3. **Thông báo có nói đúng vấn đề không?** “Giá trị không hợp lệ” cho một giá trị thừa một ký tự đã là một lỗi.
4. **Nó có sống sót qua cả chặng đường không?** Tìm kiếm, chỉnh sửa, xem nó trong danh sách.
5. **Nó có sống sót khi xuất tệp không?** Mở tệp CSV hoặc bảng tính mà ứng dụng tạo ra.

## Trống, khoảng trắng và ký tự ẩn

Hãy thử ranh giới giữa trống và đã điền. Một ô bỏ khoảng trắng ở phía này mà không bỏ ở phía kia sẽ có một giá trị trống với tầng này và có nội dung với tầng sau.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Muốn biết văn bản sẵn có của bạn có giấu ký tự như vậy không, hãy dán nó vào trang [Tìm ký tự ẩn trong văn bản](/tools/hidden-characters/).

## Độ dài và giới hạn

Hãy thử dưới giới hạn một ký tự, đúng giới hạn và vượt một ký tự, rồi một giá trị vượt rất xa. Kiểm tra xem giới hạn đếm ký tự hay byte: trong UTF-8, một chữ ngoài ASCII là một ký tự và từ hai byte trở lên. Trang [Văn bản có độ dài chính xác](/character-limit-test-text/) có sẵn văn bản để sao chép.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Chữ ngoài ASCII và Unicode

Hãy thử những chữ có trong tên người dùng của bạn, và những ký tự làm thay đổi cách văn bản được đếm, so sánh hoặc hiển thị.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Những từ mà bộ phân tích hiểu thành thứ khác

Hãy thử những từ có nghĩa là “không có giá trị”, “sai” hoặc “không phải số” đối với một chương trình nào đó giữa ô nhập và cơ sở dữ liệu.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Số

Hãy thử giá trị nhỏ nhất và lớn nhất mà ô chấp nhận và các số ngay bên ngoài, hai đầu mút của kiểu số, một giá trị âm ở nơi không ai ngờ, và những con số viết theo cách của nước khác. Với giới hạn của ô của chính bạn, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) tạo sẵn các giá trị.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Ngày tháng

Hãy thử ngày đầu và ngày cuối mà ô chấp nhận và những ngày ngay bên ngoài, ngày không tồn tại, ngày đọc được theo hai cách, và những năm ngoài khoảng thông thường. Với khoảng ngày của ô của chính bạn, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) tạo sẵn các giá trị.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Giá trị chỉ hỏng khi xuất tệp

Hãy thử những gì xảy ra sau biểu mẫu. Một giá trị qua được bước kiểm tra vẫn có thể làm hỏng tệp mà ứng dụng xuất ra và bảng tính của người mở nó.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Tên tệp

Với ô mà giá trị trở thành tên tệp, hãy thử những tên mà hệ thống tệp từ chối hoặc hiểu theo cách khác.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Làm sao thử hết thật nhanh?

Dùng bảng nhỏ, mỗi giá trị một phím tắt: bấm vào ô, nhấn {{< kbd "Alt+Shift+N" >}}, xem kết quả, rồi nhấn lần nữa để sang giá trị tiếp theo. Khi một giá trị làm hỏng điều gì đó, {{< kbd "Alt+Shift+B" >}} sao chép một khối báo cáo để dán vào ticket. [Các bước đầu tiên](/docs/getting-started/) mất khoảng hai phút.

Với kiểm thử tự động, `nkb emit` in bất kỳ gói nào dưới dạng JSON, CSV hoặc mỗi dòng một giá trị:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Danh mục có {{< count "value" >}} giá trị trong {{< count "pack" >}} gói, và [các trang gói](/packs/) hiện tất cả.
