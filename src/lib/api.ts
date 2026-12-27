import { invoke } from '@tauri-apps/api/core'

export type Project = { root: string; name: string; main: string | null; engine: Engine | null }
export type ProjectInfo = { root: string; name: string; exists: boolean; modified: number | null; main: string | null }
export type Node = { path: string; name: string; dir: boolean; children: Node[] }
export type Diagnostic = { level: 'error' | 'warning'; message: string; file: string | null; line: number | null }
export type CompileResult = {
  ok: boolean; cancelled: boolean; ms: number; hasPdf: boolean; stale: boolean
  diagnostics: Diagnostic[]; missing: string[]; log: string
}
export type TexInfo = { latexmk: string | null; tlmgr: string | null; version: string | null }
export type Hit = { path: string; line: number; text: string }
export type PdfPos = { page: number; x: number; y: number; w: number; h: number }
export type SrcPos = { path: string; line: number }
export type Engine = 'pdflatex' | 'latex' | 'xelatex' | 'lualatex'
export type Template = 'blank' | 'report' | 'exam'

export const openProject = (path: string) => invoke<Project>('open_project', { path })
export const createProject = (parent: string, name: string, template: Template) =>
  invoke<Project>('create_project', { parent, name, template })
export const closeProject = () => invoke<void>('close_project')
export const projectInfos = (roots: string[]) => invoke<ProjectInfo[]>('project_infos', { roots })
export const renameProject = (root: string, name: string) => invoke<string>('rename_project', { root, name })
export const duplicateProject = (root: string) => invoke<string>('duplicate_project', { root })
export const deleteProject = (root: string) => invoke<void>('delete_project', { root })
export const exportZip = (root: string, dest: string) => invoke<void>('export_zip', { root, dest })
export const importZip = (src: string, parent: string) => invoke<string>('import_zip', { src, parent })
export const revealProject = (root: string) => invoke<void>('reveal_project', { root })
export const listTree = () => invoke<Node[]>('list_tree')
export const readFile = (path: string) => invoke<string>('read_file', { path })
export const readImage = (path: string) => invoke<ArrayBuffer>('read_image', { path })
export const writeFile = (path: string, content: string) => invoke<void>('write_file', { path, content })
export const createEntry = (path: string, dir: boolean) => invoke<void>('create_entry', { path, dir })
export const importFile = (src: string, dir: string) => invoke<void>('import_file', { src, dir })
export const writeNew = (path: string, data: ArrayBuffer) =>
  invoke<void>('write_new', data, { headers: { path: encodeURIComponent(path) } })
export const duplicateEntry = (path: string) => invoke<string>('duplicate_entry', { path })
export const exportEntry = (path: string, dest: string) => invoke<void>('export_entry', { path, dest })
export const revealEntry = (path: string) => invoke<void>('reveal_entry', { path })
export const renameEntry = (from: string, to: string) => invoke<void>('rename_entry', { from, to })
export const deleteEntry = (path: string) => invoke<void>('delete_entry', { path })
export const setMain = (path: string) => invoke<void>('set_main', { path })
export const search = (query: string) => invoke<Hit[]>('search', { query })
export const detectTex = () => invoke<TexInfo>('detect_tex')
export const compile = (engine: Engine) => invoke<CompileResult>('compile', { engine })
export const cancelCompile = () => invoke<void>('cancel_compile')
export const readPdf = () => invoke<ArrayBuffer>('read_pdf')
export const exportPdf = (dest: string) => invoke<void>('export_pdf', { dest })
export const installMissing = (files: string[]) => invoke<string[]>('install_missing', { files })
export const synctexForward = (path: string, line: number) => invoke<PdfPos | null>('synctex_forward', { path, line })
export const synctexInverse = (page: number, x: number, y: number) =>
  invoke<SrcPos | null>('synctex_inverse', { page, x, y })
