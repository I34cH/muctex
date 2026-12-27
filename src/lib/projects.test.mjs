// Chạy: node src/lib/projects.test.mjs
import assert from 'node:assert/strict'
import { ago, matches, nextSort, sortRows } from './projects.ts'

const row = { root: 'D:\\Bài tập\\Đề thi', name: 'Đề thi' }
for (const q of ['de THI', 'đề', 'bai tap', ' ', 'Đề thi'.normalize('NFD')]) assert.ok(matches(row, q), q)
assert.ok(!matches(row, 'luan van'))

const rows = [{ name: 'Bài 10', modified: 1 }, { name: 'Đề', modified: null }, { name: 'Bài 2', modified: 3 }, { name: 'Em', modified: 2 }]
const names = (sort) => sortRows(rows, sort).map((r) => r.name)
assert.deepEqual(names(''), ['Bài 10', 'Đề', 'Bài 2', 'Em'])
assert.deepEqual(names('name'), ['Bài 2', 'Bài 10', 'Đề', 'Em'])
assert.deepEqual(names('-name'), ['Em', 'Đề', 'Bài 10', 'Bài 2'])
assert.deepEqual(names('-modified'), ['Bài 2', 'Em', 'Bài 10', 'Đề'])
assert.deepEqual(names('modified'), ['Bài 10', 'Em', 'Bài 2', 'Đề'])

assert.equal(nextSort('', 'name'), 'name')
assert.equal(nextSort('-name', 'name'), '')
assert.equal(nextSort('name', 'modified'), '-modified')
assert.equal(nextSort('modified', 'modified'), '')

const now = new Date(2026, 2, 10, 15, 0).getTime()
const at = (...d) => ago(new Date(2026, ...d).getTime(), now)
assert.equal(ago(now + 5000, now), 'Vừa xong')
assert.equal(at(2, 10, 14, 55), '5 phút trước')
assert.equal(at(2, 10, 9, 0), '6 giờ trước')
assert.equal(at(2, 9, 23, 0), 'Hôm qua')
assert.equal(at(2, 8, 23, 0), '08/03/2026')
console.log('ok')
