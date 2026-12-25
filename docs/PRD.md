# PRD: MucTeX (tên tạm)

## Vì sao làm

Overleaf bản đầy đủ phải trả tiền, bản Community Edition thì cần Docker và nặng với một người dùng.
MucTeX là app desktop soạn LaTeX miễn phí, mã nguồn mở: cài là chạy, không tài khoản, file nằm trên máy.

## Người dùng

- Giáo viên soạn đề thi, sinh viên viết báo cáo hoặc luận văn, bằng tiếng Việt.
- Có thể chưa biết TeX Live hay gói LaTeX là gì.

## Bản 1 phải làm được

1. Tạo project từ mẫu (trống, báo cáo, đề kiểm tra) hoặc mở một thư mục có sẵn.
2. Cây file: tạo, đổi tên, xoá (vào thùng rác), đánh dấu file chính.
3. Soạn thảo nhiều tab: tô màu cú pháp, gợi ý lệnh, thanh công cụ chèn nhanh.
4. Biên dịch và xem PDF ngay bên cạnh, có thời gian biên dịch.
5. Báo lỗi dễ hiểu, bấm vào là nhảy tới đúng dòng.
6. Thiếu gói LaTeX thì hỏi rồi cài giúp.
7. Nhảy hai chiều giữa mã và PDF (SyncTeX).
8. Mục lục tài liệu, tìm trong project, bảng ký hiệu.
9. Xuất PDF.
10. Chuyển qua lại giữa chế độ Code và Visual như Overleaf. File gốc luôn là LaTeX.
11. Chọn bộ biên dịch: pdfLaTeX, LaTeX, XeLaTeX, LuaLaTeX.
12. Biên dịch lại nhanh khi chỉ sửa nội dung; có thể bật tự biên dịch khi ngừng gõ.

## Không làm trong bản 1

Cộng tác thời gian thực, tài khoản, đồng bộ đám mây, AI, bảng chỉnh giao diện đề thi.

## Không được để xảy ra

- Mất nội dung người dùng đang gõ.
- Mở project của người lạ mà mã lạ chạy được trên máy.
- App tự gửi dữ liệu ra ngoài. Chỉ lên mạng khi người dùng đồng ý cài gói.

## Đạt khi

- Người đã có TeX: từ lúc mở app đến lúc thấy PDF của mẫu đề kiểm tra dưới 1 phút (không tính tải gói).
- Bộ cài Windows dưới 20 MB, không kể TeX.
- Giấy phép MIT. Windows trước; mã không khoá đường sang macOS và Linux.
