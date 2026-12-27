/** '' là thứ tự mở gần đây; dấu - là giảm dần */
export type Sort = '' | 'name' | '-name' | 'modified' | '-modified'
type Row = { root: string; name: string; modified?: number | null }

export const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replaceAll('đ', 'd')

export const matches = (row: Row, query: string) => fold(`${row.name}\n${row.root}`).includes(fold(query.trim()))

/** Bấm tiêu đề cột: chiều chính, chiều ngược, rồi về thứ tự mở gần đây */
export function nextSort(sort: Sort, key: 'name' | 'modified'): Sort {
  const cycle: Sort[] = key === 'name' ? ['name', '-name', ''] : ['-modified', 'modified', '']
  return cycle[(cycle.indexOf(sort) + 1) % 3]
}

const collator = new Intl.Collator('vi', { numeric: true })

export function sortRows<T extends Row>(rows: T[], sort: Sort): T[] {
  if (!sort) return rows
  const dir = sort.startsWith('-') ? -1 : 1
  return [...rows].sort((a, b) => {
    if (sort.endsWith('name')) return dir * collator.compare(a.name, b.name)
    // Chưa rõ ngày sửa thì luôn nằm cuối
    if (a.modified == null || b.modified == null) return Number(a.modified == null) - Number(b.modified == null)
    return dir * (a.modified - b.modified)
  })
}

export function ago(time: number, now: number) {
  const minutes = Math.floor((now - time) / 60000)
  if (minutes < 1) return 'Vừa xong'
  if (minutes < 60) return `${minutes} phút trước`
  const date = new Date(time)
  const day = new Date(now)
  if (date.toDateString() === day.toDateString()) return `${Math.floor(minutes / 60)} giờ trước`
  day.setDate(day.getDate() - 1)
  if (date.toDateString() === day.toDateString()) return 'Hôm qua'
  return date.toLocaleDateString('vi-VN', { day: '2-digit', month: '2-digit', year: 'numeric' })
}
