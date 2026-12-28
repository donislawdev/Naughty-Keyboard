+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: dữ liệu kiểm thử làm hỏng biểu mẫu"
description = "Gõ giá trị kiểm thử khó vào bất kỳ ô nào chỉ với một phím tắt: khoảng trắng vô hình, ngày không tồn tại, công thức, văn bản dài. Miễn phí, không cần mạng."

[hero]
eyebrow = "GUI + CLI"
title = "Biểu mẫu của bạn chạy tốt."
turn = "Cho đến khi có người gõ thứ này."
lead = "**Naughty Keyboard** gõ giá trị khó tiếp theo vào ô trước mặt bạn, chỉ với một phím tắt. Có {values} giá trị trong {packs} gói, và mỗi giá trị cho biết nó thường làm hỏng điều gì và một ứng dụng đúng sẽ làm gì."
facts = [
  "Miễn phí và mã nguồn mở, GPL-3.0",
  "Không thu thập dữ liệu, không kết nối mạng",
  "Gõ trên Windows, macOS và Linux",
]
chord_says = "gõ giá trị tiếp theo"
rows_label = "Bốn giá trị và điều chúng gây ra cho biểu mẫu"
rows = [
  { ref = "magic-values/word-null", says = "quay lại thành ô trống" },
  { ref = "export-breakers/formula-equals", says = "xuất ra thành công thức" },
  { ref = "dates-impossible/feb-30", says = "bị đẩy sang ngày 2 tháng 3" },
  { ref = "whitespace/trailing-space", says = "không tìm thấy tài khoản" },
]

[tools]
eyebrow = "Công cụ online"
title = "Kiểm tra văn bản ngay tại đây, không cần cài đặt"
text = "Tìm ký tự ẩn, đếm ký tự nhìn thấy, so sánh hai đoạn văn bản trông giống nhau, hoặc tạo văn bản có độ dài chính xác. Các công cụ chạy trong trình duyệt của bạn và văn bản không rời khỏi trang."

[catalogue]
eyebrow = "Danh mục"
title = "Những giá trị biểu mẫu của bạn chưa từng gặp"
text = "Chúng không tinh vi và cũng không bí mật. Phần lớn đến từ người dùng thật và dữ liệu thật, một số là các phép thử escape kinh điển, và không ai gõ chúng bằng tay vì quá nhàm chán."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Test case mẫu cho ô nhập văn bản, từng giá trị một" }

[steps]
eyebrow = "Cách hoạt động"
title = "Ba bước, và con trỏ vẫn ở trong ô"
items = [
  { title = "Bấm vào một ô", text = "Trong bất kỳ ứng dụng nào: trình duyệt, chương trình trên máy, terminal." },
  { title = "Nhấn", chord = "Alt+Shift+N", text = "Bảng nhỏ của chương trình xóa sạch dòng và gõ giá trị tiếp theo của gói. Nó không bao giờ chiếm tiêu điểm bàn phím, nên con trỏ vẫn ở nơi bạn đã đặt." },
  { title = "Xem kết quả", text = "Khi một giá trị làm hỏng điều gì đó, [[Alt+Shift+B]] sao chép một khối báo cáo để dán vào ticket: giá trị nào, được gõ ra sao, lớn bao nhiêu và có đến đủ hay không." },
]

[packs]
eyebrow = "{packs} gói, {values} giá trị"
title = "Chọn gói theo thứ bạn đang kiểm thử"
text = "Mỗi giá trị cho biết nó thường làm hỏng điều gì và một ứng dụng đúng sẽ làm gì. Các gói được dùng miễn phí theo giấy phép CC BY 4.0."
link = "Tất cả các gói và giá trị"

[cli]
eyebrow = "Dòng lệnh"
title = "Dành cho cả script"
text = "`nkb` in bất kỳ gói nào dưới dạng JSON, CSV hoặc mỗi dòng một giá trị, có escape hoặc để nguyên. Giá trị đi ra đầu ra chuẩn còn phần báo cáo đi ra đầu ra lỗi, nên tệp được chuyển hướng chỉ chứa giá trị. Mỗi lệnh có mã thoát để pipeline dựa vào."
link = "Tất cả các lệnh và tùy chọn"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Điều nó không bao giờ làm"
title = "Một công cụ gõ vào cửa sổ khác phải đáng tin cậy"
text = "Mỗi mục là một lời hứa, và phần lớn được một bài kiểm thử trong kho mã canh giữ: nếu lời hứa bị phá, bản dựng sẽ thất bại."
link = "Nó đọc gì, ghi gì và cách kiểm chứng"
items = [
  { title = "Không kết nối mạng", text = "Không thu thập dữ liệu, không kiểm tra bản cập nhật, không tải gì xuống khi đang chạy." },
  { title = "Không đọc nội dung cửa sổ", text = "Chỉ đọc loại điều khiển đang có tiêu điểm và tên tệp chương trình của nó. Không bao giờ đọc tiêu đề, văn bản hay giá trị." },
  { title = "Chỉ dùng bộ nhớ tạm khi bạn yêu cầu", text = "Khối báo cáo, chế độ bộ nhớ tạm và các nút Copy ghi vào đó, và một ô trong cửa sổ Tools đọc nó khi bạn dán, luôn sau một lần nhấn phím hoặc bấm chuột. Nó không bao giờ tự dán gì vào chương trình khác thay bạn." },
  { title = "Không nghe lén bàn phím", text = "Các phím tắt được đăng ký với hệ thống, và hệ thống chỉ báo những tổ hợp đó, không báo phím nào khác." },
  { title = "Không cần quyền quản trị", text = "Nó không yêu cầu quyền này và không tự nâng quyền của mình." },
  { title = "Một gói hợp lệ toàn bộ hoặc không gì cả", text = "Tệp gói được kiểm tra trước khi đọc, và bị từ chối nếu có bất kỳ lỗi nào." },
]

[cta]
title = "Hãy tìm ra lỗi trước người dùng của bạn"
text = "Miễn phí, không cần tài khoản, không thu thập dữ liệu. Có cả bảng nhỏ và dòng lệnh, cho Windows, macOS và Linux."
+++
