//! Thao tác trên cả project: thông tin cho trang chủ, đổi tên, nhân bản, thùng rác, .zip.

use crate::project::{check_name, main_file, resolve};
use serde::Serialize;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

/// Chặn file .zip nhỏ nhưng bung ra đầy ổ đĩa.
const MAX_UNZIPPED: u64 = 2 << 30;
/// shortcut: thư mục trên 5000 file thì ngày sửa chỉ gần đúng, cần chính xác hơn thì tăng số này.
const MAX_SCAN: usize = 5000;

#[derive(Serialize)]
pub struct Info {
    pub root: String,
    pub name: String,
    pub exists: bool,
    /// Lần sửa gần nhất của file mới nhất, tính bằng mili giây từ 1970.
    pub modified: Option<u64>,
    pub main: Option<String>,
}

pub fn info(root: &str) -> Info {
    let path = Path::new(root);
    let exists = path.is_absolute() && path.is_dir();
    let modified = files(path, MAX_SCAN)
        .unwrap_or_default()
        .iter()
        .filter_map(|f| f.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok())
        .max()
        .map(|d| d.as_millis() as u64);
    Info { root: root.into(), name: name_of(path), exists, modified, main: main_file(path).filter(|_| exists) }
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Mọi file trong project, trừ .muctex, .git và symlink.
fn files(root: &Path, limit: usize) -> io::Result<Vec<PathBuf>> {
    let mut dirs = vec![root.to_path_buf()];
    let mut found = Vec::new();
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() && ![".muctex", ".git"].iter().any(|n| entry.file_name() == *n) {
                dirs.push(entry.path());
            } else if kind.is_file() {
                found.push(entry.path());
            }
            if found.len() + dirs.len() >= limit {
                return Ok(found);
            }
        }
    }
    Ok(found)
}

/// Đường dẫn còn trống: "bai", "bai-2", "bai-3"... Không dùng dấu cách vì TeX hay lỗi.
fn free_path(parent: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut path = parent.join(format!("{stem}{ext}"));
    let mut n = 2;
    while path.symlink_metadata().is_ok() {
        path = parent.join(format!("{stem}-{n}{ext}"));
        n += 1;
    }
    path
}

/// Từ chối ổ đĩa, thư mục người dùng và thư mục chứa nó: lỡ mở nhầm làm project thì cũng không bị dời hay xoá.
fn movable(root: &str) -> Result<(PathBuf, PathBuf), String> {
    let path = PathBuf::from(root);
    if !path.is_absolute() || !path.is_dir() {
        return Err(format!("Không còn thư mục {root}"));
    }
    let real = path.canonicalize().map_err(|e| e.to_string())?;
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .and_then(|h| Path::new(&h).canonicalize().ok());
    match path.parent() {
        Some(parent) if !home.is_some_and(|h| h.starts_with(&real)) => Ok((path.clone(), parent.into())),
        _ => Err(format!("{root} là thư mục hệ thống, không phải một project riêng")),
    }
}

pub fn rename(root: &str, name: &str) -> Result<String, String> {
    let name = name.trim();
    check_name(name)?;
    let (from, parent) = movable(root)?;
    let to = parent.join(name);
    if to.exists() && from.canonicalize().ok() != to.canonicalize().ok() {
        return Err(format!("{name} đã tồn tại trong thư mục này"));
    }
    fs::rename(&from, &to)
        .map_err(|e| format!("Không đổi tên được. Có file trong project đang mở ở app khác không? ({e})"))?;
    Ok(to.to_string_lossy().into_owned())
}

pub fn delete(root: &str) -> Result<(), String> {
    trash::delete(movable(root)?.0).map_err(|e| format!("Không xoá được {root}: {e}"))
}

pub fn duplicate(root: &str) -> Result<String, String> {
    let (from, parent) = movable(root)?;
    let to = free_path(&parent, &name_of(&from), "");
    copy_dir(&from, &to)?;
    // Giữ lựa chọn file chính, bỏ kết quả biên dịch.
    let saved = from.join(".muctex/project.json");
    if saved.is_file() {
        fs::create_dir(to.join(".muctex"))
            .and_then(|()| fs::copy(saved, to.join(".muctex/project.json")))
            .map_err(|e| e.to_string())?;
    }
    Ok(to.to_string_lossy().into_owned())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    let list = files(from, usize::MAX).map_err(|e| format!("Không đọc được {}: {e}", from.display()))?;
    let copy = || -> io::Result<()> {
        fs::create_dir(to)?;
        for file in &list {
            let dst = to.join(file.strip_prefix(from).unwrap());
            fs::create_dir_all(dst.parent().unwrap())?;
            fs::copy(file, dst)?;
        }
        Ok(())
    };
    copy().map_err(|e| {
        let _ = fs::remove_dir_all(to);
        format!("Không nhân bản được {}: {e}", from.display())
    })
}

/// Nhân bản một file hoặc thư mục trong project; trả về đường dẫn mới.
pub fn duplicate_entry(root: &Path, rel: &str) -> Result<String, String> {
    let from = resolve(root, rel)?;
    let parent = from.parent().unwrap();
    let name = name_of(&from);
    let to = if from.is_dir() {
        let to = free_path(parent, &name, "");
        copy_dir(&from, &to)?;
        to
    } else {
        let at = name.rfind('.').unwrap_or(name.len());
        let to = free_path(parent, &name[..at], &name[at..]);
        fs::copy(&from, &to).map_err(|e| format!("Không nhân bản được {rel}: {e}"))?;
        to
    };
    let dir = rel.rfind('/').map_or("", |i| &rel[..=i]);
    Ok(format!("{dir}{}", name_of(&to)))
}

pub fn export_zip(root: &str, dest: &str) -> Result<(), String> {
    let (root, dest) = (Path::new(root), Path::new(dest));
    let list = files(root, usize::MAX).map_err(|e| format!("Không đọc được {}: {e}", root.display()))?;
    // Ghi ra file tạm rồi đổi tên, để lỗi giữa chừng không làm hỏng file .zip cũ.
    let part = PathBuf::from(format!("{}.part", dest.display()));
    let write = || -> Result<(), Box<dyn std::error::Error>> {
        let mut zip = ZipWriter::new(fs::File::create(&part)?);
        for file in list.iter().filter(|f| *f != dest) {
            let rel = file.strip_prefix(root)?.to_string_lossy().replace('\\', "/");
            zip.start_file(rel, SimpleFileOptions::default())?;
            io::copy(&mut fs::File::open(file)?, &mut zip)?;
        }
        zip.finish()?.sync_all()?;
        fs::rename(&part, dest)?;
        Ok(())
    };
    write().map_err(|e| {
        let _ = fs::remove_file(&part);
        format!("Không ghi được {}: {e}", dest.display())
    })
}

/// Bung .zip (như file tải từ Overleaf) thành một project mới trong `parent`.
pub fn import_zip(src: &str, parent: &str) -> Result<String, String> {
    let name = Path::new(src).file_stem().unwrap_or_default().to_string_lossy().trim().to_string();
    check_name(&name)?;
    let file = fs::File::open(src).map_err(|e| format!("Không đọc được {src}: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("{name}.zip bị hỏng hoặc không phải file .zip ({e})"))?;
    let root = free_path(Path::new(parent), &name, "");
    fs::create_dir(&root).map_err(|e| format!("Không tạo được thư mục {name}: {e}"))?;
    unzip(&mut zip, &root).map_err(|e| {
        let _ = fs::remove_dir_all(&root);
        format!("Không nhập được {name}.zip: {e}")
    })?;
    Ok(root.to_string_lossy().into_owned())
}

fn unzip(zip: &mut ZipArchive<fs::File>, root: &Path) -> Result<(), String> {
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let path = entry.enclosed_name().ok_or("có đường dẫn trỏ ra ngoài thư mục")?;
        let rel = path.to_string_lossy().replace('\\', "/");
        if entry.is_file() && !["__MACOSX", ".muctex", ".git"].contains(&rel.split('/').next().unwrap()) {
            entries.push((i, rel));
        }
    }
    // Nén cả thư mục thì mọi file nằm dưới một thư mục chung: bỏ lớp đó đi.
    let top = entries.first().and_then(|(_, p)| p.split_once('/')).map(|(dir, _)| format!("{dir}/"));
    let top = top.filter(|t| entries.iter().all(|(_, p)| p.starts_with(t))).unwrap_or_default();
    if entries.is_empty() {
        return Err("không có file nào bên trong".into());
    }
    let mut left = MAX_UNZIPPED;
    for (i, rel) in entries {
        let path = resolve(root, &rel[top.len()..])?;
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        let mut out = fs::File::create_new(&path).map_err(|e| format!("{rel}: {e}"))?;
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?.take(left + 1);
        let size = io::copy(&mut entry, &mut out).map_err(|e| format!("{rel}: {e}"))?;
        left = left.checked_sub(size).ok_or("nội dung bung ra quá 2 GB")?;
    }
    Ok(())
}

/// Mở trình quản lý file và chọn sẵn mục này.
pub fn reveal(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Không còn {}", path.display()));
    }
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new("explorer.exe");
        // Tên file Windows không chứa được dấu ", nên không thoát ra khỏi tham số này được.
        cmd.raw_arg(format!("/select,\"{}\"", path.display().to_string().replace('/', "\\")));
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut cmd = Command::new("open");
        cmd.arg("-R").arg(path);
        cmd
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut cmd = {
        let mut cmd = Command::new("xdg-open");
        cmd.arg(if path.is_dir() { path } else { path.parent().unwrap_or(path) });
        cmd
    };
    cmd.spawn().map(drop).map_err(|e| format!("Không mở được trình quản lý file: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::tests::Temp;
    use std::io::Write;

    fn sample(t: &Temp) -> String {
        let root = t.0.join("Báo cáo");
        for (rel, text) in [("main.tex", "\\documentclass{article}"), ("hình/ảnh 1.png", "png"), (".latexmkrc", "$pdf_mode = 5;"), (".muctex/project.json", "{\"main\":\"main.tex\"}"), (".muctex/build/output.pdf", "pdf")] {
            fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            fs::write(root.join(rel), text).unwrap();
        }
        root.to_str().unwrap().into()
    }

    fn zip_with(path: &Path, entries: &[(&str, &str)]) {
        let mut zip = ZipWriter::new(fs::File::create(path).unwrap());
        for (name, text) in entries {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn info_reports_missing_and_modified() {
        let t = Temp::new("info");
        let i = info(&sample(&t));
        assert!(i.exists && i.modified.is_some());
        assert_eq!((i.name.as_str(), i.main.as_deref()), ("Báo cáo", Some("main.tex")));
        let gone = info(t.0.join("mất").to_str().unwrap());
        assert!(!gone.exists && gone.modified.is_none() && gone.main.is_none());
        assert!(!info("").exists);
    }

    #[test]
    fn rename_and_duplicate_never_overwrite() {
        let t = Temp::new("lib");
        let root = sample(&t);
        let copy = duplicate(&root).unwrap();
        assert!(copy.ends_with("Báo cáo-2"), "{copy}");
        let copy_path = Path::new(&copy);
        assert_eq!(fs::read_to_string(copy_path.join("hình/ảnh 1.png")).unwrap(), "png");
        assert!(copy_path.join(".muctex/project.json").is_file() && !copy_path.join(".muctex/build").exists());
        assert!(rename(&root, "Báo cáo-2").unwrap_err().contains("đã tồn tại"));
        for bad in ["", "..", "a/b", "x:y"] {
            assert!(rename(&root, bad).is_err(), "{bad:?}");
        }
        let new = rename(&root, "Luận văn").unwrap();
        assert!(Path::new(&new).join("main.tex").is_file() && !Path::new(&root).exists());
    }

    #[test]
    fn refuses_home_and_drive_root() {
        let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
        let above = Path::new(&home).parent().unwrap().to_str().unwrap().to_string();
        let drive = Path::new(&home).ancestors().last().unwrap().to_str().unwrap().to_string();
        for bad in [home, above, drive, "tương đối".into()] {
            assert!(movable(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn duplicate_entry_picks_free_name() {
        let t = Temp::new("dup");
        let root = PathBuf::from(sample(&t));
        assert_eq!(duplicate_entry(&root, "main.tex").unwrap(), "main-2.tex");
        assert_eq!(duplicate_entry(&root, "main.tex").unwrap(), "main-3.tex");
        assert_eq!(duplicate_entry(&root, "hình/ảnh 1.png").unwrap(), "hình/ảnh 1-2.png");
        assert_eq!(duplicate_entry(&root, "hình").unwrap(), "hình-2");
        assert!(root.join("hình-2/ảnh 1-2.png").is_file());
        assert!(duplicate_entry(&root, "../x").is_err());
    }

    #[test]
    fn zip_round_trip() {
        let t = Temp::new("zip");
        let root = sample(&t);
        // Lưu ngay trong project, lần hai không được nén cả file .zip cũ.
        let zip = Path::new(&root).join("Bài nộp.zip");
        export_zip(&root, zip.to_str().unwrap()).unwrap();
        export_zip(&root, zip.to_str().unwrap()).unwrap();
        let new = PathBuf::from(import_zip(zip.to_str().unwrap(), t.0.to_str().unwrap()).unwrap());
        assert_eq!(name_of(&new), "Bài nộp");
        assert_eq!(fs::read_to_string(new.join("hình/ảnh 1.png")).unwrap(), "png");
        assert!(new.join(".latexmkrc").is_file());
        assert!(!new.join(".muctex").exists() && !new.join("Bài nộp.zip").exists());
        assert!(import_zip(zip.to_str().unwrap(), t.0.to_str().unwrap()).unwrap().ends_with("Bài nộp-2"));
    }

    #[test]
    fn zip_strips_common_folder_and_blocks_escape() {
        let t = Temp::new("zip la");
        let parent = t.0.to_str().unwrap();
        let good = t.0.join("gói.zip");
        zip_with(&good, &[("bài/main.tex", "x"), ("bài/img/a.png", "y"), ("__MACOSX/bài/._main.tex", "z")]);
        let root = PathBuf::from(import_zip(good.to_str().unwrap(), parent).unwrap());
        assert!(root.join("main.tex").is_file() && root.join("img/a.png").is_file() && !root.join("__MACOSX").exists());
        for (i, name) in ["../thoat.tex", "a/../../thoat.tex", "a.tex:ads"].iter().enumerate() {
            let bad = t.0.join(format!("xau{i}.zip"));
            zip_with(&bad, &[("main.tex", "x"), (name, "x")]);
            assert!(import_zip(bad.to_str().unwrap(), parent).is_err(), "{name}");
            assert!(!t.0.join(format!("xau{i}")).exists(), "phải dọn thư mục dở");
        }
        assert!(!t.0.join("thoat.tex").exists());
        // Thư viện bỏ phần gốc của đường dẫn tuyệt đối; file phải nằm lại trong project.
        zip_with(&good, &[("main.tex", "x"), ("/muctex-thoat.tex", "x")]);
        let root = PathBuf::from(import_zip(good.to_str().unwrap(), parent).unwrap());
        assert!(root.join("muctex-thoat.tex").is_file());
        fs::write(&good, "không phải zip").unwrap();
        assert!(import_zip(good.to_str().unwrap(), parent).unwrap_err().contains("hỏng"));
    }
}
