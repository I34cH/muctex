use crate::log::{self, Diagnostic};
use crate::{project, tex};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

pub const PDF: &str = ".muctex/build/output.pdf";
pub const SYNCTEX: &str = ".muctex/build/output.synctex.gz";
const BUILD: &str = ".muctex/build";
const MAX_LOG: usize = 200_000;
// Trên máy thật đã gặp 3 lần sập trong nửa phút rồi mới qua.
const TRIES: usize = 6;

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CompileResult {
    pub ok: bool,
    pub cancelled: bool,
    pub ms: u64,
    pub has_pdf: bool,
    pub stale: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub missing: Vec<String>,
    pub log: String,
}

#[derive(Default)]
struct Job {
    running: bool,
    cancelled: bool,
    pid: Option<u32>,
}

#[derive(Default)]
pub struct Runner(Mutex<Job>);

struct Running<'a>(&'a Runner);
impl Drop for Running<'_> {
    fn drop(&mut self) {
        *self.0.lock() = Job::default();
    }
}

impl Runner {
    fn lock(&self) -> MutexGuard<'_, Job> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn start(&self) -> Result<Running<'_>, String> {
        let mut job = self.lock();
        if job.running {
            return Err("Đang biên dịch, hãy đợi hoặc bấm Huỷ".into());
        }
        job.running = true;
        Ok(Running(self))
    }

    /// Chạy một tiến trình; trả về (thành công, đầu ra). None nghĩa là đã bị huỷ.
    fn run(&self, mut cmd: Command) -> Result<Option<(bool, String)>, String> {
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        let child = {
            // Giữ khoá trong lúc tạo tiến trình để lệnh huỷ không lọt vào khoảng giữa.
            let mut job = self.lock();
            if job.cancelled {
                return Ok(None);
            }
            let child = cmd
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("Không chạy được TeX: {e}"))?;
            job.pid = Some(child.id());
            child
        };
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        let mut job = self.lock();
        job.pid = None;
        if job.cancelled {
            return Ok(None);
        }
        let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
        Ok(Some((out.status.success(), text)))
    }

    pub fn cancel(&self) {
        let mut job = self.lock();
        if !job.running {
            return;
        }
        job.cancelled = true;
        let Some(pid) = job.pid else { return };
        // latexmk gọi pdflatex, phải dừng cả cây tiến trình.
        let mut kill = if cfg!(windows) {
            let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
            let mut c = tex::command(&Path::new(&system).join("System32/taskkill.exe"));
            c.args(["/T", "/F", "/PID", &pid.to_string()]);
            c
        } else {
            let mut c = Command::new("/bin/kill");
            c.args(["-KILL", "--", &format!("-{pid}")]);
            c
        };
        let _ = kill.output();
    }
}

pub fn compile(runner: &Runner, root: &Path, engine: &str) -> Result<CompileResult, String> {
    let main = project::main_file(root).ok_or("Chưa có file chính. Hãy chọn một file .tex làm file chính.")?;
    if main.contains(|c: char| c.is_control() || "\"$%\\~`&|;<>^!#{}".contains(c)) {
        return Err(format!("Tên file chính có ký tự LaTeX không đọc được: {main}"));
    }
    let engine = magic_engine(root, &main).unwrap_or_else(|| engine.to_string());
    let mode = match engine.as_str() {
        "pdflatex" => "-pdf",
        "xelatex" => "-pdfxe",
        "lualatex" => "-pdflua",
        "latex" => "-pdfps",
        _ => return Err(format!("Không hỗ trợ bộ biên dịch {engine}")),
    };
    let latexmk = tex::find("latexmk").ok_or("Không tìm thấy TeX. Hãy cài TinyTeX hoặc TeX Live rồi thử lại.")?;
    reject_planted_tools(root)?;

    let _running = runner.start()?;
    let started = Instant::now();
    let build = project::resolve(root, BUILD)?;
    fs::create_dir_all(&build).map_err(|e| format!("Không tạo được thư mục build: {e}"))?;
    mirror_dirs(&project::tree(root)?, &build);
    let input = tex_input(root, &main)?;
    let pdf = root.join(PDF);
    let modified = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    let old_pdf = modified(&pdf);
    let marker = build.join("last-full-run");
    let stamp = format!("{engine}\n{main}");

    // XeTeX trên Windows thỉnh thoảng tự sập (0xc0000005) dù tài liệu đúng; chạy lại là qua.
    let mut outcome = None;
    let mut log = None;
    let mut crashed = false;
    for _ in 0..TRIES {
        outcome = run_once(runner, root, &build, &latexmk, &engine, mode, &input, &marker, &stamp)?;
        log = fs::read(build.join("output.log")).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
        crashed = matches!(outcome, Some((false, _))) && log.as_deref().is_some_and(|l| !finished(l));
        if !crashed {
            break;
        }
        // File phụ ghi dở sẽ làm lượt sau báo lỗi sai.
        remove_aux(&build);
    }

    let ms = started.elapsed().as_millis() as u64;
    let has_pdf = pdf.is_file();
    let Some((mut ok, output)) = outcome else {
        let _ = fs::remove_file(&marker);
        return Ok(CompileResult { cancelled: true, ms, has_pdf, stale: has_pdf, ..Default::default() });
    };
    let log = log.unwrap_or_else(|| output.clone());
    let mut parsed = log::parse(&log);
    let error = |message: String| Diagnostic { level: "error", message, file: None, line: None };
    let empty = log.contains("No pages of output");
    if crashed {
        parsed.diagnostics.push(error(format!(
            "{engine} bị sập giữa chừng {TRIES} lần liên tiếp. Đây là lỗi của bộ TeX trên máy, không phải của tài liệu. Hãy thử bộ biên dịch khác hoặc cập nhật TeX."
        )));
    } else if empty {
        ok = false;
        parsed.diagnostics.push(error(
            "Tài liệu chưa có nội dung để in. Hãy viết gì đó giữa \\begin{document} và \\end{document}.".into(),
        ));
    }
    if !ok {
        for tool in tex::TOOLS {
            if output.contains(&format!("Running '{tool} ")) && tex::find(tool).is_none() {
                parsed.diagnostics.push(error(format!("Máy chưa có công cụ {tool} mà tài liệu này cần")));
                parsed.missing.push(tool.to_string());
            }
        }
    }
    if output.contains("Running 'bib") {
        let blg = fs::read(build.join("output.blg")).unwrap_or_default();
        let level = if ok { "warning" } else { "error" };
        for message in log::bib_errors(&String::from_utf8_lossy(&blg)) {
            parsed.diagnostics.push(Diagnostic { level, ..error(message) });
        }
    }
    if !ok {
        let _ = fs::remove_file(&marker);
        // File phụ hỏng (thường do lần chạy trước bị ngắt) sẽ gây lỗi mãi nếu không dọn.
        if parsed.diagnostics.iter().any(|d| {
            d.level == "error" && d.file.as_deref().is_some_and(|f| f.contains(BUILD))
        }) {
            remove_aux(&build);
        }
        if !parsed.diagnostics.iter().any(|d| d.level == "error") {
            parsed.diagnostics.push(error(format!("Biên dịch không thành công:\n{}", summary(&output))));
        }
    }
    for d in &mut parsed.diagnostics {
        // Lỗi nằm trong file của bộ TeX thì không có chỗ để nhảy tới.
        d.file = d
            .file
            .take()
            .filter(|f| !f.starts_with(".muctex/"))
            .and_then(|f| project::real_path(root, &f));
        if d.file.is_none() {
            d.line = None;
        }
    }
    parsed.diagnostics.sort_by_key(|d| d.level != "error");
    let mut cut = log.len().saturating_sub(MAX_LOG);
    while !log.is_char_boundary(cut) {
        cut += 1;
    }
    Ok(CompileResult {
        ok,
        cancelled: false,
        ms,
        has_pdf,
        stale: has_pdf && modified(&pdf) == old_pdf,
        diagnostics: parsed.diagnostics,
        missing: parsed.missing,
        log: log[cut..].to_string(),
    })
}

/// latexmk trên Windows không nhận tên file có dấu, nên đi qua một file tên không dấu.
fn tex_input(root: &Path, main: &str) -> Result<String, String> {
    if main.is_ascii() {
        return Ok(format!("./{main}"));
    }
    let wrapper = ".muctex/main.tex";
    fs::write(project::resolve(root, wrapper)?, format!("\\input{{{main}}}\n")).map_err(|e| e.to_string())?;
    Ok(format!("./{wrapper}"))
}

/// Một lượt biên dịch: đường nhanh nếu được, không thì latexmk chạy đủ.
#[allow(clippy::too_many_arguments)]
fn run_once(
    runner: &Runner,
    root: &Path,
    build: &Path,
    latexmk: &Path,
    engine: &str,
    mode: &str,
    input: &str,
    marker: &Path,
    stamp: &str,
) -> Result<Option<(bool, String)>, String> {
    if fs::read_to_string(marker).is_ok_and(|m| m == stamp) && !bib_changed(root, build) {
        let outcome = direct(runner, root, build, latexmk, engine, input)?;
        if outcome.is_some() {
            return Ok(outcome);
        }
    }
    let _ = fs::remove_file(marker);
    let _ = fs::remove_file(build.join("output.log"));
    let mut cmd = tex_command(latexmk, root);
    cmd.args([
        // .latexmkrc là mã Perl: project lạ có thể chạy lệnh qua nó.
        "-norc", "-cd-", "-g", mode, "-jobname=output",
        &format!("-outdir={BUILD}"),
    ])
    .args(TEX_FLAGS)
    .arg(input);
    let outcome = runner.run(cmd)?;
    if matches!(outcome, Some((true, _))) {
        let _ = fs::write(marker, stamp);
    }
    Ok(outcome)
}

/// TeX luôn ghi một trong các dòng này trước khi thoát, kể cả khi tài liệu có lỗi.
fn finished(log: &str) -> bool {
    ["Output written on ", "No pages of output", "==> Fatal error occurred"].iter().any(|s| log.contains(s))
}

fn remove_aux(build: &Path) {
    for path in aux_files(build).into_keys() {
        let _ = fs::remove_file(path);
    }
}

/// Phần tóm tắt lỗi của latexmk, bỏ lời khuyên chung và dòng lệnh dài phía sau.
fn summary(output: &str) -> String {
    if let Some((_, rest)) = output.rsplit_once("Collected error summary") {
        let lines = rest.lines().skip(1).take_while(|l| !l.trim().is_empty());
        return lines.map(str::trim).collect::<Vec<_>>().join("\n");
    }
    let lines: Vec<&str> = output.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(6)..].join("\n")
}

/// Engine nên dùng khi người dùng chưa chọn: dòng !TEX, rồi latexmkrc, rồi các gói cần Unicode.
pub fn suggested_engine(root: &Path, main: &str) -> Option<String> {
    magic_engine(root, main).or_else(|| rc_engine(root)).or_else(|| {
        let text = project::read(root, main).ok()?;
        let preamble = text.split("\\begin{document}").next()?;
        let uses = |names: &[&str]| {
            preamble
                .lines()
                .map(|l| l.split('%').next().unwrap_or_default())
                .filter(|l| l.contains("\\usepackage"))
                .any(|l| l.split(|c: char| !c.is_alphanumeric() && c != '-').any(|w| names.contains(&w)))
        };
        if uses(&["luacode", "luatexja"]) {
            Some("lualatex".into())
        } else if uses(&["fontspec", "polyglossia", "unicode-math", "xeCJK"]) {
            Some("xelatex".into())
        } else {
            None
        }
    })
}

/// Chỉ đọc số của $pdf_mode trong latexmkrc như một đoạn chữ, không bao giờ chạy file này.
fn rc_engine(root: &Path) -> Option<String> {
    let text = ["latexmkrc", ".latexmkrc"].iter().find_map(|f| project::read(root, f).ok())?;
    let mode = text.lines().rev().find_map(|l| {
        let value = l.trim().strip_prefix("$pdf_mode")?.trim_start().strip_prefix('=')?;
        value.trim_start().chars().next()
    })?;
    let engine = match mode {
        '1' => "pdflatex",
        '2' | '3' => "latex",
        '4' => "lualatex",
        '5' => "xelatex",
        _ => return None,
    };
    Some(engine.into())
}

const TEX_FLAGS: [&str; 4] =
    ["-interaction=nonstopmode", "-file-line-error", "-synctex=1", "-no-shell-escape"];

fn tex_command(tool: &Path, root: &Path) -> Command {
    let mut cmd = tex::command(tool);
    cmd.current_dir(root)
        // Không để TeX ngắt dòng log ở cột 79, nếu không sẽ đọc sai tên file và số dòng.
        .env("max_print_line", "10000")
        .env("error_line", "254")
        .env("half_error_line", "238")
        .env("openout_any", "p")
        .env("command_line_encoding", "utf-8");
    cmd
}

/// Đường nhanh: tài liệu đã ổn định thì gọi thẳng engine, bỏ qua latexmk.
/// Trả về None khi cần latexmk chạy đủ (trích dẫn, chỉ mục đổi, hoặc bị huỷ).
fn direct(
    runner: &Runner,
    root: &Path,
    build: &Path,
    latexmk: &Path,
    engine: &str,
    input: &str,
) -> Result<Option<(bool, String)>, String> {
    let name = if cfg!(windows) { format!("{engine}.exe") } else { engine.to_string() };
    let tool = latexmk.with_file_name(name);
    // "latex" còn cần dvips và ps2pdf nên luôn đi qua latexmk.
    if engine == "latex" || !tool.is_file() {
        return Ok(None);
    }
    let mut before = aux_files(build);
    for _ in 0..3 {
        let mut cmd = tex_command(&tool, root);
        cmd.args(TEX_FLAGS)
            .args(["-jobname=output", &format!("-output-directory={BUILD}")])
            .arg(input);
        let Some(result) = runner.run(cmd)? else { return Ok(None) };
        if !result.0 {
            return Ok(Some(result));
        }
        let after = aux_files(build);
        if after == before {
            return Ok(Some(result));
        }
        let needs_tools = |files: &BTreeMap<PathBuf, Vec<u8>>| -> Vec<Vec<u8>> {
            files
                .iter()
                .flat_map(|(path, bytes)| {
                    let tool_input = path.extension().is_some_and(|e| e != "aux");
                    bytes
                        .split(|b| *b == b'\n')
                        .filter(move |l| {
                            [&b"\\citation"[..], b"\\bibdata", b"\\bibstyle", b"\\abx@aux@cite"]
                                .iter()
                                .any(|p| l.starts_with(p))
                                || tool_input && l.starts_with(b"\\indexentry")
                                || tool_input && l.starts_with(b"\\glossaryentry")
                        })
                        .map(<[u8]>::to_vec)
                })
                .collect()
        };
        if needs_tools(&before) != needs_tools(&after) {
            return Ok(None);
        }
        before = after;
    }
    Ok(None)
}

/// Các file TeX ghi ra rồi đọc lại ở lượt sau. Chúng không đổi nghĩa là tài liệu đã ổn định.
fn aux_files(build: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    const EXTS: [&str; 12] =
        ["aux", "toc", "lof", "lot", "out", "nav", "snm", "bcf", "idx", "glo", "acn", "thm"];
    let mut files = BTreeMap::new();
    let mut dirs = vec![build.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| EXTS.iter().any(|x| e == *x))
                && let Ok(bytes) = fs::read(&path)
            {
                files.insert(path, bytes);
            }
        }
    }
    files
}

fn bib_changed(root: &Path, build: &Path) -> bool {
    fn any_newer(nodes: &[project::Node], root: &Path, than: std::time::SystemTime) -> bool {
        nodes.iter().any(|n| {
            any_newer(&n.children, root, than)
                || !n.dir
                    && [".bib", ".bst", ".ist"].iter().any(|e| n.name.to_lowercase().ends_with(e))
                    && root.join(&n.path).metadata().and_then(|m| m.modified()).is_ok_and(|t| t > than)
        })
    }
    let Ok(last) = build.join("last-full-run").metadata().and_then(|m| m.modified()) else {
        return true;
    };
    project::tree(root).is_ok_and(|t| any_newer(&t, root, last))
}

/// \include{chuong/1} ghi chuong/1.aux vào thư mục build, thư mục đó phải có sẵn.
fn mirror_dirs(nodes: &[project::Node], build: &Path) {
    for node in nodes.iter().filter(|n| n.dir) {
        let _ = fs::create_dir_all(build.join(&node.path));
        mirror_dirs(&node.children, build);
    }
}

/// Dòng "% !TEX program = xelatex" ở đầu file chính thắng lựa chọn trên giao diện.
fn magic_engine(root: &Path, main: &str) -> Option<String> {
    let text = project::read(root, main).ok()?;
    text.lines().take(10).find_map(|line| {
        let rest = line.trim().strip_prefix('%')?.trim_start().to_lowercase();
        let (key, value) = rest.strip_prefix("!tex")?.split_once('=')?;
        matches!(key.trim(), "program" | "ts-program").then(|| value.trim().to_string())
    })
}

/// Trên Windows, chương trình cùng tên nằm trong thư mục hiện tại có thể bị chạy nhầm.
fn reject_planted_tools(root: &Path) -> Result<(), String> {
    const TOOLS: [&str; 14] = [
        "latexmk", "perl", "latex", "pdflatex", "xelatex", "lualatex", "bibtex", "biber", "makeindex",
        "kpsewhich", "xdvipdfmx", "dvips", "ps2pdf", "cmd",
    ];
    for entry in fs::read_dir(root).map_err(|e| e.to_string())?.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if let Some((stem, ext)) = name.rsplit_once('.')
            && ["exe", "bat", "cmd", "com"].contains(&ext)
            && TOOLS.contains(&stem)
        {
            return Err(format!(
                "Project chứa file chạy {name} trùng tên công cụ TeX. Hãy xoá file này nếu bạn không rõ nguồn gốc."
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::tests::Temp;
    use crate::synctex;

    fn has_tex() -> bool {
        let found = tex::find("latexmk").is_some();
        if !found {
            eprintln!("BỎ QUA: máy không có TeX");
        }
        found
    }

    fn new_project(t: &Temp, template: &str) -> PathBuf {
        project::create(t.0.to_str().unwrap(), "Bài thử", template).unwrap()
    }

    #[test]
    fn blank_errors_fast_path_and_synctex() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("compile");
        let root = new_project(&t, "blank");
        let runner = Runner::default();
        let full = compile(&runner, &root, "pdflatex").unwrap();
        assert!(full.ok && full.has_pdf && !full.stale, "{full:?}");
        let text = project::read(&root, "main.tex").unwrap();

        let fast = compile(&runner, &root, "pdflatex").unwrap();
        assert!(fast.ok && !fast.stale, "{fast:?}");
        eprintln!("blank: đủ {} ms, nhanh {} ms", full.ms, fast.ms);

        let line = 1 + text.lines().position(|l| l.contains("Xin chào")).unwrap() as u32;
        let s = synctex::load(&root.join(SYNCTEX), &root).unwrap();
        let p = s.forward("main.tex", line).unwrap();
        assert_eq!(p.page, 1);
        let back = s.inverse(1, p.x + 5.0, p.y + p.h / 2.0).unwrap();
        assert_eq!((back.path.as_str(), back.line), ("main.tex", line));

        project::write(&root, "main.tex", &text.replace("Xin chào", "\\lenhsai Xin chào")).unwrap();
        let bad = compile(&runner, &root, "pdflatex").unwrap();
        assert!(!bad.ok);
        let d = &bad.diagnostics[0];
        assert_eq!((d.file.as_deref(), d.line), (Some("main.tex"), Some(line)), "{d:?}");
        assert!(d.message.contains("\\lenhsai"));

        project::write(&root, "main.tex", &text).unwrap();
        assert!(compile(&runner, &root, "pdflatex").unwrap().ok);
    }

    #[test]
    fn vietnamese_file_names_work_both_ways() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("dấu");
        let root = new_project(&t, "blank");
        project::create_entry(&root, "chương", true).unwrap();
        project::write(&root, "chương/mở đầu.tex", "\n\nNội dung chương.\n\n\\lenhsai\n").unwrap();
        let text = project::read(&root, "main.tex").unwrap();
        project::write(&root, "main.tex", &text.replace("Xin chào!", "\\input{chương/mở đầu}")).unwrap();
        project::rename(&root, "main.tex", "đề thi.tex").unwrap();
        let r = compile(&Runner::default(), &root, "pdflatex").unwrap();
        let d = &r.diagnostics[0];
        assert_eq!((d.file.as_deref(), d.line), (Some("chương/mở đầu.tex"), Some(5)), "{r:?}");
        let s = synctex::load(&root.join(SYNCTEX), &root).unwrap();
        let p = s.forward("chương/mở đầu.tex", 3).unwrap();
        let back = s.inverse(p.page, p.x + 20.0, p.y + p.h / 2.0).unwrap();
        assert_eq!((back.path.as_str(), back.line), ("chương/mở đầu.tex", 3));
    }

    #[test]
    fn other_engines() {
        if !has_tex() {
            return;
        }
        std::thread::scope(|s| {
            for engine in ["xelatex", "lualatex", "latex"] {
                s.spawn(move || {
                    let t = Temp::new(engine);
                    let doc = "\\documentclass{article}\n\\begin{document}\nHello world.\n\\end{document}\n";
                    project::write(&t.0, "main.tex", doc).unwrap();
                    let runner = Runner::default();
                    let r = compile(&runner, &t.0, engine).unwrap();
                    eprintln!("{engine}: ok={} {} ms {:?}", r.ok, r.ms, r.diagnostics);
                    if !r.ok {
                        assert_eq!(engine, "latex", "chỉ latex được phép thiếu Ghostscript");
                        return;
                    }
                    let p = synctex::load(&t.0.join(SYNCTEX), &t.0).unwrap().forward("main.tex", 3).unwrap();
                    assert!(p.x > 50.0 && p.x < 250.0 && p.y > 50.0 && p.y < 200.0, "{engine}: {p:?}");
                    let fast = compile(&runner, &t.0, engine).unwrap();
                    assert!(fast.ok, "{fast:?}");
                    eprintln!("{engine}: lần hai {} ms", fast.ms);
                });
            }
        });
    }

    /// Cài gói thật vào TeX đứng đầu PATH: chỉ chạy với một bản sao của TinyTeX.
    #[test]
    #[ignore]
    fn installs_missing_then_exam_compiles() {
        let t = Temp::new("install");
        let root = new_project(&t, "exam");
        let runner = Runner::default();
        for _ in 0..20 {
            let r = compile(&runner, &root, "pdflatex").unwrap();
            eprintln!("ok={} thiếu={:?} {} ms", r.ok, r.missing, r.ms);
            if r.ok {
                fs::copy(root.join(PDF), std::env::temp_dir().join("muctex-exam.pdf")).unwrap();
                return;
            }
            assert!(!r.missing.is_empty(), "{:?}", r.diagnostics);
            eprintln!("cài {:?}", tex::install_missing(&r.missing).unwrap());
        }
        panic!("vẫn thiếu gói sau 20 lượt");
    }

    /// Biên dịch một project có thật: MUCTEX_PROJECT=<thư mục> MUCTEX_ENGINES=lualatex,xelatex,xelatex
    #[test]
    #[ignore]
    fn real_project() {
        let root = PathBuf::from(std::env::var("MUCTEX_PROJECT").unwrap());
        let runner = Runner::default();
        for engine in std::env::var("MUCTEX_ENGINES").unwrap().split(',') {
            let r = compile(&runner, &root, engine).unwrap();
            eprintln!("{engine}: ok={} stale={} {} ms thiếu={:?}", r.ok, r.stale, r.ms, r.missing);
            for d in r.diagnostics.iter().filter(|d| d.level == "error") {
                eprintln!("  {d:?}");
            }
            assert!(r.ok, "{engine} hỏng");
        }
    }

    #[test]
    fn report_fast_path_updates_references() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("report");
        let root = new_project(&t, "report");
        let runner = Runner::default();
        let full = compile(&runner, &root, "pdflatex").unwrap();
        assert!(full.ok, "{:?}", full.diagnostics);
        let chapter = project::read(&root, "chuong/mo-dau.tex").unwrap();
        project::write(
            &root,
            "chuong/mo-dau.tex",
            &format!("{chapter}\n\\section{{Mục mới}}\\label{{moi}}\nXem mục \\ref{{moi}}.\n"),
        )
        .unwrap();
        let fast = compile(&runner, &root, "pdflatex").unwrap();
        assert!(fast.ok, "{:?}", fast.diagnostics);
        assert!(!fast.log.contains("undefined"), "tham chiếu phải được giải xong");
        let toc = fs::read_to_string(root.join(BUILD).join("output.toc")).unwrap();
        assert_eq!(toc.matches("\\contentsline {section}").count(), 1 + chapter.matches("\\section{").count());
        let steady = compile(&runner, &root, "pdflatex").unwrap();
        eprintln!("report: đủ {} ms, thêm mục {} ms, ổn định {} ms", full.ms, fast.ms, steady.ms);
    }

    #[test]
    fn exam_compiles_or_names_missing_package() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("exam");
        let r = compile(&Runner::default(), &new_project(&t, "exam"), "pdflatex").unwrap();
        assert!(r.ok || !r.missing.is_empty(), "{:?}", r.diagnostics);
        eprintln!("exam: ok={} thiếu={:?} {} ms", r.ok, r.missing, r.ms);
    }

    #[test]
    fn untrusted_project_cannot_run_code() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("untrusted");
        let root = new_project(&t, "blank");
        fs::write(root.join(".latexmkrc"), "open(F,'>','rc-da-chay'); close F;").unwrap();
        let text = project::read(&root, "main.tex").unwrap();
        let evil = "\\immediate\\write18{echo x > shell-da-chay}\\begin{document}";
        project::write(&root, "main.tex", &text.replace("\\begin{document}", evil)).unwrap();
        assert!(compile(&Runner::default(), &root, "pdflatex").unwrap().ok);
        assert!(!root.join("rc-da-chay").exists() && !root.join("shell-da-chay").exists());
        fs::write(root.join("pdflatex.exe"), "x").unwrap();
        assert!(compile(&Runner::default(), &root, "pdflatex").is_err());
    }

    #[test]
    fn cancel_stops_endless_document() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("cancel");
        let root = new_project(&t, "blank");
        project::write(&root, "main.tex", "\\documentclass{article}\\begin{document}\\def\\a{\\a}\\a\\end{document}").unwrap();
        let runner = Runner::default();
        let started = Instant::now();
        let r = std::thread::scope(|s| {
            let job = s.spawn(|| compile(&runner, &root, "pdflatex").unwrap());
            std::thread::sleep(std::time::Duration::from_secs(3));
            assert!(compile(&runner, &root, "pdflatex").is_err(), "mỗi lúc chỉ một lần biên dịch");
            runner.cancel();
            job.join().unwrap()
        });
        assert!(r.cancelled && started.elapsed().as_secs() < 15, "{r:?}");
    }

    #[test]
    fn detects_crash_from_unfinished_log() {
        assert!(!finished("This is XeTeX\n(./main.tex\n [2]\nClass scrreprt Warning: a complet"));
        assert!(finished("Output written on .muctex/build/output.xdv (30 pages, 487820 bytes)."));
        assert!(finished("./a.tex:6:  ==> Fatal error occurred, no output PDF file produced!"));
    }

    #[test]
    fn suggests_engine_like_overleaf_projects() {
        let t = Temp::new("goi y");
        let suggest = || suggested_engine(&t.0, "a.tex");
        project::write(&t.0, "a.tex", "% \\usepackage{fontspec}\n\\begin{document}").unwrap();
        assert_eq!(suggest(), None);
        project::write(&t.0, "a.tex", "\\usepackage{amsmath,fontspec}\n\\begin{document}").unwrap();
        assert_eq!(suggest().as_deref(), Some("xelatex"));
        project::write(&t.0, "latexmkrc", "# $pdf_mode = 1;\n$pdf_mode = 4;\nsystem('x');").unwrap();
        assert_eq!(suggest().as_deref(), Some("lualatex"));
        project::write(&t.0, "a.tex", "% !TEX program = pdflatex\n").unwrap();
        assert_eq!(suggest().as_deref(), Some("pdflatex"));
    }

    #[test]
    fn explains_empty_document_and_missing_tool() {
        if !has_tex() {
            return;
        }
        let t = Temp::new("rong");
        let doc = |body: &str| format!("\\documentclass{{article}}\\usepackage{{makeidx}}\\makeindex\n\\begin{{document}}{body}\\end{{document}}");
        project::write(&t.0, "main.tex", &doc("")).unwrap();
        let r = compile(&Runner::default(), &t.0, "pdflatex").unwrap();
        assert!(!r.ok && r.diagnostics[0].message.contains("chưa có nội dung"), "{r:?}");
        project::write(&t.0, "main.tex", &doc("A\\index{a}\\printindex")).unwrap();
        let r = compile(&Runner::default(), &t.0, "pdflatex").unwrap();
        let has_tool = tex::find("makeindex").is_some();
        assert_eq!((r.ok, r.missing.is_empty()), (has_tool, has_tool), "{:?}", r.diagnostics);
    }

    #[test]
    fn magic_comment_picks_engine() {
        let t = Temp::new("magic");
        project::write(&t.0, "a.tex", "% !TEX program = XeLaTeX\n\\documentclass{article}").unwrap();
        assert_eq!(magic_engine(&t.0, "a.tex").as_deref(), Some("xelatex"));
        project::write(&t.0, "a.tex", "% thường\n\\documentclass{article}").unwrap();
        assert_eq!(magic_engine(&t.0, "a.tex"), None);
    }
}
