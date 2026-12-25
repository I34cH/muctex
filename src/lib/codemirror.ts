import { snippetCompletion, type Completion, type CompletionContext } from '@codemirror/autocomplete'
import { foldService, HighlightStyle, StreamLanguage, syntaxHighlighting } from '@codemirror/language'
import { stex } from '@codemirror/legacy-modes/mode/stex'
import { Compartment, EditorSelection, EditorState, Prec } from '@codemirror/state'
import { keymap, type ViewUpdate } from '@codemirror/view'
import { tags as t } from '@lezer/highlight'
import { basicSetup, EditorView } from 'codemirror'
import { stripComment } from './latex'

const COMMANDS = [
  'documentclass{${}}', 'usepackage{${}}', 'title{${}}', 'author{${}}', 'date{${}}', 'maketitle', 'tableofcontents',
  'part{${}}', 'chapter{${}}', 'section{${}}', 'subsection{${}}', 'subsubsection{${}}', 'paragraph{${}}',
  'textbf{${}}', 'textit{${}}', 'underline{${}}', 'emph{${}}', 'texttt{${}}', 'textsc{${}}',
  'item', 'label{${}}', 'ref{${}}', 'cite{${}}', 'footnote{${}}', 'caption{${}}', 'centering',
  'includegraphics[width=${}\\textwidth]{${}}', 'input{${}}', 'include{${}}', 'newcommand{${}}{${}}',
  'newpage', 'clearpage', 'noindent', 'vspace{${}}', 'hspace{${}}', 'hline', 'textwidth', 'linewidth',
  'frac{${}}{${}}', 'dfrac{${}}{${}}', 'sqrt{${}}', 'sum_{${}}^{${}}', 'int_{${}}^{${}}', 'lim_{${}}',
  'left', 'right', 'mathbb{${}}', 'mathrm{${}}', 'mathcal{${}}', 'vec{${}}', 'overline{${}}', 'widehat{${}}',
  'alpha', 'beta', 'gamma', 'delta', 'pi', 'theta', 'lambda', 'mu', 'sigma', 'omega', 'Delta',
  'infty', 'cdot', 'times', 'leq', 'geq', 'neq', 'approx', 'Rightarrow', 'Leftrightarrow', 'to',
]
const ENVS = [
  'document', 'abstract', 'itemize', 'enumerate', 'description', 'center', 'flushleft', 'flushright', 'quote',
  'figure', 'table', 'tabular', 'equation', 'equation*', 'align', 'align*', 'gather*', 'cases', 'matrix',
  'pmatrix', 'bmatrix', 'array', 'verbatim', 'minipage', 'theorem', 'proof', 'tikzpicture', 'thebibliography',
]
const options: Completion[] = [
  ...COMMANDS.map((c) => snippetCompletion('\\' + c, { label: '\\' + c.split(/[{[_]/)[0], type: 'function' })),
  ...ENVS.map((e) => snippetCompletion(`\\begin{${e}}\n\t\${}\n\\end{${e}}`, { label: `\\begin{${e}}`, type: 'type' })),
  ...ENVS.map((e) => ({ label: `\\end{${e}}`, type: 'type' })),
]

function complete(ctx: CompletionContext) {
  const m = ctx.matchBefore(/\\(?:(?:begin|end)\{[a-zA-Z*]*|[a-zA-Z]*)/)
  if (!m) return null
  // closeBrackets đã chèn sẵn "}" nên phải thay luôn nó
  const to = m.text.includes('{') && ctx.state.sliceDoc(ctx.pos, ctx.pos + 1) === '}' ? ctx.pos + 1 : ctx.pos
  return { from: m.from, to, options }
}

const folding = foldService.of((state, from, to) => {
  const open = /\\begin\{([^}]+)\}/.exec(stripComment(state.sliceDoc(from, to)))
  if (!open) return null
  let depth = 0
  for (let n = state.doc.lineAt(from).number; n <= state.doc.lines; n++) {
    const line = state.doc.line(n)
    for (const m of stripComment(line.text).matchAll(/\\(begin|end)\{([^}]+)\}/g)) {
      if (m[2] !== open[1]) continue
      depth += m[1] === 'begin' ? 1 : -1
      if (depth === 0) return line.from - 1 > to ? { from: to, to: line.from - 1 } : null
    }
  }
  return null
})

const colors = HighlightStyle.define([
  { tag: [t.tagName, t.keyword], color: 'var(--syn-command)' },
  { tag: [t.atom, t.standard(t.variableName)], color: 'var(--syn-atom)' },
  { tag: t.number, color: 'var(--syn-number)' },
  { tag: t.special(t.variableName), color: 'var(--syn-math)' },
  { tag: t.comment, color: 'var(--muted)', fontStyle: 'italic' },
])

const theme = EditorView.theme({
  '&': { height: '100%', backgroundColor: 'var(--surface)', color: 'var(--text)', fontSize: '14px' },
  '.cm-scroller': { fontFamily: 'ui-monospace, "Cascadia Mono", Consolas, monospace', lineHeight: '1.65' },
  '.cm-content': { caretColor: 'var(--text)' },
  '.cm-cursor': { borderLeftColor: 'var(--text)' },
  '.cm-gutters': { backgroundColor: 'var(--surface)', color: 'var(--muted)', border: 'none' },
  '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'var(--accent-soft)' },
  '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground': {
    backgroundColor: 'var(--selection)',
  },
  '.cm-panels, .cm-tooltip': { backgroundColor: 'var(--panel)', color: 'var(--text)', borderColor: 'var(--border)' },
  '.cm-tooltip-autocomplete ul li[aria-selected]': { backgroundColor: 'var(--accent)', color: '#fff' },
  '.cm-textfield, .cm-button': { background: 'var(--surface)', color: 'var(--text)', borderColor: 'var(--border)' },
})

const phrases = EditorState.phrases.of({
  Find: 'Tìm', Replace: 'Thay thế', next: 'sau', previous: 'trước', all: 'tất cả', 'match case': 'phân biệt hoa thường',
  regexp: 'biểu thức chính quy', 'by word': 'nguyên từ', replace: 'thay', 'replace all': 'thay tất cả', close: 'đóng',
  'current match': 'kết quả hiện tại', 'on line': 'ở dòng', 'replaced match on line $': 'đã thay ở dòng $',
  'replaced $ matches': 'đã thay $ chỗ', 'Go to line': 'Đến dòng', go: 'đi', 'Fold line': 'Gập dòng',
  'Unfold line': 'Mở dòng', 'Folded lines': 'Đã gập các dòng', 'Unfolded lines': 'Đã mở các dòng', to: 'đến',
  'folded code': 'đoạn đã gập', unfold: 'mở ra', Completions: 'Gợi ý', Diagnostics: 'Lỗi', 'No diagnostics': 'Không có lỗi',
  'Control character': 'Ký tự điều khiển', 'Selection deleted': 'Đã xoá vùng chọn',
})

export type Format = 'bold' | 'italic' | 'heading' | 'math' | 'display' | 'fraction' | 'itemize' | 'enumerate' | 'table' | 'figure'

const items = (s: string) => s.split('\n').map((l) => '  \\item ' + l).join('\n')
const FORMATS: Record<Format, (sel: string) => [string, string, string]> = {
  bold: (s) => ['\\textbf{', s, '}'],
  italic: (s) => ['\\textit{', s, '}'],
  heading: (s) => ['\\section{', s, '}'],
  math: (s) => ['$', s, '$'],
  display: (s) => ['\\[\n  ', s, '\n\\]'],
  fraction: (s) => ['\\frac{', s, '}{}'],
  itemize: (s) => ['\\begin{itemize}\n', items(s), '\n\\end{itemize}'],
  enumerate: (s) => ['\\begin{enumerate}\n', items(s), '\n\\end{enumerate}'],
  table: (s) => [
    '\\begin{table}[h]\n  \\centering\n  \\begin{tabular}{|c|c|}\n    \\hline\n    ', s,
    ' & \\\\\n    \\hline\n  \\end{tabular}\n  \\caption{}\n\\end{table}',
  ],
  figure: (s) => [
    '\\begin{figure}[h]\n  \\centering\n  \\includegraphics[width=0.8\\textwidth]{', s, '}\n  \\caption{}\n\\end{figure}',
  ],
}

export function format(view: EditorView, kind: Format) {
  view.dispatch(
    view.state.changeByRange((r) => {
      const [before, body, after] = FORMATS[kind](view.state.sliceDoc(r.from, r.to))
      const start = r.from + before.length
      return {
        changes: { from: r.from, to: r.to, insert: before + body + after },
        range: EditorSelection.range(r.empty ? start + body.length : start, start + body.length),
      }
    }),
    { userEvent: 'input.format', scrollIntoView: true },
  )
  view.focus()
  return true
}

export function insert(view: EditorView, command: string) {
  const next = view.state.sliceDoc(view.state.selection.main.to, view.state.selection.main.to + 1)
  view.dispatch(view.state.replaceSelection(/[a-zA-Z]$/.test(command) && /[a-zA-Z]/.test(next) ? command + ' ' : command), {
    userEvent: 'input.symbol', scrollIntoView: true,
  })
  view.focus()
}

export const visual = new Compartment()

const latex = StreamLanguage.define(stex)
const extensions = [
  Prec.highest(keymap.of([
    { key: 'Mod-b', run: (v) => format(v, 'bold') },
    { key: 'Mod-i', run: (v) => format(v, 'italic') },
  ])),
  basicSetup,
  EditorView.lineWrapping,
  latex,
  latex.data.of({ autocomplete: complete }),
  folding,
  syntaxHighlighting(colors),
  theme,
  phrases,
  visual.of([]),
  EditorView.contentAttributes.of({ 'aria-label': 'Mã LaTeX' }),
]

export const createState = (doc: string, onUpdate: (u: ViewUpdate) => void) =>
  EditorState.create({ doc, extensions: [extensions, EditorView.updateListener.of(onUpdate)] })
