use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

const MAX_HITS: usize = 500;

#[derive(Serialize, Debug, PartialEq)]
pub struct Project {
    pub root: String,
    pub name: String,
    pub main: Option<String>,
    pub engine: Option<String>,
}

#[derive(Serialize)]
pub struct Node {
    pub path: String,
    pub name: String,
    pub dir: bool,
    pub children: Vec<Node>,
}

#[derive(Serialize)]
pub struct Hit {
    pub path: String,
    pub line: usize,
    pub text: String,
}

pub fn open(path: &str) -> Result<(PathBuf, Project), String> {
    let root = PathBuf::from(path);
    if !root.is_absolute() || !root.is_dir() {
        return Err(format!("Không mở được thư mục {path}"));
    }
    let main = main_file(&root);
    let project = Project {
        root: path.to_string(),
        name: root
            .file_name()
            .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned()),
        engine: main.as_deref().and_then(|m| crate::compile::suggested_engine(&root, m)),
        main,
    };
    Ok((root, project))
}

pub fn create(parent: &str, name: &str, template: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    check_name(name)?;
    let files: &[(&str, &str)] = match template {
        "blank" => &[("main.tex", include_str!("../templates/blank/main.tex"))],
        "report" => &[
            ("main.tex", include_str!("../templates/report/main.tex")),
            (
                "chuong/mo-dau.tex",
                include_str!("../templates/report/chuong/mo-dau.tex"),
            ),
        ],
        "exam" => &[
            ("de.tex", include_str!("../templates/exam/de.tex")),
            ("mucde.sty", include_str!("../templates/exam/mucde.sty")),
            (
                "cau-hoi/phan-1.tex",
                include_str!("../templates/exam/cau-hoi/phan-1.tex"),
            ),
            (
                "cau-hoi/phan-2.tex",
                include_str!("../templates/exam/cau-hoi/phan-2.tex"),
            ),
        ],
        _ => return Err("Không có mẫu này".into()),
    };
    let root = Path::new(parent).join(name);
    // create_dir báo lỗi nếu đã tồn tại, nên không bao giờ ghi đè project cũ.
    fs::create_dir(&root).map_err(|e| format!("Không tạo được thư mục {name}: {e}"))?;
    for (rel, content) in files {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&path, content).map_err(|e| e.to_string())?;
    }
    Ok(root)
}

pub fn check_name(name: &str) -> Result<(), String> {
    let bad = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    if name.is_empty() || name.starts_with('.') || name.ends_with(['.', ' ']) || name.contains(bad) {
        return Err(format!("Tên không hợp lệ: {name:?}"));
    }
    Ok(())
}

/// Đổi đường dẫn từ giao diện thành đường dẫn thật, chắc chắn nằm trong project.
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let outside = || format!("Đường dẫn nằm ngoài project: {rel}");
    let path = Path::new(rel);
    // Dấu ':' trên Windows mở được luồng dữ liệu ẩn (NTFS).
    if rel.is_empty()
        || rel.contains(':')
        || !path.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(outside());
    }
    let full = root.join(path);
    let real_root = root.canonicalize().map_err(|e| e.to_string())?;
    // symlink_metadata để một symlink hỏng cũng bị kiểm tra, không bị coi là "chưa tồn tại".
    let existing = full
        .ancestors()
        .find(|p| p.symlink_metadata().is_ok())
        .ok_or_else(outside)?;
    if !existing.canonicalize().map_err(|_| outside())?.starts_with(real_root) {
        return Err(outside());
    }
    Ok(full)
}

pub fn tree(root: &Path) -> Result<Vec<Node>, String> {
    fn walk(dir: &Path, prefix: &str) -> std::io::Result<Vec<Node>> {
        let mut nodes = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{prefix}{name}");
            let dir = entry.file_type()?.is_dir();
            let children = if dir {
                // Một thư mục con không đọc được thì để trống, không làm hỏng cả cây.
                walk(&entry.path(), &format!("{path}/")).unwrap_or_default()
            } else {
                Vec::new()
            };
            nodes.push(Node { path, name, dir, children });
        }
        nodes.sort_by_cached_key(|n| (!n.dir, n.name.to_lowercase()));
        Ok(nodes)
    }
    walk(root, "").map_err(|e| format!("Không đọc được project: {e}"))
}

pub fn read(root: &Path, rel: &str) -> Result<String, String> {
    let bytes = read_bytes(root, rel)?;
    // Không đọc kiểu "lossy": lưu lại sẽ phá nội dung gốc.
    String::from_utf8(bytes).map_err(|_| format!("{rel} không phải văn bản UTF-8"))
}

pub fn read_bytes(root: &Path, rel: &str) -> Result<Vec<u8>, String> {
    fs::read(resolve(root, rel)?).map_err(|e| format!("Không đọc được {rel}: {e}"))
}

pub fn write(root: &Path, rel: &str, content: &str) -> Result<(), String> {
    let path = resolve(root, rel)?;
    write_atomic(&path, content).map_err(|e| format!("Không lưu được {rel}: {e}"))
}

fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.muctex-tmp"));
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn create_entry(root: &Path, rel: &str, dir: bool) -> Result<(), String> {
    let path = resolve(root, rel)?;
    check_name(rel.rsplit('/').next().unwrap_or_default())?;
    let result = if dir {
        fs::create_dir(&path)
    } else {
        fs::File::create_new(&path).map(drop)
    };
    result.map_err(|e| format!("Không tạo được {rel}: {e}"))
}

/// Chép một file ngoài vào thư mục `dir` của project ("" là gốc), không ghi đè.
pub fn import_file(root: &Path, src: &str, dir: &str) -> Result<(), String> {
    let src = Path::new(src);
    let name = src.file_name().unwrap_or_default().to_string_lossy();
    check_name(&name)?;
    let dst = resolve(root, &if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") })?;
    let mut from = fs::File::open(src).map_err(|e| format!("Không đọc được {name}: {e}"))?;
    let mut to = fs::File::create_new(&dst).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{name} đã tồn tại trong thư mục này"),
        _ => format!("Không thêm được {name}: {e}"),
    })?;
    std::io::copy(&mut from, &mut to).map(drop).map_err(|e| {
        let _ = fs::remove_file(&dst);
        format!("Không thêm được {name}: {e}")
    })
}

/// Ghi file mới từ nội dung kéo thả vào, không ghi đè.
pub fn write_new(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    check_name(rel.rsplit('/').next().unwrap_or_default())?;
    let path = resolve(root, rel)?;
    let mut file = fs::File::create_new(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{rel} đã tồn tại"),
        _ => format!("Không thêm được {rel}: {e}"),
    })?;
    file.write_all(bytes).map_err(|e| {
        let _ = fs::remove_file(&path);
        format!("Không thêm được {rel}: {e}")
    })
}

pub fn rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let (src, dst) = (resolve(root, from)?, resolve(root, to)?);
    check_name(to.rsplit('/').next().unwrap_or_default())?;
    // Cho phép chỉ đổi hoa thường: trên Windows đích khi đó chính là file nguồn.
    if dst.exists() && src.canonicalize().ok() != dst.canonicalize().ok() {
        return Err(format!("{to} đã tồn tại"));
    }
    let old_main = main_file(root);
    fs::rename(src, dst).map_err(|e| format!("Không đổi tên được {from}: {e}"))?;
    if let Some(main) = old_main {
        if main == from {
            save_main(root, to)?;
        } else if let Some(rest) = main.strip_prefix(&format!("{from}/")) {
            save_main(root, &format!("{to}/{rest}"))?;
        }
    }
    Ok(())
}

pub fn delete(root: &Path, rel: &str) -> Result<(), String> {
    trash::delete(resolve(root, rel)?).map_err(|e| format!("Không xoá được {rel}: {e}"))
}

pub fn main_file(root: &Path) -> Option<String> {
    let saved = fs::read_to_string(root.join(".muctex/project.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["main"].as_str().map(str::to_string))
        .filter(|m| resolve(root, m).is_ok_and(|p| p.is_file()));
    if saved.is_some() {
        return saved;
    }
    let mut found: Vec<String> = fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("tex")))
        .filter(|e| {
            fs::read(e.path()).is_ok_and(|b| {
                String::from_utf8_lossy(&b)
                    .lines()
                    .any(|l| l.trim_start_matches('\u{feff}').trim_start().starts_with("\\documentclass"))
            })
        })
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort_by_key(|n| (n != "main.tex", n.clone()));
    found.into_iter().next()
}

pub fn set_main(root: &Path, rel: &str) -> Result<(), String> {
    if !rel.to_lowercase().ends_with(".tex") || !resolve(root, rel)?.is_file() {
        return Err("File chính phải là một file .tex".into());
    }
    save_main(root, rel)
}

fn save_main(root: &Path, rel: &str) -> Result<(), String> {
    let path = resolve(root, ".muctex/project.json")?;
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|()| write_atomic(&path, &serde_json::json!({ "main": rel }).to_string()))
        .map_err(|e| format!("Không lưu được file chính: {e}"))
}

/// Trên Windows, TeX ghi tên file có dấu theo bảng mã cũ: "đề" thành "d?".
/// Tìm lại file thật trong project; không chắc chắn thì trả về None.
pub fn real_path(root: &Path, garbled: &str) -> Option<String> {
    fn collect(nodes: Vec<Node>, garbled: &str, found: &mut Vec<String>) {
        for node in nodes {
            collect(node.children, garbled, found);
            let same = |a: char, b: char| a == b || !b.is_ascii() && (a.is_ascii_alphanumeric() || "?\u{fffd}".contains(a));
            if !node.dir
                && node.path.chars().count() == garbled.chars().count()
                && garbled.chars().zip(node.path.chars()).all(|(a, b)| same(a, b))
            {
                found.push(node.path);
            }
        }
    }
    if resolve(root, garbled).is_ok_and(|p| p.is_file()) {
        return Some(garbled.to_string());
    }
    let mut found = Vec::new();
    collect(tree(root).ok()?, garbled, &mut found);
    (found.len() == 1).then(|| found.remove(0))
}

pub fn search(root: &Path, query: &str) -> Result<Vec<Hit>, String> {
    fn walk(root: &Path, nodes: &[Node], needle: &str, hits: &mut Vec<Hit>) {
        for node in nodes {
            walk(root, &node.children, needle, hits);
            let ext = node.name.rsplit('.').next().unwrap_or_default().to_lowercase();
            if node.dir || !["tex", "sty", "cls", "bib", "txt", "md"].contains(&ext.as_str()) {
                continue;
            }
            let Ok(text) = read(root, &node.path) else { continue };
            for (i, line) in text.lines().enumerate() {
                if hits.len() == MAX_HITS {
                    return;
                }
                if line.to_lowercase().contains(needle) {
                    hits.push(Hit {
                        path: node.path.clone(),
                        line: i + 1,
                        text: line.trim().chars().take(200).collect(),
                    });
                }
            }
        }
    }
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    if !needle.trim().is_empty() {
        walk(root, &tree(root)?, &needle, &mut hits);
    }
    Ok(hits)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Thư mục tạm có dấu cách và dấu tiếng Việt, tự xoá khi xong.
    pub struct Temp(pub PathBuf);
    impl Temp {
        pub fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("muctex {name} đề {}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Temp(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn resolve_blocks_escape() {
        let t = Temp::new("resolve");
        for bad in ["", "..", "../x", "a/../../x", "/etc/passwd", "C:\\x", "C:x", "a.tex:ads", "./a"] {
            assert!(resolve(&t.0, bad).is_err(), "{bad:?} phải bị chặn");
        }
        assert!(resolve(&t.0, "chưa có/a.tex").is_ok());
    }

    #[test]
    fn write_read_rename_keep_main() {
        let t = Temp::new("files");
        let r = &t.0;
        write(r, "phu.tex", "x").unwrap();
        write(r, "đề.tex", "  \\documentclass{article}\r\nTiếng Việt").unwrap();
        write(r, "a.tex", "% \\documentclass{article}").unwrap();
        assert_eq!(main_file(r).as_deref(), Some("đề.tex"));
        assert!(rename(r, "đề.tex", "phu.tex").is_err(), "không được ghi đè");
        create_entry(r, "bai", true).unwrap();
        rename(r, "đề.tex", "bai/de.tex").unwrap();
        rename(r, "bai", "Bai").unwrap();
        assert_eq!(main_file(r).as_deref(), Some("Bai/de.tex"));
        assert_eq!(read(r, "Bai/de.tex").unwrap(), "  \\documentclass{article}\r\nTiếng Việt");
        fs::write(r.join("ảnh.png"), [0x89, 0xff, 0]).unwrap();
        assert_eq!(read_bytes(r, "ảnh.png").unwrap(), [0x89, 0xff, 0]);
        assert!(read_bytes(r, "../ảnh.png").is_err());
        fs::remove_file(r.join("ảnh.png")).unwrap();
        assert!(create_entry(r, "phu.tex", false).is_err());
        assert_eq!(read(r, "phu.tex").unwrap(), "x");
        let names: Vec<_> = tree(r).unwrap().into_iter().map(|n| n.name).collect();
        assert_eq!(names, ["Bai", "a.tex", "phu.tex"]);
        let hits = search(r, "TIẾNG").unwrap();
        assert_eq!((hits[0].path.as_str(), hits[0].line), ("Bai/de.tex", 2));
    }

    #[test]
    fn import_copies_without_overwriting() {
        let (t, outside) = (Temp::new("import"), Temp::new("import ngoài"));
        let r = &t.0;
        let src = outside.0.join("ảnh 1.png");
        fs::write(&src, [1, 0, 255]).unwrap();
        let src = src.to_str().unwrap();
        create_entry(r, "hình", true).unwrap();
        import_file(r, src, "").unwrap();
        import_file(r, src, "hình").unwrap();
        assert_eq!(read_bytes(r, "hình/ảnh 1.png").unwrap(), [1, 0, 255]);
        fs::write(src, "khác").unwrap();
        assert!(import_file(r, src, "hình").unwrap_err().contains("đã tồn tại"));
        assert_eq!(read_bytes(r, "hình/ảnh 1.png").unwrap(), [1, 0, 255]);
        assert!(import_file(r, src, "..").is_err());
        write_new(r, "hình/kéo thả.png", &[0, 255]).unwrap();
        assert!(write_new(r, "hình/kéo thả.png", &[1]).unwrap_err().contains("đã tồn tại"));
        assert_eq!(read_bytes(r, "hình/kéo thả.png").unwrap(), [0, 255]);
        assert!(write_new(r, "../x.png", &[1]).is_err());
        assert!(import_file(r, outside.0.to_str().unwrap(), "hình").is_err(), "thư mục không phải file");
    }

    #[test]
    fn finds_main_file_with_bom() {
        let t = Temp::new("bom");
        write(&t.0, "bai.tex", "\u{feff}\\documentclass{article}").unwrap();
        assert_eq!(main_file(&t.0).as_deref(), Some("bai.tex"));
    }

    #[test]
    fn real_path_recovers_vietnamese_names() {
        let t = Temp::new("real");
        create_entry(&t.0, "chương", true).unwrap();
        for f in ["chương/đề.tex", "a.tex", "bộ.tex", "bổ.tex"] {
            write(&t.0, f, "").unwrap();
        }
        assert_eq!(real_path(&t.0, "a.tex").as_deref(), Some("a.tex"));
        assert_eq!(real_path(&t.0, "chuong/d?.tex").as_deref(), Some("chương/đề.tex"));
        assert_eq!(real_path(&t.0, "ch??ng/d?.tex").as_deref(), Some("chương/đề.tex"));
        assert_eq!(real_path(&t.0, "b?.tex"), None, "hai file cùng khớp thì không đoán");
        assert_eq!(real_path(&t.0, "../a.tex"), None);
    }

    #[test]
    fn create_never_overwrites() {
        let t = Temp::new("create");
        let parent = t.0.to_str().unwrap();
        for bad in ["", "..", "a/b", ".an", "x:y"] {
            assert!(create(parent, bad, "blank").is_err(), "{bad:?}");
        }
        create(parent, "Bài 1", "exam").unwrap();
        assert!(create(parent, "Bài 1", "exam").is_err());
    }
}
