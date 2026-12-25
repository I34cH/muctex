import type { EditorState, StateEffect } from '@codemirror/state'
import type { EditorView, ViewUpdate } from '@codemirror/view'
import { ask, open, save } from '@tauri-apps/plugin-dialog'
import * as api from './api'
import type { CompileResult, Engine, Node, PdfPos, Project, Template, TexInfo } from './api'
import { createState } from './codemirror'
import { BINARY, changed, IMAGE, isUnder, rebase } from './latex'
import { preview } from './preview'

export class Tab {
  path = $state('')
  dirty = $state(false)
  version = $state(0)
  closed = false
  eol: string
  state: EditorState
  scroll?: StateEffect<unknown>
  timer?: ReturnType<typeof setTimeout>

  constructor(path: string, content: string) {
    this.path = path
    this.eol = content.includes('\r\n') ? '\r\n' : '\n'
    this.state = createState(content, (u) => this.update(u))
  }

  update(u: ViewUpdate) {
    this.state = u.state
    if (!u.docChanged) return
    this.dirty = true
    this.version++
    clearTimeout(this.timer)
    this.timer = setTimeout(() => void queue(() => writeTab(this)), 1000)
    scheduleCompile()
  }
}

type Recent = { root: string; name: string }

export function load<T>(key: string, fallback: T): T {
  try {
    return JSON.parse(localStorage.getItem('muctex.' + key) ?? 'null') ?? fallback
  } catch {
    return fallback
  }
}
export const store = (key: string, value: unknown) => localStorage.setItem('muctex.' + key, JSON.stringify(value))

export const app = $state({
  project: null as Project | null,
  tree: [] as Node[],
  tabs: [] as Tab[],
  active: null as Tab | null,
  recent: load<Recent[]>('recent', []),
  busy: false,
  error: '',
  tex: null as TexInfo | null,
  engine: 'pdflatex' as Engine,
  compiling: false,
  result: null as CompileResult | null,
  // Danh sách file thiếu đã bấm Bỏ qua, để tự biên dịch không hỏi lại
  dismissed: '',
  auto: load('auto', true),
  visual: load('visual', false),
  installing: '',
  pdf: null as { data: ArrayBuffer } | null,
  jump: null as { tab: Tab; line: number } | null,
  highlight: null as PdfPos | null,
  newDialog: false,
  image: null as { path: string; url: string; info: string } | null,
  prompt: null as { title: string; value: string; done: (v: string | null) => void } | null,
})

export const editor: { view: EditorView | null } = { view: null }

// Tăng mỗi khi đổi dự án để bỏ qua kết quả của dự án cũ
let generation = 0

// Mọi thao tác ghi/đổi tên/xoá/đổi dự án chạy tuần tự, nên bản cũ không thể ghi đè bản mới
let io: Promise<unknown> = Promise.resolve()
function queue<T>(fn: () => Promise<T>): Promise<T> {
  const p = io.then(fn)
  io = p.catch(() => {})
  return p
}

async function attempt<T>(fn: () => Promise<T>): Promise<T | undefined> {
  try {
    return await fn()
  } catch (e) {
    app.error = String(e)
  }
}

let autoTimer: ReturnType<typeof setTimeout>
function scheduleCompile() {
  clearTimeout(autoTimer)
  if (!app.auto) return
  autoTimer = setTimeout(() => {
    // Đang gõ dở bằng bộ gõ (Telex, VNI) thì đợi tiếp
    if (editor.view?.compositionStarted) scheduleCompile()
    else if (!app.installing && !(app.tex && !app.tex.latexmk)) void compile()
  }, 1500)
}

export function setAuto(on: boolean) {
  app.auto = on
  store('auto', on)
  if (!on) clearTimeout(autoTimer)
}

export function setVisual(on: boolean) {
  app.visual = on
  store('visual', on)
}

async function writeTab(tab: Tab): Promise<boolean> {
  clearTimeout(tab.timer)
  while (tab.dirty && !tab.closed) {
    const doc = tab.state.doc
    try {
      await api.writeFile(tab.path, doc.toJSON().join(tab.eol))
    } catch (e) {
      app.error = `Không lưu được ${tab.path}: ${e}`
      return false
    }
    if (tab.state.doc === doc) tab.dirty = false
  }
  return true
}

async function saveTabs(tabs: Tab[]) {
  let ok = true
  for (const tab of [...tabs]) ok = (await writeTab(tab)) && ok
  return ok
}
export const saveAll = () => queue(() => saveTabs(app.tabs))

export async function openFile(path: string, line?: number | null) {
  if (IMAGE.test(path)) {
    app.image = (await attempt(async () => preview(path, await api.readImage(path)))) ?? null
    return
  }
  if (BINARY.test(path)) {
    app.error = `Không mở được file nhị phân trong trình soạn thảo: ${path}`
    return
  }
  const g = generation
  await attempt(() => queue(async () => {
    if (g !== generation) return
    let tab = app.tabs.find((x) => x.path === path)
    if (!tab) {
      const text = await api.readFile(path)
      if (text.includes('\0')) throw `Không mở được file nhị phân: ${path}`
      tab = new Tab(path, text)
      app.tabs.push(tab)
    }
    app.active = tab
    if (line) app.jump = { tab, line }
  }))
}

function drop(tab: Tab) {
  tab.closed = true
  clearTimeout(tab.timer)
  const i = app.tabs.indexOf(tab)
  if (i < 0) return
  app.tabs.splice(i, 1)
  if (app.active === tab) app.active = app.tabs[Math.min(i, app.tabs.length - 1)] ?? null
}

export async function closeTab(tab: Tab) {
  if (!(await queue(() => writeTab(tab)))) {
    const yes = await ask(`Chưa lưu được ${tab.path}. Đóng và bỏ thay đổi?`, { kind: 'warning', okLabel: 'Đóng', cancelLabel: 'Giữ lại' })
    if (!yes) return
  }
  drop(tab)
}

export async function refreshTree() {
  const g = generation
  const tree = await attempt(api.listTree)
  if (tree && g === generation) app.tree = tree
}

/** Quay lại app: nạp file mới và phần sửa từ app khác. Tab đang gõ dở thì giữ bản đang gõ. */
export async function syncDisk() {
  if (!app.project || app.busy) return
  await refreshTree()
  await queue(async () => {
    for (const tab of app.tabs) {
      if (tab.dirty) continue
      const text = await api.readFile(tab.path).catch(() => null)
      if (text === null || text.includes('\0') || tab.dirty || tab.closed) continue
      const old = tab.state.doc.toString()
      const next = text.replace(/\r\n?/g, '\n')
      if (next === old) continue
      const spec = { changes: changed(old, next) }
      tab.eol = text.includes('\r\n') ? '\r\n' : '\n'
      if (editor.view?.state === tab.state) editor.view.dispatch(spec)
      else tab.state = tab.state.update(spec).state
      // Nội dung vừa lấy từ đĩa nên không cần ghi lại
      clearTimeout(tab.timer)
      tab.dirty = false
      scheduleCompile()
    }
  })
}

export async function importFiles(dir: string) {
  const files = await attempt(() => open({ multiple: true, title: `Thêm file vào ${dir || 'thư mục gốc'}` }))
  if (!files) return
  const g = generation
  const errors: string[] = []
  await queue(async () => {
    if (g !== generation) return
    for (const file of files) await api.importFile(file, dir).catch((e) => errors.push(String(e)))
  })
  if (errors.length) app.error = errors.join('. ')
  await refreshTree()
}

export const askName = (title: string, value = '') =>
  new Promise<string | null>((done) => (app.prompt = { title, value, done }))

export async function createEntry(path: string, dir: boolean) {
  const g = generation
  const done = await attempt(() => queue(async () => {
    if (g !== generation) return false
    await api.createEntry(path, dir)
    return true
  }))
  if (!done) return
  await refreshTree()
  if (!dir && !BINARY.test(path)) await openFile(path)
}

export async function renameEntry(from: string, to: string) {
  const g = generation
  await attempt(() => queue(async () => {
    if (g !== generation || !(await saveTabs(app.tabs.filter((x) => isUnder(x.path, from))))) return
    await api.renameEntry(from, to)
    for (const tab of app.tabs) tab.path = rebase(tab.path, from, to)
    const main = app.project?.main
    if (main && isUnder(main, from)) {
      app.project!.main = rebase(main, from, to)
      await api.setMain(app.project!.main)
    }
  }))
  await refreshTree()
}

export async function deleteEntry(path: string) {
  const g = generation
  if (!(await ask(`Chuyển "${path}" vào thùng rác?`, { kind: 'warning', okLabel: 'Xoá', cancelLabel: 'Huỷ' }))) return
  await attempt(() => queue(async () => {
    const hit = () => app.tabs.filter((x) => isUnder(x.path, path))
    if (g !== generation || !(await saveTabs(hit()))) return
    await api.deleteEntry(path)
    hit().forEach(drop)
    if (app.project?.main && isUnder(app.project.main, path)) app.project.main = null
  }))
  await refreshTree()
}

export async function setMainFile(path: string) {
  const g = generation
  await attempt(() => queue(async () => {
    if (g !== generation) return
    await api.setMain(path)
    app.project!.main = path
  }))
}

async function switchProject(opener: () => Promise<Project>) {
  if (app.busy) return
  app.busy = true
  try {
    const project = await queue(async () => {
      if (!(await saveTabs(app.tabs))) return null
      if (running) await cancel()
      const next = await opener()
      generation++
      again = false
      clearTimeout(autoTimer)
      app.tabs.forEach((x) => clearTimeout(x.timer))
      Object.assign(app, { project: next, tree: [], tabs: [], active: null, result: null, dismissed: '', pdf: null, jump: null, highlight: null, error: '' })
      app.engine = load<Engine>(`engine:${next.root}`, next.engine ?? 'pdflatex')
      app.recent = [{ root: next.root, name: next.name }, ...app.recent.filter((r) => r.root !== next.root)].slice(0, 8)
      store('recent', app.recent)
      return next
    })
    if (!project) return
    await refreshTree()
    if (project.main) await openFile(project.main)
  } catch (e) {
    app.error = String(e)
  } finally {
    app.busy = false
  }
  if (app.auto && app.project?.main) void compile()
}

export const openPath = (path: string) => switchProject(() => api.openProject(path))

export async function pickProject() {
  const dir = await attempt(() => open({ directory: true, title: 'Mở thư mục dự án' }))
  if (dir) await openPath(dir)
}

export const newProject = (parent: string, name: string, template: Template) =>
  switchProject(async () => api.openProject((await api.createProject(parent, name, template)).root))

let running: Promise<CompileResult | null> | null = null
let again = false
let stopChain = false

export function compile(): Promise<CompileResult | null> {
  if (!app.project || app.busy) return Promise.resolve(null)
  if (running) again = true
  else running = runCompiles().finally(() => (running = null))
  return running
}

async function runCompiles() {
  let last: CompileResult | null = null
  app.compiling = true
  try {
    do {
      again = false
      last = null
      const g = generation
      if (!(await saveAll())) break
      if (g !== generation) continue
      try {
        const r = await api.compile(app.engine)
        if (g !== generation) continue
        last = r
        if (r.cancelled) continue
        app.result = r
        if (r.hasPdf && (!r.stale || !app.pdf)) {
          const data = await api.readPdf()
          if (g === generation) app.pdf = { data }
        }
      } catch (e) {
        if (g === generation) {
          app.error = String(e)
          app.result = null
        }
      }
    } while (again)
  } finally {
    app.compiling = false
  }
  return last
}

export async function cancel() {
  again = false
  stopChain = true
  await attempt(api.cancelCompile)
}

export function setEngine(engine: Engine) {
  app.engine = engine
  if (app.project) store(`engine:${app.project.root}`, engine)
  if (app.auto) void compile()
}

export async function installMissing() {
  const g = generation
  const installed = new Set<string>()
  let result: CompileResult | null = app.result
  stopChain = false
  await attempt(async () => {
    for (let round = 1; result?.missing.length; round++) {
      const files = [...result.missing]
      const names = files.join(', ')
      if (files.some((f) => installed.has(f))) throw `Đã cài nhưng vẫn thiếu ${names}.`
      if (round > 20) throw `Đã cài 20 lượt mà vẫn thiếu ${names}.`
      app.installing = `Đang tải và cài ${names} (lượt ${round})…`
      await api.installMissing(files)
      files.forEach((f) => installed.add(f))
      if (g !== generation || stopChain) break
      app.installing = `Đã cài ${names}, đang biên dịch lại (lượt ${round})…`
      result = await compile()
      if (g !== generation || stopChain || result?.cancelled) break
    }
  })
  app.installing = ''
}

export async function checkTex() {
  app.tex = null
  app.tex = (await attempt(api.detectTex)) ?? null
}

export async function exportPdf() {
  if (!app.project) return
  await attempt(async () => {
    const dest = await save({ defaultPath: `${app.project!.name}.pdf`, filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    // TeX đang ghi PDF thì đợi, không chép file dở
    await running
    if (dest) await api.exportPdf(dest)
  })
}

export async function forward() {
  const tab = app.active
  if (!tab || !app.pdf) return
  const line = tab.state.doc.lineAt(tab.state.selection.main.head).number
  await attempt(async () => {
    await running
    const pos = await api.synctexForward(tab.path, line)
    if (pos) app.highlight = pos
    else app.error = 'Không tìm thấy vị trí tương ứng trong PDF.'
  })
}

export async function inverse(page: number, x: number, y: number) {
  await running
  const pos = await attempt(() => api.synctexInverse(page, x, y))
  if (pos) await openFile(pos.path, pos.line)
}
