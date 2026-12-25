export const BINARY = /\.(png|jpe?g|gif|bmp|webp|tiff?|ico|pdf|eps|ps|zip|rar|7z|gz|tar|docx?|xlsx?|pptx?|exe|dll|ttf|otf|woff2?|mp[34])$/i

// Các loại xem trước được
export const IMAGE = /\.(png|jpe?g|gif|bmp|webp|ico|svg|pdf)$/i

/** Đoạn khác nhau nhỏ nhất giữa hai văn bản, để con trỏ và chỗ cuộn không bị nhảy. */
export function changed(old: string, next: string) {
  let from = 0
  while (from < old.length && old[from] === next[from]) from++
  let to = old.length
  let end = next.length
  while (to > from && end > from && old[to - 1] === next[end - 1]) to--, end--
  return { from, to, insert: next.slice(from, end) }
}

export const isUnder = (path: string, base: string) => path === base || path.startsWith(base + '/')
export const rebase = (path: string, from: string, to: string) => (isUnder(path, from) ? to + path.slice(from.length) : path)
export const seconds = (ms: number) => (ms / 1000).toFixed(2).replace('.', ',')

export type Heading = { level: number; title: string; line: number }
const LEVELS = ['part', 'chapter', 'section', 'subsection', 'subsubsection', 'paragraph']
const HEADING = /\\(part|chapter|section|subsection|subsubsection|paragraph)\*?\s*(?:\[[^\]]*\]\s*)?\{/g

export const stripComment = (line: string) => line.replace(/(^|[^\\])((?:\\\\)*)%.*$/, '$1$2')

export function outline(text: string): Heading[] {
  const out: Heading[] = []
  text.split(/\r?\n/).forEach((raw, i) => {
    const line = stripComment(raw)
    for (const m of line.matchAll(HEADING)) {
      const start = m.index + m[0].length
      let end = start
      for (let depth = 1; end < line.length; end++) {
        if (line[end] === '{') depth++
        else if (line[end] === '}' && --depth === 0) break
      }
      out.push({ level: LEVELS.indexOf(m[1]), title: line.slice(start, end), line: i + 1 })
    }
  })
  return out
}
