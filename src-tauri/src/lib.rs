mod compile;
mod library;
mod log;
mod project;
mod synctex;
mod tex;

use compile::{CompileResult, Runner};
use project::{Hit, Node, Project};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use synctex::{PdfPos, SrcPos};
use tauri::{
    State, command,
    ipc::{InvokeBody, Request, Response},
};

#[derive(Default)]
struct App {
    root: Mutex<Option<PathBuf>>,
    runner: Runner,
}

type Result<T> = std::result::Result<T, String>;

impl App {
    fn root(&self) -> Result<PathBuf> {
        let root = self.root.lock().unwrap_or_else(|e| e.into_inner());
        root.clone().ok_or_else(|| "Chưa mở project nào".into())
    }
}

#[command(async)]
fn open_project(app: State<App>, path: &str) -> Result<Project> {
    let (root, project) = project::open(path)?;
    app.runner.cancel();
    *app.root.lock().unwrap_or_else(|e| e.into_inner()) = Some(root);
    Ok(project)
}

#[command(async)]
fn create_project(app: State<App>, parent: &str, name: &str, template: &str) -> Result<Project> {
    let root = project::create(parent, name, template)?;
    open_project(app, &root.to_string_lossy())
}

#[command(async)]
fn close_project(app: State<App>) {
    app.runner.cancel();
    *app.root.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[command(async)]
fn project_infos(roots: Vec<String>) -> Vec<library::Info> {
    roots.iter().map(|r| library::info(r)).collect()
}

#[command(async)]
fn rename_project(root: &str, name: &str) -> Result<String> {
    library::rename(root, name)
}

#[command(async)]
fn duplicate_project(root: &str) -> Result<String> {
    library::duplicate(root)
}

#[command(async)]
fn delete_project(root: &str) -> Result<()> {
    library::delete(root)
}

#[command(async)]
fn export_zip(root: &str, dest: &str) -> Result<()> {
    library::export_zip(root, dest)
}

#[command(async)]
fn import_zip(src: &str, parent: &str) -> Result<String> {
    library::import_zip(src, parent)
}

#[command(async)]
fn reveal_project(root: &str) -> Result<()> {
    library::reveal(Path::new(root))
}

#[command(async)]
fn list_tree(app: State<App>) -> Result<Vec<Node>> {
    project::tree(&app.root()?)
}

#[command(async)]
fn read_file(app: State<App>, path: &str) -> Result<String> {
    project::read(&app.root()?, path)
}

#[command(async)]
fn read_image(app: State<App>, path: &str) -> Result<Response> {
    project::read_bytes(&app.root()?, path).map(Response::new)
}

#[command(async)]
fn write_file(app: State<App>, path: &str, content: &str) -> Result<()> {
    project::write(&app.root()?, path, content)
}

#[command(async)]
fn create_entry(app: State<App>, path: &str, dir: bool) -> Result<()> {
    project::create_entry(&app.root()?, path, dir)
}

#[command(async)]
fn import_file(app: State<App>, src: &str, dir: &str) -> Result<()> {
    project::import_file(&app.root()?, src, dir)
}

/// Nội dung file nằm ở thân yêu cầu, đường dẫn ở header (mã hoá phần trăm vì có dấu).
#[command(async)]
fn write_new(app: State<App>, request: Request) -> Result<()> {
    let path = request.headers().get("path").ok_or("Thiếu đường dẫn")?;
    let path = percent_encoding::percent_decode(path.as_bytes()).decode_utf8().map_err(|e| e.to_string())?;
    let InvokeBody::Raw(bytes) = request.body() else { return Err("Thiếu nội dung file".into()) };
    project::write_new(&app.root()?, &path, bytes)
}

#[command(async)]
fn duplicate_entry(app: State<App>, path: &str) -> Result<String> {
    library::duplicate_entry(&app.root()?, path)
}

#[command(async)]
fn export_entry(app: State<App>, path: &str, dest: &str) -> Result<()> {
    std::fs::copy(project::resolve(&app.root()?, path)?, dest)
        .map(drop)
        .map_err(|e| format!("Không ghi được {dest}: {e}"))
}

#[command(async)]
fn reveal_entry(app: State<App>, path: &str) -> Result<()> {
    library::reveal(&project::resolve(&app.root()?, path)?)
}

#[command(async)]
fn rename_entry(app: State<App>, from: &str, to: &str) -> Result<()> {
    project::rename(&app.root()?, from, to)
}

#[command(async)]
fn delete_entry(app: State<App>, path: &str) -> Result<()> {
    project::delete(&app.root()?, path)
}

#[command(async)]
fn set_main(app: State<App>, path: &str) -> Result<()> {
    project::set_main(&app.root()?, path)
}

#[command(async)]
fn search(app: State<App>, query: &str) -> Result<Vec<Hit>> {
    project::search(&app.root()?, query)
}

#[command(async)]
fn detect_tex() -> tex::TexInfo {
    tex::detect()
}

#[command(async)]
fn compile(app: State<App>, engine: &str) -> Result<CompileResult> {
    compile::compile(&app.runner, &app.root()?, engine)
}

#[command(async)]
fn cancel_compile(app: State<App>) {
    app.runner.cancel();
}

#[command(async)]
fn read_pdf(app: State<App>) -> Result<Response> {
    let bytes = std::fs::read(app.root()?.join(compile::PDF)).map_err(|_| "Chưa có PDF, hãy biên dịch trước")?;
    Ok(Response::new(bytes))
}

#[command(async)]
fn export_pdf(app: State<App>, dest: &str) -> Result<()> {
    let from = app.root()?.join(compile::PDF);
    if !from.is_file() {
        return Err("Chưa có PDF, hãy biên dịch trước".into());
    }
    std::fs::copy(from, Path::new(dest))
        .map(drop)
        .map_err(|e| format!("Không ghi được {dest}. File có thể đang mở ở app khác. ({e})"))
}

#[command(async)]
fn install_missing(files: Vec<String>) -> Result<Vec<String>> {
    tex::install_missing(&files)
}

#[command(async)]
fn synctex_forward(app: State<App>, path: &str, line: u32) -> Result<Option<PdfPos>> {
    let root = app.root()?;
    Ok(synctex::load(&root.join(compile::SYNCTEX), &root)?.forward(path, line))
}

#[command(async)]
fn synctex_inverse(app: State<App>, page: u32, x: f64, y: f64) -> Result<Option<SrcPos>> {
    let root = app.root()?;
    Ok(synctex::load(&root.join(compile::SYNCTEX), &root)?.inverse(page, x, y))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App::default())
        .invoke_handler(tauri::generate_handler![
            open_project,
            create_project,
            close_project,
            project_infos,
            rename_project,
            duplicate_project,
            delete_project,
            export_zip,
            import_zip,
            reveal_project,
            list_tree,
            read_file,
            read_image,
            write_file,
            create_entry,
            import_file,
            write_new,
            duplicate_entry,
            export_entry,
            reveal_entry,
            rename_entry,
            delete_entry,
            set_main,
            search,
            detect_tex,
            compile,
            cancel_compile,
            read_pdf,
            export_pdf,
            install_missing,
            synctex_forward,
            synctex_inverse
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được MucTeX");
}
