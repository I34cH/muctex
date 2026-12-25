// Chạy: node src/lib/latex.test.mjs
import assert from 'node:assert/strict'
import { outline, rebase, seconds, stripComment } from './latex.ts'

assert.deepEqual(outline('%\\section{ẩn}\n\\chapter*{Mở \\textbf{đầu}} % x\r\n\\section[ngắn]{Dài}'), [
  { level: 1, title: 'Mở \\textbf{đầu}', line: 2 },
  { level: 2, title: 'Dài', line: 3 },
])
assert.equal(stripComment('50\\% giảm % bỏ'), '50\\% giảm ')
assert.equal(stripComment('a\\\\% bỏ'), 'a\\\\')
assert.equal(rebase('a/b/c.tex', 'a', 'z'), 'z/b/c.tex')
assert.equal(rebase('ab/c.tex', 'a', 'z'), 'ab/c.tex')
assert.equal(seconds(3350), '3,35')
console.log('ok')
