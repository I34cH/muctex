/// <reference types="node" />
import assert from 'node:assert/strict'
import { test } from 'node:test'
// @ts-ignore Node cần đuôi .ts, tsconfig của giao diện thì không cho
import { scan } from './visual.ts'

const run = (s: string) =>
  scan(s).map((c: any) => [c.kind, s.slice(c.from, c.to), ...(c.inner ? [s.slice(...(c.inner as [number, number]))] : [])])

test('ngoặc lồng nhau và tiếng Việt', () => {
  assert.deepEqual(run('\\section*{Phần \\textbf{một {hai}} cuối}'), [
    ['heading', '\\section*{Phần \\textbf{một {hai}} cuối}', 'Phần \\textbf{một {hai}} cuối'],
    ['bold', '\\textbf{một {hai}}', 'một {hai}'],
  ])
})

test('$ và % đã thoát, chú thích', () => {
  assert.deepEqual(run('giá \\$5 và 50\\% $x\\$y$ % $bỏ$ \\textbf{bỏ}'), [['math', '$x\\$y$']])
  assert.deepEqual(run('a\\\\$b$'), [['math', '$b$']])
})

test('các kiểu công thức', () => {
  assert.deepEqual(run('\\(a\\) \\[b\\\\[2pt] c\\] $$d$$').map((x: string[]) => x[1]), ['\\(a\\)', '\\[b\\\\[2pt] c\\]', '$$d$$'])
  const [eq] = scan('\\begin{align}a&=1\\label{x}\\end{align}') as any[]
  assert.equal(eq.tex, '\\begin{align*}a&=1\\end{align*}')
})

test('verbatim bị bỏ qua', () => {
  assert.deepEqual(run('\\begin{verbatim}\n$x$ \\section{a}\n\\end{verbatim}\n\\verb|$y$| z'), [])
})

test('công thức chưa đóng giữ nguyên mã', () => {
  assert.deepEqual(run('$chưa đóng\n\nđoạn sau $ok$'), [['math', '$ok$']])
  assert.deepEqual(run('\\[x \\textbf{a\n\n}'), [])
})

test('phần khai báo, danh sách, hình', () => {
  const s = '\\newcommand{\\a}{$}\n\\begin{document}\n\\begin{enumerate}\n\\item Một\n\\item Hai\n\\end{enumerate}\n\\includegraphics[width=2cm]{hình/a.png}'
  const all = scan(s) as any[]
  assert.deepEqual(all.map((c) => c.kind), ['preamble', 'dim', 'dim', 'item', 'item', 'dim', 'graphic'])
  assert.equal(s.slice(0, all[0].to), '\\newcommand{\\a}{$}')
  assert.deepEqual([all[3].label, all[4].label, all[6].file], ['1.', '2.', 'hình/a.png'])
})
