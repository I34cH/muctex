# SPEC: MucTeX

## Hướng đã cân nhắc

| Hướng | Được | Mất | Kết luận |
|---|---|---|---|
| Tauri 2 (Rust) | Nhẹ, dùng WebView của hệ điều hành, Rust có sẵn | Rust khó đóng góp hơn Go | **Chọn** |
| Wails (Go) | Go dễ học, cũng dùng WebView hệ điều hành | Phải cài thêm Go, không nhẹ hơn rõ rệt | Bỏ |
| Web tự host như Overleaf CE | Cộng tác được | Cần server, trái mục tiêu cài là chạy | Bỏ |

Bộ TeX: dùng `latexmk` có sẵn trên máy. Không dùng Tectonic vì nó dựa trên XeTeX, tài liệu viết cho pdfLaTeX có thể ra khác.

## Thư mục

```
docs/                PRD, SPEC, TASKS
src/                 giao diện Svelte 5 + TypeScript
  lib/api.ts         nơi duy nhất gọi lệnh Rust
  lib/state.svelte.ts trạng thái dùng chung
  lib/components/    các thành phần giao diện
src-tauri/src/
  lib.rs             đăng ký lệnh Tauri, không chứa logic
  project.rs         file, đường dẫn an toàn, cây thư mục, tìm kiếm
  compile.rs         chạy latexmk, huỷ
  log.rs             đọc log TeX thành lỗi có file và dòng
  synctex.rs         đọc .synctex.gz, nhảy hai chiều
  tex.rs             dò TeX, tìm và cài gói thiếu
src-tauri/templates/ mẫu project
```

## Hợp đồng lệnh Rust ↔ giao diện

Mọi `path` là đường dẫn tương đối với project, dùng dấu `/`. Backend giữ `root` của project đang mở; giao diện không gửi `root`. Lệnh lỗi trả chuỗi tiếng Việt hiển thị được ngay.

```ts
type Project    = { root: string; name: string; main: string | null; engine: Engine | null }; // engine: gợi ý
type Node       = { path: string; name: string; dir: boolean; children: Node[] };
type ProjectInfo = { root: string; name: string; exists: boolean; modified: number | null; main: string | null };
type Diagnostic = { level: "error" | "warning"; message: string; file: string | null; line: number | null };
type CompileResult = { ok: boolean; cancelled: boolean; ms: number; hasPdf: boolean; stale: boolean; // stale: PDF đang có là của lần biên dịch trước
                       diagnostics: Diagnostic[]; missing: string[]; log: string };
type TexInfo    = { latexmk: string | null; tlmgr: string | null; version: string | null };
type Hit        = { path: string; line: number; text: string };
type PdfPos     = { page: number; x: number; y: number; w: number; h: number }; // điểm PDF, gốc trên trái
type SrcPos     = { path: string; line: number };
type Engine     = "pdflatex" | "latex" | "xelatex" | "lualatex";

open_project(path): Project                       // đường dẫn tuyệt đối
create_project(parent, name, template): Project   // template: "blank" | "report" | "exam"
close_project(): void
project_infos(roots): ProjectInfo[]               // thư mục đã mất thì exists = false
rename_project(root, name): string                // đổi tên thư mục, trả về đường dẫn mới
duplicate_project(root): string                   // bỏ .git và kết quả biên dịch
delete_project(root): void                        // vào thùng rác
export_zip(root, dest): void
import_zip(src, parent): string                   // đường dẫn project mới
reveal_project(root): void
list_tree(): Node[]
read_file(path): string
read_image(path): ArrayBuffer
write_file(path, content): void
create_entry(path, dir): void
write_new(thân: nội dung, header path): void      // file kéo thả vào, không ghi đè
duplicate_entry(path): string                     // đường dẫn mới, dạng a-2.tex
reveal_entry(path): void                          // mở Explorer và chọn sẵn
import_file(src, dir): void                       // chép file ngoài vào project, không ghi đè
rename_entry(from, to): void
delete_entry(path): void                          // vào thùng rác
set_main(path): void
search(query): Hit[]                              // tối đa 500 kết quả
detect_tex(): TexInfo
compile(engine): CompileResult
cancel_compile(): void
read_pdf(): ArrayBuffer
export_pdf(dest): void                            // đường dẫn tuyệt đối
install_missing(files): string[]                  // tên file .sty/.cls → tên gói đã cài
synctex_forward(path, line): PdfPos | null
synctex_inverse(page, x, y): SrcPos | null
```

## Quy tắc backend

- **Đường dẫn:** từ chối đường dẫn tuyệt đối, `..`, và symlink trỏ ra ngoài project.
- **Thao tác cả project:** từ chối ổ đĩa, thư mục người dùng và thư mục chứa nó. Không bao giờ ghi đè: trùng tên thì báo lỗi hoặc thêm `-2`.
- **Nhập .zip:** chặn đường dẫn ra ngoài, bỏ symlink và `.muctex`, giới hạn 2 GB sau khi bung, lỗi thì xoá thư mục dở. Bỏ lớp thư mục bọc ngoài nếu có.
- **Ghi file:** ghi ra file tạm cùng thư mục rồi đổi tên, để mất điện không làm hỏng file cũ.
- **Biên dịch:** `latexmk -norc -cd- -interaction=nonstopmode -file-line-error -synctex=1 -no-shell-escape`, chạy tại gốc project, kết quả vào `.muctex/build`. `-norc` là bắt buộc vì `.latexmkrc` là mã Perl, project lạ có thể chạy lệnh qua nó.
- Tạo sẵn trong thư mục build các thư mục con giống project, nếu không `\include{chuong/1}` sẽ lỗi.
- Mỗi lúc chỉ một lần biên dịch. Huỷ phải dừng cả tiến trình con.
- **Đường nhanh:** lần trước đã chạy đủ và thành công với cùng engine, cùng file chính thì gọi thẳng engine, bỏ qua latexmk. Lặp lại đến khi các file phụ (`.aux`, `.toc`...) không đổi. Trích dẫn, chỉ mục hay file `.bib` đổi thì quay về latexmk.
- **Engine:** dòng `% !TEX program = xelatex` trong 10 dòng đầu file chính thắng lựa chọn trên giao diện. `latex` đi qua dvips và ps2pdf nên cần Ghostscript.
- **Gợi ý engine** khi người dùng chưa chọn: dòng `!TEX`, rồi `$pdf_mode` trong `latexmkrc` (chỉ đọc chữ, không chạy), rồi các gói cần Unicode như `fontspec`.
- **Engine bị sập:** log không có dòng kết thúc nghĩa là tiến trình chết giữa chừng. Dọn file phụ rồi chạy lại, tối đa 6 lần. XeTeX trên Windows sập ngẫu nhiên, có lúc vài lần liền; chưa rõ nguyên nhân gốc.
- **Công cụ thiếu:** `makeindex` và `biber` được cài qua cùng luồng với gói thiếu.
- **File chính:** lưu ở `.muctex/project.json`. Chưa có thì chọn file `.tex` ở gốc có `\documentclass`, ưu tiên `main.tex`.
- **Cài gói:** chỉ chạy sau khi người dùng bấm đồng ý. Tên file phải khớp `[A-Za-z0-9._-]+` và không bắt đầu bằng `-`.
- Cây file ẩn các mục bắt đầu bằng dấu chấm.

## Giao diện

Theo ảnh tham khảo, bố cục ba cột kéo được:

- **Thanh trên:** ẩn/hiện cột trái, logo, Mới, Mở, Lưu; tên project ở giữa; trạng thái biên dịch, nút Biên dịch, Xuất PDF bên phải.
- **Cột trái:** các tab File, Mục lục, Tìm, Ký hiệu. File chính có nhãn "chính".
- **Giữa:** tab file, thanh công cụ (đậm, nghiêng, đề mục, công thức, phân số, danh sách, bảng, hình, nhảy tới PDF), CodeMirror. Dưới cùng là bảng lỗi gập được.
- **Phải:** PDF, cuộn liên tục, phóng to thu nhỏ, giữ vị trí cuộn sau khi biên dịch lại. Bấm đúp để nhảy về mã.

**Code / Visual:** nút chuyển trên thanh công cụ. Cả hai dùng chung một văn bản CodeMirror; Visual chỉ thêm lớp hiển thị (đề mục, đậm, nghiêng, danh sách, công thức qua KaTeX, hình, phần khai báo đầu file thu gọn). Con trỏ vào đâu thì chỗ đó hiện lại mã gốc. Không chuyển đổi qua lại định dạng khác nên không thể làm hỏng file.

Làm tốt hơn ảnh:

- Lỗi hiện bằng tiếng Việt kèm dòng gốc, bấm để nhảy tới.
- Thiếu gói thì hiện thanh "Thiếu tkz-tab. Cài đặt?" ngay trên PDF.
- Biên dịch lỗi vẫn giữ PDF lần trước, có nhãn báo đây là bản cũ.
- Có chế độ tối theo hệ điều hành.

Quy tắc: tự lưu sau 1 giây ngừng gõ và trước khi biên dịch; Ctrl+S lưu và biên dịch; không đóng app khi còn nội dung chưa ghi được. Mọi nút có nhãn cho trình đọc màn hình, dùng được bằng bàn phím. Màu nhấn đỏ đô `#7f1d1d`.

## Kiểm thử

- Rust: kiểm thử đơn vị cho đường dẫn an toàn, đọc log, SyncTeX, tìm file chính.
- Một kiểm thử biên dịch thật với mẫu `blank`, bỏ qua khi máy không có TeX.
- Giao diện: `svelte-check` không lỗi, chạy thử app thật với mẫu đề kiểm tra.
