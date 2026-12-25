// Chạy: node src/lib/latex.test.mjs
import assert from 'node:assert/strict'
import { changed, IMAGE, outline, rebase, seconds, stripComment } from './latex.ts'

assert.deepEqual(outline('%\\section{ẩn}\n\\chapter*{Mở \\textbf{đầu}} % x\r\n\\section[ngắn]{Dài}'), [
  { level: 1, title: 'Mở \\textbf{đầu}', line: 2 },
  { level: 2, title: 'Dài', line: 3 },
])
assert.equal(stripComment('50\\% giảm % bỏ'), '50\\% giảm ')
assert.equal(stripComment('a\\\\% bỏ'), 'a\\\\')
assert.equal(rebase('a/b/c.tex', 'a', 'z'), 'z/b/c.tex')
assert.equal(rebase('ab/c.tex', 'a', 'z'), 'ab/c.tex')
assert.equal(seconds(3350), '3,35')
for (const [a, b] of [['abc', 'abXc'], ['aa', 'a'], ['a', 'aaa'], ['', 'x'], ['x', ''], ['một hai', 'một ba hai'], ['x', 'x']]) {
  const c = changed(a, b)
  assert.equal(a.slice(0, c.from) + c.insert + a.slice(c.to), b)
}
assert.deepEqual(changed('abc', 'abXc'), { from: 2, to: 2, insert: 'X' })
assert.ok(IMAGE.test('img/Ảnh 1.PNG') && IMAGE.test('a.pdf') && !IMAGE.test('png.tex') && !IMAGE.test('a.eps'))
console.log('ok')
