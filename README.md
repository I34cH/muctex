<img src="public/favicon.svg" width="72" alt="">

# MucTeX

App desktop soạn LaTeX, miễn phí và mã nguồn mở. Gõ bên trái, xem PDF bên phải. Không cần tài khoản, không cần Docker, file nằm trên máy bạn.

- Hai chế độ Code và Visual trên cùng một file LaTeX.
- pdfLaTeX, LaTeX, XeLaTeX, LuaLaTeX. App tự gợi ý theo dòng `% !TEX program = xelatex`, theo `latexmkrc` của Overleaf hoặc theo gói đang dùng.
- Báo lỗi bằng tiếng Việt, bấm vào là tới đúng dòng.
- Thiếu gói thì app hỏi rồi cài giúp (cần TinyTeX hoặc TeX Live).
- Trang quản lý project: tìm, sắp xếp, đổi tên, nhân bản, nhập `.zip` từ Overleaf, xuất `.zip`.
- Xem ảnh và PDF trong tab. Kéo thả để chuyển hoặc thêm file.
- Nhảy hai chiều giữa mã và PDF.
- Mẫu: trống, báo cáo, đề kiểm tra.

## Tải về

Bộ cài Windows ở trang [Releases](https://github.com/I34cH/muctex/releases/latest). Bộ cài chưa ký số nên Windows có thể cảnh báo; bạn đối chiếu được mã SHA-256 ghi ở trang đó.

## Cần có TeX

App dùng bộ TeX trên máy bạn. Nếu chưa có, cài [TinyTeX](https://yihui.org/tinytex/) (gọn) hoặc [TeX Live](https://tug.org/texlive/) (đầy đủ). MiKTeX chưa được thử, và app không tự cài gói giúp cho MiKTeX.

## Tự build

Cần Node.js 22 trở lên, Rust, và [các công cụ Tauri yêu cầu](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/I34cH/muctex.git
cd muctex
npm install
npm run tauri dev      # chạy thử
npm run tauri build    # tạo bộ cài trong src-tauri/target/release/bundle
```

Kiểm tra:

```sh
npm run check
npm run build          # cargo test cần thư mục dist
node --test src/lib/visual.test.ts src/lib/latex.test.mjs src/lib/projects.test.mjs
cd src-tauri && cargo test
```

Mới chạy thử trên Windows 11. Mã không khoá riêng cho Windows, nhưng macOS và Linux chưa được kiểm tra.

## An toàn

Mở project của người khác không làm mã của họ chạy trên máy bạn: app bỏ qua `.latexmkrc` và tắt shell-escape. App chỉ lên mạng khi bạn bấm cài gói.

## Đóng góp

Mục tiêu ở [docs/PRD.md](docs/PRD.md), thiết kế ở [docs/SPEC.md](docs/SPEC.md), việc đang làm ở [docs/TASKS.md](docs/TASKS.md).

Giấy phép [MIT](LICENSE).
