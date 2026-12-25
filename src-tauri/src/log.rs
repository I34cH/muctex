use serde::Serialize;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub level: &'static str,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
}

#[derive(Default)]
pub struct Parsed {
    pub diagnostics: Vec<Diagnostic>,
    pub missing: Vec<String>,
}

/// Đọc log của TeX. Cần chạy TeX với -file-line-error và max_print_line lớn
/// để mỗi thông báo nằm trọn trên một dòng.
pub fn parse(log: &str) -> Parsed {
    let lines: Vec<&str> = log.lines().collect();
    let mut out = Parsed::default();
    let mut files: Vec<Option<String>> = Vec::new();
    let mut in_box = false;

    for (i, line) in lines.iter().enumerate() {
        if line.is_empty() {
            in_box = false;
            continue;
        }
        if in_box {
            continue;
        }
        if line.starts_with("Overfull ") || line.starts_with("Underfull ") {
            in_box = true;
            continue;
        }
        let error = match line.strip_prefix("! ") {
            Some(msg) => Some((None, None, msg)),
            None => file_line_error(line).map(|(f, n, m)| (Some(f), Some(n), m)),
        };
        if let Some((file, number, raw)) = error {
            let raw = raw.trim();
            if let Some(name) = missing_file(raw) {
                push_unique(&mut out.missing, name);
            }
            // "Fatal error" và "Emergency stop" chỉ là hậu quả của lỗi phía trên.
            let fatal = raw.starts_with("==>") || raw.starts_with("Emergency stop");
            if fatal && out.diagnostics.iter().any(|d| d.level == "error") {
                continue;
            }
            let context = lines[i + 1..].iter().take(12).find(|l| l.starts_with("l."));
            let number = number.or_else(|| context.and_then(|l| leading_number(&l[2..])));
            push_unique(
                &mut out.diagnostics,
                Diagnostic {
                    level: "error",
                    message: translate(raw, context.copied()),
                    file: file.map(clean).or_else(|| current(&files)),
                    line: number,
                },
            );
            continue;
        }
        if let Some((_, text)) = line.split_once("Warning: ")
            && (line.starts_with("LaTeX ") || line.starts_with("Package ") || line.starts_with("Class "))
        {
            let mut message = text.trim().to_string();
            // Dòng tiếp của cảnh báo bắt đầu bằng "(tên gói)" và nhiều dấu cách.
            for next in &lines[i + 1..] {
                match next.strip_prefix('(').and_then(|n| n.split_once(')')) {
                    Some((_, rest)) if rest.starts_with("  ") => {
                        message.push(' ');
                        message.push_str(rest.trim());
                    }
                    _ => break,
                }
            }
            let number = message
                .split_once("on input line ")
                .and_then(|(_, n)| leading_number(n));
            push_unique(
                &mut out.diagnostics,
                Diagnostic { level: "warning", message, file: current(&files), line: number },
            );
            continue;
        }
        track_files(line, &mut files);
    }
    out
}

fn push_unique<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn leading_number(s: &str) -> Option<u32> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s[..end].parse().ok()
}

fn clean(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}

/// "./cau-hoi/phan-1.tex:5: Undefined control sequence."
fn file_line_error(line: &str) -> Option<(&str, u32, &str)> {
    let mut from = 0;
    while let Some(pos) = line[from..].find(':') {
        let at = from + pos;
        let rest = &line[at + 1..];
        if let Some((number, message)) = rest.split_once(": ")
            && let Ok(number) = number.parse()
            && line[..at].contains('.')
        {
            return Some((&line[..at], number, message));
        }
        from = at + 1;
    }
    None
}

fn missing_file(msg: &str) -> Option<String> {
    if let Some((_, rest)) = msg.split_once("File `")
        && let Some((name, _)) = rest.split_once("' not found")
    {
        let ext = name.rsplit('.').next().unwrap_or_default();
        // Thiếu hình hay file .tex là lỗi của người dùng, không phải thiếu gói.
        return ["sty", "cls", "def", "fd", "ldf", "clo"]
            .contains(&ext)
            .then(|| name.to_string());
    }
    if msg.contains("Metric (TFM) file") {
        let name = msg.split_once('=')?.1.split_whitespace().next()?;
        return Some(format!("{name}.tfm"));
    }
    None
}

/// Lỗi trong file .blg của biber và bibtex.
pub fn bib_errors(blg: &str) -> Vec<String> {
    blg.lines()
        .filter_map(|l| match l.split_once("ERROR - ") {
            Some((_, message)) => Some(message),
            None => ["I couldn't open", "I was expecting", "I found no"].iter().any(|p| l.starts_with(p)).then_some(l),
        })
        .map(|m| format!("Tài liệu tham khảo: {}", m.trim()))
        .collect()
}

fn translate(raw: &str, context: Option<&str>) -> String {
    let quoted = |s: &str| {
        s.split_once('`')
            .and_then(|(_, r)| r.split_once('\''))
            .map(|(q, _)| q.to_string())
            .unwrap_or_default()
    };
    let vi = if raw.starts_with("Undefined control sequence") {
        // TeX cắt dòng ngữ cảnh ngay sau lệnh gây lỗi.
        match context.and_then(|c| c.rfind('\\').map(|p| c[p..].trim())) {
            Some(cmd) => format!("Lệnh {cmd} không tồn tại hoặc thiếu gói"),
            None => "Có lệnh không tồn tại hoặc thiếu gói".into(),
        }
    } else if raw.contains("File `") && raw.contains("' not found") {
        format!("Không tìm thấy file {}", quoted(raw))
    } else if raw.starts_with("Missing $ inserted") {
        "Thiếu dấu $: ký hiệu toán phải nằm trong công thức".into()
    } else if raw.starts_with("Missing } inserted") || raw.contains("File ended while scanning") {
        "Thiếu dấu } đóng ngoặc".into()
    } else if raw.starts_with("Missing { inserted") {
        "Thiếu dấu { mở ngoặc".into()
    } else if raw.starts_with("Extra }") || raw.starts_with("Too many }") {
        "Thừa dấu } hoặc thiếu dấu $".into()
    } else if raw.starts_with("Extra alignment tab") {
        "Dòng này của bảng có nhiều cột (&) hơn khai báo".into()
    } else if raw.starts_with("Misplaced alignment tab") {
        "Dấu & nằm ngoài bảng; muốn in dấu này hãy gõ \\&".into()
    } else if raw.starts_with("Double superscript") {
        "Hai số mũ liền nhau; hãy dùng ngoặc { }".into()
    } else if raw.starts_with("Double subscript") {
        "Hai chỉ số dưới liền nhau; hãy dùng ngoặc { }".into()
    } else if raw.contains("LaTeX Error: Environment ") && raw.contains(" undefined") {
        "Môi trường này không tồn tại hoặc thiếu gói".into()
    } else if raw.contains("LaTeX Error: \\begin{") && raw.contains(" ended by ") {
        "\\begin và \\end không khớp nhau".into()
    } else if raw.contains("Unicode character") || raw.contains("unavailable in encoding OT1") {
        "Tài liệu chưa hỗ trợ chữ này; nếu viết tiếng Việt, hãy thêm \\usepackage[utf8]{vietnam} ở đầu file".into()
    } else if raw.contains("requires either XeTeX") {
        "Tài liệu này cần XeLaTeX hoặc LuaLaTeX; hãy đổi bộ biên dịch ở thanh trên".into()
    } else if raw.to_lowercase().contains("shell escape") || raw.contains("-shell-escape") {
        "Gói này cần chạy chương trình ngoài (shell-escape), MucTeX tắt tính năng này để an toàn".into()
    } else if raw.contains("Metric (TFM) file") {
        "Thiếu font chữ".into()
    } else {
        return raw.to_string();
    };
    format!("{vi} ({raw})")
}

fn current(files: &[Option<String>]) -> Option<String> {
    files.iter().rev().flatten().next().cloned()
}

/// TeX ghi "(đường/dẫn" khi mở file và ")" khi đóng.
fn track_files(line: &str, files: &mut Vec<Option<String>>) {
    for (i, c) in line.char_indices() {
        if c == ')' {
            files.pop();
        } else if c == '(' {
            let rest = &line[i + 1..];
            let end = rest.find(['(', ')', ' ', '[']).unwrap_or(rest.len());
            let name = &rest[..end];
            files.push((name.contains('/') && name.contains('.')).then(|| clean(name)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_have_file_and_line() {
        let p = parse(
            "(./de.tex (./cau-hoi/phan-1.tex\n./cau-hoi/phan-1.tex:5: Undefined control sequence.\nl.5 Cho \\sai\n             x\n\n)\nD:/a b/de.tex:9: Missing $ inserted.\n",
        );
        let d = &p.diagnostics;
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].file.as_deref(), d[0].line), (Some("cau-hoi/phan-1.tex"), Some(5)));
        assert!(d[0].message.starts_with("Lệnh \\sai "), "{}", d[0].message);
        assert_eq!((d[1].file.as_deref(), d[1].line), (Some("D:/a b/de.tex"), Some(9)));
    }

    #[test]
    fn missing_package_but_not_missing_image() {
        let p = parse(
            "./de.tex:6: LaTeX Error: File `tkz-tab.sty' not found.\n./de.tex:6: Emergency stop.\n./de.tex:6:  ==> Fatal error occurred, no output PDF file produced!\n./de.tex:8: LaTeX Error: File `hinh/a.png' not found.\n! Font T5/cmr/m/n/10=vnr1000 at 10.0pt not loadable: Metric (TFM) file not found.\n",
        );
        assert_eq!(p.missing, ["tkz-tab.sty", "vnr1000.tfm"]);
        assert_eq!(p.diagnostics.len(), 3);
    }

    #[test]
    fn reads_bibliography_errors() {
        let blg = "[1] Config.pm:307> INFO - This is Biber\n[9] Utils.pm:410> ERROR - Cannot find 'ref.bib'!\nI couldn't open database file thieu.bib\n";
        assert_eq!(
            bib_errors(blg),
            ["Tài liệu tham khảo: Cannot find 'ref.bib'!", "Tài liệu tham khảo: I couldn't open database file thieu.bib"]
        );
    }

    #[test]
    fn warnings_follow_current_file() {
        let p = parse(
            "(./main.tex (c:/tl/article.cls (x) y) (./chuong/1.tex\nOverfull \\hbox (9pt too wide) in paragraph at lines 1--2\n[]\\T5/a)))) b\n\nLaTeX Warning: Reference `a' on page 1 undefined on input line 12.\n)\nPackage foo Warning: Mot\n(foo)                hai on input line 3.\n",
        );
        let d = &p.diagnostics;
        assert_eq!((d[0].file.as_deref(), d[0].line), (Some("chuong/1.tex"), Some(12)));
        assert_eq!(d[1].message, "Mot hai on input line 3.");
        assert_eq!((d[1].file.as_deref(), d[1].line), (Some("main.tex"), Some(3)));
    }
}
