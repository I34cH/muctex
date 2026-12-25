// Quét LaTeX cho chế độ Visual. Chỉ đọc, không import gì để chạy được bằng node --test.
export type Construct = { from: number; to: number } & (
  | { kind: 'preamble' | 'dim' }
  | { kind: 'heading'; level: number; inner: [number, number] }
  | { kind: 'bold' | 'italic' | 'underline' | 'mono'; inner: [number, number] }
  | { kind: 'math'; tex: string; display: boolean }
  | { kind: 'item'; label: string }
  | { kind: 'graphic'; file: string }
)

const HEADINGS = ['part', 'chapter', 'section', 'subsection', 'subsubsection']
const STYLES: Record<string, 'bold' | 'italic' | 'underline' | 'mono'> = {
  textbf: 'bold', textit: 'italic', emph: 'italic', underline: 'underline', texttt: 'mono',
}
const VERBATIM = /^(verbatim\*?|Verbatim|lstlisting|minted|comment)$/
const MATH_ENV = /^(equation|align|gather)\*?$/

export function scan(text: string): Construct[] {
  const out: Construct[] = []
  const lists: { ordered: boolean; n: number }[] = []
  let body = 0

  const lineEnd = (i: number) => {
    const n = text.indexOf('\n', i)
    return n < 0 ? text.length : n
  }
  const blankAfter = (i: number) => /^\n[ \t]*\n/.test(text.slice(i, i + 80))
  // Vị trí của close, bỏ qua ký tự thoát và chú thích; không vượt qua đoạn trống
  const find = (from: number, close: string) => {
    for (let j = from; j < text.length; j++) {
      if (text.startsWith(close, j)) return j
      if (text[j] === '\\') j++
      else if (text[j] === '%') j = lineEnd(j) - 1
      else if (text[j] === '\n' && blankAfter(j)) return -1
    }
    return -1
  }
  const brace = (open: number) => {
    let depth = 0
    for (let j = open; j < text.length; j++) {
      const c = text[j]
      if (c === '\\') j++
      else if (c === '%') j = lineEnd(j) - 1
      else if (c === '{') depth++
      else if (c === '}' && --depth === 0) return j
      else if (c === '\n' && blankAfter(j)) return -1
    }
    return -1
  }
  const match = (re: RegExp, at: number) => {
    re.lastIndex = at
    return re.exec(text)
  }
  const math = (from: number, to: number, tex: string, display: boolean) => {
    if (tex.trim()) out.push({ kind: 'math', from, to, tex, display })
  }

  let i = 0
  while (i < text.length) {
    const c = text[i]
    if (c === '%') {
      i = lineEnd(i)
    } else if (c === '$') {
      const fence = text[i + 1] === '$' ? '$$' : '$'
      const end = find(i + fence.length, fence)
      if (end >= 0) math(i, end + fence.length, text.slice(i + fence.length, end), fence === '$$')
      i = end < 0 ? i + fence.length : end + fence.length
    } else if (c !== '\\') {
      i++
    } else if (text[i + 1] === '[' || text[i + 1] === '(') {
      const display = text[i + 1] === '['
      const end = find(i + 2, display ? '\\]' : '\\)')
      if (end >= 0) math(i, end + 2, text.slice(i + 2, end), display)
      i = end < 0 ? i + 2 : end + 2
    } else {
      const m = match(/([a-zA-Z]+)(\*?)/y, i + 1)
      if (!m) {
        i += 2
        continue
      }
      const from = i
      const name = m[1]
      i += 1 + m[0].length
      if (name === 'verb') {
        const end = text.indexOf(text[i], i + 1)
        i = end < 0 || end > lineEnd(i) ? lineEnd(i) : end + 1
      } else if (name === 'begin' || name === 'end') {
        const env = match(/\{([a-zA-Z]+\*?)\}/y, i)
        if (!env) continue
        const e = env[1]
        const after = i + env[0].length
        i = after
        if (name === 'begin' && VERBATIM.test(e)) {
          const end = text.indexOf(`\\end{${e}}`, after)
          i = end < 0 ? text.length : end + e.length + 6
        } else if (name === 'begin' && MATH_ENV.test(e)) {
          const close = `\\end{${e}}`
          const end = find(after, close)
          if (end < 0) continue
          i = end + close.length
          // Dùng dạng * để KaTeX không tự đánh số sai
          const star = e.replace('*', '') + '*'
          const inner = text.slice(after, end).replace(/\\label\{[^}]*\}/g, '')
          math(from, i, `\\begin{${star}}${inner}\\end{${star}}`, true)
        } else if (e === 'itemize' || e === 'enumerate') {
          if (name === 'begin') lists.push({ ordered: e === 'enumerate', n: 0 })
          else lists.pop()
          out.push({ kind: 'dim', from, to: after })
        } else if (e === 'document') {
          if (name === 'begin' && !body) body = text.lastIndexOf('\n', from) + 1
          out.push({ kind: 'dim', from, to: after })
        }
      } else if (name === 'item') {
        const list = lists.at(-1)
        if (!list) continue
        const own = match(/[ \t]*\[([^\]\n]*)\]/y, i)
        if (own) i += own[0].length
        const label = own ? own[1] : list.ordered ? `${++list.n}.` : '•'
        out.push({ kind: 'item', from, to: i, label })
      } else if (HEADINGS.includes(name) || Object.hasOwn(STYLES, name) || name === 'includegraphics') {
        const open = match(/[ \t]*(?:\[[^\]\n]*\][ \t]*)?\{/y, i)
        if (!open) continue
        const start = i + open[0].length
        const end = brace(start - 1)
        if (end < 0) continue
        if (name === 'includegraphics') {
          out.push({ kind: 'graphic', from, to: end + 1, file: text.slice(start, end) })
          i = end + 1
        } else {
          // Quét tiếp bên trong để bắt công thức, chữ đậm lồng nhau
          const rest = { from, to: end + 1, inner: [start, end] as [number, number] }
          out.push(Object.hasOwn(STYLES, name)
            ? { kind: STYLES[name], ...rest }
            : { kind: 'heading', level: HEADINGS.indexOf(name), ...rest })
          i = start
        }
      }
    }
  }

  if (body < 2) return out
  return [{ kind: 'preamble', from: 0, to: body - 1 }, ...out.filter((x) => x.from >= body)]
}
