/** Phím mũi tên trên role="tablist": chuyển focus và chọn tab. */
export function arrowTabs(e: KeyboardEvent) {
  const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0
  if (!step) return
  const tabs = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[role="tab"]')]
  const i = tabs.indexOf(e.target as HTMLElement)
  if (i < 0) return
  e.preventDefault()
  const next = tabs[(i + step + tabs.length) % tabs.length]
  next.focus()
  next.click()
}
