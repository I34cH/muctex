use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Serialize)]
pub struct TexInfo {
    pub latexmk: Option<String>,
    pub tlmgr: Option<String>,
    pub version: Option<String>,
}

pub fn detect() -> TexInfo {
    let text = |p: Option<PathBuf>| p.map(|p| p.to_string_lossy().into_owned());
    let version = find("pdflatex")
        .and_then(|p| command(&p).arg("--version").output().ok())
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().next().map(str::to_string));
    TexInfo { latexmk: text(find("latexmk")), tlmgr: text(find("tlmgr")), version }
}

/// Tìm công cụ TeX trong PATH rồi tới các nơi cài quen thuộc: app mở trước khi cài TeX,
/// hoặc mở từ Finder trên macOS, sẽ không thấy PATH mới.
pub fn find(tool: &str) -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) { &[".exe", ".bat"] } else { &[""] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|d| d.is_absolute())
        .chain(known_dirs())
        .flat_map(|d| exts.iter().map(move |e| d.join(format!("{tool}{e}"))))
        .find(|p| p.is_file())
}

/// Công cụ TinyTeX không kèm sẵn. Tên gói trong TeX Live trùng tên công cụ.
pub const TOOLS: [&str; 2] = ["makeindex", "biber"];

fn known_dirs() -> Vec<PathBuf> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let mut dirs = Vec::new();
    let texlive = if cfg!(windows) {
        dirs.extend(env("APPDATA").map(|d| d.join("TinyTeX/bin/windows")));
        dirs.extend(env("LOCALAPPDATA").map(|d| d.join("Programs/MiKTeX/miktex/bin/x64")));
        dirs.extend(env("ProgramFiles").map(|d| d.join("MiKTeX/miktex/bin/x64")));
        "C:/texlive"
    } else {
        dirs.push("/Library/TeX/texbin".into());
        dirs.extend(env("HOME").map(|d| d.join("Library/TinyTeX/bin/universal-darwin")));
        dirs.extend(env("HOME").map(|d| d.join(".TinyTeX/bin/x86_64-linux")));
        "/usr/local/texlive"
    };
    let mut years: Vec<PathBuf> =
        std::fs::read_dir(texlive).into_iter().flatten().flatten().map(|e| e.path()).collect();
    years.sort();
    for year in years.into_iter().rev() {
        dirs.extend(["windows", "x86_64-linux", "universal-darwin"].map(|a| year.join("bin").join(a)));
    }
    dirs
}

pub fn command(tool: &Path) -> Command {
    let mut cmd = Command::new(tool);
    let old = std::env::var_os("PATH").unwrap_or_default();
    let dirs = tool.parent().map(Path::to_path_buf).into_iter().chain(std::env::split_paths(&old));
    if let Ok(path) = std::env::join_paths(dirs) {
        cmd.env("PATH", path);
    }
    // Không cho Windows ưu tiên chạy pdflatex.exe nằm sẵn trong project lạ.
    cmd.env("NoDefaultCurrentDirectoryInExePath", "1").stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

const OUTDATED: &str = "tlmgr itself needs to be updated";

fn tlmgr(args: &[&str]) -> Result<String, String> {
    let tool = find("tlmgr").ok_or(
        "Không tìm thấy tlmgr nên app không tự cài gói được. Nếu bạn dùng MiKTeX, hãy cài gói trong MiKTeX Console.",
    )?;
    let out = command(&tool).args(args).output().map_err(|e| format!("Không chạy được tlmgr: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    // tlmgr.bat trả về mã 0 cả khi dừng lại vì chính nó đã cũ.
    if text.contains(OUTDATED) {
        return Err(OUTDATED.into());
    }
    if out.status.success() {
        return Ok(text);
    }
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let tail = lines[lines.len().saturating_sub(4)..].join("\n");
    Err(format!("tlmgr báo lỗi:\n{tail}"))
}

pub fn install_missing(files: &[String]) -> Result<Vec<String>, String> {
    let mut packages = Vec::new();
    for file in files {
        // Tên file lấy từ log của project lạ, không được thành tham số dòng lệnh.
        let safe = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
        if file.is_empty() || file.starts_with('-') || !file.chars().all(safe) {
            return Err(format!("Tên file không hợp lệ: {file}"));
        }
        if TOOLS.contains(&file.as_str()) {
            packages.push(file.clone());
            continue;
        }
        let found = tlmgr(&["search", "--global", "--file", &format!("/{file}")])?;
        let package = package_for(&found, file)
            .ok_or_else(|| format!("Không có gói nào trong TeX Live chứa {file}"))?;
        if !packages.contains(&package) {
            packages.push(package);
        }
    }
    if packages.is_empty() {
        return Ok(packages);
    }
    let mut args = vec!["install"];
    args.extend(packages.iter().map(String::as_str));
    if let Err(e) = tlmgr(&args) {
        if e != OUTDATED {
            return Err(e);
        }
        tlmgr(&["update", "--self"])?;
        tlmgr(&args)?;
    }
    for file in files {
        if !visible(file) {
            return Err(format!("Đã chạy tlmgr nhưng TeX vẫn không thấy {file}. Hãy thử cài lại hoặc cập nhật TeX."));
        }
    }
    Ok(packages)
}

fn visible(file: &str) -> bool {
    if TOOLS.contains(&file) {
        return find(file).is_some();
    }
    find("kpsewhich")
        .and_then(|k| command(&k).arg(file).output().ok())
        .is_some_and(|o| o.status.success() && !o.stdout.is_empty())
}

/// Kết quả tlmgr: dòng "tên-gói:" rồi các dòng đường dẫn thụt vào.
fn package_for(output: &str, file: &str) -> Option<String> {
    let suffix = format!("/{file}");
    let mut package = None;
    let mut found: Vec<&str> = Vec::new();
    for line in output.lines() {
        if let Some(path) = line.strip_prefix(char::is_whitespace) {
            if let Some(p) = package.filter(|_| path.trim().ends_with(&suffix)) {
                found.push(p);
            }
        } else {
            package = line.strip_suffix(':').filter(|p| !p.contains(char::is_whitespace));
        }
    }
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    found.iter().find(|p| **p == stem).or(found.first()).map(|p| p.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_exact_file_and_same_name() {
        let out = "tlmgr: package repository https://x (not verified: gpg unavailable)\nbundle:\n\ttexmf-dist/tex/latex/bundle/tkz-tab.sty\ntkz-tab:\n\ttexmf-dist/tex/latex/tkz-tab/tkz-tab.sty\nother:\n\ttexmf-dist/doc/tkz-tab.sty.txt\n";
        assert_eq!(package_for(out, "tkz-tab.sty").as_deref(), Some("tkz-tab"));
        assert_eq!(package_for(out, "a.sty"), None);
    }

    #[test]
    fn rejects_option_like_names() {
        for bad in ["--self", "a b.sty", "a;b", ""] {
            assert!(install_missing(&[bad.to_string()]).is_err());
        }
    }
}
