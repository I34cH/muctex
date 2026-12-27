# TASKS

Đánh dấu xong chỉ khi mục "Kiểm" đã chạy và đạt.

## Nền

- [x] **T1** Dựng khung Tauri 2 + Svelte 5 + TypeScript. Kiểm: `npm run tauri build` ra file chạy.

## Backend (Opus)

- [x] **T2** `project.rs`: đường dẫn an toàn, cây file, đọc/ghi, tìm kiếm, file chính. Kiểm: `cargo test project`.
- [x] **T3** `log.rs`: lỗi, cảnh báo, gói thiếu. Kiểm: `cargo test log`.
- [x] **T4** `compile.rs`: latexmk, huỷ, thư mục build. Kiểm: `cargo test compile` với TeX thật.
- [x] **T5** `synctex.rs`: nhảy hai chiều. Kiểm: `cargo test synctex` trên file do TeX sinh ra.
- [x] **T6** `tex.rs`: dò TeX, cài gói thiếu. Kiểm: `cargo test installs_missing -- --ignored` với PATH trỏ tới một bản sao TinyTeX.
- [x] **T7** Ba mẫu project. Kiểm: cả ba biên dịch không lỗi.

## Giao diện (Sonnet, theo hợp đồng trong SPEC)

- [x] **T8** Bố cục, thanh trên, cây file, hộp thoại Mới/Mở.
- [x] **T9** Trình soạn thảo, tab, thanh công cụ, tự lưu.
- [x] **T10** Xem PDF, SyncTeX, giữ vị trí cuộn.
- [x] **T11** Bảng lỗi, thanh cài gói thiếu, mục lục, tìm kiếm, ký hiệu.

- [x] **T14** Chế độ Visual, tự biên dịch khi ngừng gõ, thêm engine LaTeX.

Kiểm T8 đến T11 và T14: `npm run check` không lỗi và chạy thử trên app thật.

## Chốt (Opus)

- [x] **T12** Rà mã giao diện, chạy thử toàn bộ luồng: tạo đề, biên dịch, sửa lỗi, nhảy hai chiều, xuất PDF.
- [x] **T13** README, LICENSE (MIT), bộ cài Windows.

## 0.1.1

- [x] Tự chạy lại khi XeLaTeX bị sập giữa chừng.
- [x] Gợi ý engine từ `latexmkrc` và gói đang dùng.
- [x] Kéo giãn khung Vấn đề.
- [x] Cài `makeindex`, `biber`; báo lỗi rõ cho tài liệu trống, thiếu gói tiếng Việt, shell-escape.

## 0.1.2

- [x] Xem ảnh, SVG và trang đầu của PDF ngay trong app.
- [x] Thêm file có sẵn vào project.
- [x] Quay lại app thì cập nhật cây file và nạp phần sửa từ app khác.
- [x] Nhận ra file chính có BOM ở đầu.
- [x] Tăng số lần tự chạy lại khi XeLaTeX sập từ 3 lên 6.

## 0.2.0

- [x] Trang quản lý project: tìm, sắp xếp, đổi tên, nhân bản, thùng rác, nhập và xuất .zip.
- [x] Ảnh và PDF mở thành tab, PDF lật được từng trang.
- [x] Menu "…" và chuột phải trong cây file và tab.
- [x] Kéo thả để chuyển file, thêm file từ Explorer.
- [x] Logo mới.

## Còn để ngỏ

- [ ] Thử gõ thật bằng Unikey/Telex khi bật tự biên dịch (mới thử bằng giả lập).
- [ ] Thử hộp thoại Xuất PDF, tài liệu dài trên 100 trang, macOS, Linux, MiKTeX.
- [ ] Công thức dùng lệnh tự định nghĩa hiện chữ đỏ ở chế độ Visual.
- [ ] Xem trước ảnh EPS và TIFF; dán ảnh từ bộ nhớ tạm; kéo cả thư mục từ Explorer vào.
