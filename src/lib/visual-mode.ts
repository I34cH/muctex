import { StateField, type EditorState } from '@codemirror/state'
import { Decoration, WidgetType, type DecorationSet } from '@codemirror/view'
import { EditorView } from 'codemirror'
import katex from 'katex'
import 'katex/dist/katex.min.css'
import { scan, type Construct } from './visual'

class Widget extends WidgetType {
  constructor(readonly type: 'math' | 'display' | 'preamble' | 'graphic' | 'item', readonly text: string) {
    super()
  }

  eq(o: Widget) {
    return o.type === this.type && o.text === this.text
  }

  toDOM(view: EditorView) {
    const el = document.createElement(this.type === 'preamble' ? 'button' : this.type === 'display' ? 'div' : 'span')
    el.className = 'cm-w-' + this.type
    if (this.type === 'math' || this.type === 'display') {
      katex.render(this.text, el, { displayMode: this.type === 'display', throwOnError: false, trust: false, maxSize: 20 })
    } else {
      el.textContent = this.type === 'preamble' ? 'Phần khai báo' : this.type === 'graphic' ? `Hình: ${this.text}` : this.text
    }
    if (this.type !== 'item') {
      el.title = 'Bấm để sửa mã'
      el.onmousedown = (e) => e.preventDefault()
      // +1 để con trỏ nằm hẳn bên trong, mã gốc mới hiện ra
      el.onclick = () => {
        view.dispatch({ selection: { anchor: view.posAtDOM(el) + 1 } })
        view.focus()
      }
    }
    return el
  }

  ignoreEvent() {
    return this.type !== 'item'
  }
}

const touched = (state: EditorState, c: Construct) =>
  state.selection.ranges.some(
    (r) => r.from <= c.to && r.to >= c.from && !(c.kind === 'preamble' && r.empty && r.head === 0),
  )

function decorate(state: EditorState, all: Construct[]): DecorationSet {
  const ranges = []
  const hide = (from: number, to: number) => from < to && ranges.push(Decoration.replace({}).range(from, to))
  const line = (from: number, cls: string) =>
    ranges.push(Decoration.line({ class: cls }).range(state.doc.lineAt(from).from))
  for (const c of all) {
    const open = touched(state, c)
    if (c.kind === 'dim') line(c.from, 'cm-dim')
    else if ('inner' in c) {
      const [a, b] = c.inner
      if (c.kind === 'heading') line(c.from, `cm-h cm-h${c.level}`)
      else if (a < b) ranges.push(Decoration.mark({ class: 'cm-' + c.kind }).range(a, b))
      if (!open) {
        hide(c.from, a)
        hide(b, c.to)
      }
    } else if (open) continue
    else if (c.kind === 'item') ranges.push(Decoration.replace({ widget: new Widget('item', c.label) }).range(c.from, c.to))
    else {
      const first = state.doc.lineAt(c.from)
      const last = state.doc.lineAt(c.to)
      const alone = !state.sliceDoc(first.from, c.from).trim() && !state.sliceDoc(c.to, last.to).trim()
      const display = c.kind === 'math' && c.display
      const widget =
        c.kind === 'math' ? new Widget(display ? 'display' : 'math', c.tex)
        : new Widget(c.kind, c.kind === 'graphic' ? c.file : '')
      const block = c.kind === 'preamble' || (display && alone)
      ranges.push(Decoration.replace({ widget, block }).range(block ? first.from : c.from, block ? last.to : c.to))
    }
  }
  return Decoration.set(ranges, true)
}

const key = (state: EditorState, all: Construct[]) => all.filter((c) => touched(state, c)).map((c) => c.from).join()

const field = StateField.define<{ all: Construct[]; open: string; deco: DecorationSet }>({
  create(state) {
    const all = scan(state.doc.toString())
    return { all, open: key(state, all), deco: decorate(state, all) }
  },
  update(value, tr) {
    if (!tr.docChanged && !tr.selection) return value
    const all = tr.docChanged ? scan(tr.state.doc.toString()) : value.all
    const open = key(tr.state, all)
    // Di chuyển con trỏ mà không chạm cấu trúc nào khác thì không dựng lại
    if (!tr.docChanged && open === value.open) return value
    return { all, open, deco: decorate(tr.state, all) }
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.deco),
})

const theme = EditorView.theme({
  '&.cm-visual .cm-scroller': { fontFamily: 'Cambria, "Times New Roman", serif', fontSize: '16px', lineHeight: '1.6' },
  '&.cm-visual .cm-gutters': { display: 'none' },
  '&.cm-visual .cm-content': { maxWidth: '72ch', margin: '0 auto', padding: '16px 20px' },
  '.cm-h': { fontWeight: '700', lineHeight: '1.3' },
  '.cm-h0': { fontSize: '1.8em' },
  '.cm-h1': { fontSize: '1.6em' },
  '.cm-h2': { fontSize: '1.4em' },
  '.cm-h3': { fontSize: '1.2em' },
  '.cm-h4': { fontSize: '1.05em' },
  '.cm-bold': { fontWeight: '700' },
  '.cm-italic': { fontStyle: 'italic' },
  '.cm-underline': { textDecoration: 'underline' },
  '.cm-mono': { fontFamily: 'ui-monospace, Consolas, monospace' },
  '.cm-dim': { opacity: '0.45', fontSize: '0.8em' },
  '.cm-w-item': { display: 'inline-block', minWidth: '1.6em', color: 'var(--accent-text)' },
  '.cm-w-math, .cm-w-display': { cursor: 'pointer' },
  '.cm-w-display': { overflowX: 'auto', padding: '4px 0' },
  '.cm-w-preamble': {
    display: 'flex', width: '100%', justifyContent: 'flex-start', border: '1px solid var(--border)',
    background: 'var(--panel)', color: 'var(--muted)', fontFamily: 'system-ui, sans-serif', fontSize: '13px',
  },
  '.cm-w-graphic': {
    display: 'inline-block', padding: '2px 8px', borderRadius: '6px', background: 'var(--accent-soft)',
    color: 'var(--accent-text)', fontFamily: 'system-ui, sans-serif', fontSize: '13px', cursor: 'pointer',
  },
})

export const visualMode = [field, theme, EditorView.editorAttributes.of({ class: 'cm-visual' })]
