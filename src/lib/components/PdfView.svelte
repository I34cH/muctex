<script lang="ts">
  import * as pdfjs from 'pdfjs-dist'
  import { untrack } from 'svelte'
  import type { PdfPos } from '../api'
  import { app, installMissing, inverse } from '../state.svelte'
  import Icon from './Icon.svelte'

  pdfjs.GlobalWorkerOptions.workerSrc = new URL('pdfjs-dist/build/pdf.worker.min.mjs', import.meta.url).toString()

  type Page = { div: HTMLDivElement; w: number; h: number; scale: number; seq: number; visible: boolean; task?: pdfjs.RenderTask }
  type Doc = { loading: pdfjs.PDFDocumentLoadingTask; pdf: pdfjs.PDFDocumentProxy; pages: Page[] }

  const PAD = 16
  const GAP = 12

  let box: HTMLDivElement
  let doc: Doc | null = null
  let observer: IntersectionObserver
  let loadSeq = 0
  let repaintTimer: ReturnType<typeof setTimeout>

  let zoom = $state<number | 'fit'>('fit')
  let scale = $state(1)
  let count = $state(0)
  let current = $state(1)

  const fitScale = (pages: Page[]) =>
    Math.max(0.2, Math.min(4, (box.clientWidth - 2 * PAD) / Math.max(...pages.map((p) => p.w))))

  function size(p: Page) {
    p.div.style.width = `${p.w * scale}px`
    p.div.style.height = `${p.h * scale}px`
  }

  async function paint(d: Doc, p: Page) {
    if (p.scale === scale) return
    const s = (p.scale = scale)
    const seq = ++p.seq
    p.task?.cancel()
    try {
      const page = await d.pdf.getPage(d.pages.indexOf(p) + 1)
      if (seq !== p.seq) return
      const viewport = page.getViewport({ scale: s * devicePixelRatio })
      const canvas = document.createElement('canvas')
      canvas.width = Math.floor(viewport.width)
      canvas.height = Math.floor(viewport.height)
      p.task = page.render({ canvas, viewport })
      await p.task.promise
      if (seq !== p.seq) return
      p.div.querySelector('canvas')?.remove()
      p.div.prepend(canvas)
    } catch (e) {
      if (seq !== p.seq || (e as Error).name === 'RenderingCancelledException') return
      p.scale = 0
      app.error = `Không hiển thị được PDF: ${e}`
    }
  }

  function release(p: Page) {
    p.task?.cancel()
    p.seq++
    p.scale = 0
    p.div.querySelector('canvas')?.remove()
  }

  function observe(d: Doc) {
    observer?.disconnect()
    observer = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          const p = d.pages.find((x) => x.div === e.target)
          if (!p) continue
          p.visible = e.isIntersecting
          if (p.visible) void paint(d, p)
          else release(p)
        }
      },
      { root: box, rootMargin: '100% 0px' },
    )
    d.pages.forEach((p) => observer.observe(p.div))
  }

  function discard(d: Doc | null) {
    if (!d) return
    d.pages.forEach(release)
    void d.loading.destroy()
  }

  async function show(data: ArrayBuffer) {
    const id = ++loadSeq
    const loading = pdfjs.getDocument({ data: new Uint8Array(data.slice(0)) })
    try {
      const pdf = await loading.promise
      const pages: Page[] = []
      for (let i = 1; i <= pdf.numPages; i++) {
        const { width, height } = (await pdf.getPage(i)).getViewport({ scale: 1 })
        const div = document.createElement('div')
        div.className = 'page'
        div.dataset.page = String(i)
        pages.push({ div, w: width, h: height, scale: 0, seq: 0, visible: false })
      }
      if (id !== loadSeq) return void loading.destroy()
      const next = { loading, pdf, pages }
      scale = zoom === 'fit' ? fitScale(pages) : zoom
      pages.forEach(size)
      // Vẽ xong các trang đang nhìn thấy rồi mới thay, để không nháy trắng
      let top = PAD
      const ready: Promise<void>[] = []
      for (const p of pages) {
        const bottom = top + p.h * scale
        if (bottom > box.scrollTop && top < box.scrollTop + box.clientHeight) ready.push(paint(next, p))
        top = bottom + GAP
      }
      await Promise.all(ready)
      if (id !== loadSeq) return discard(next)
      const { scrollTop, scrollLeft } = box
      pages.forEach(size) // khung có thể đã đổi cỡ trong lúc vẽ
      box.querySelectorAll<HTMLElement>('.flash').forEach((m) => pages[Number(m.parentElement!.dataset.page) - 1]?.div.append(m))
      box.replaceChildren(...pages.map((p) => p.div))
      box.scrollTo(scrollLeft, scrollTop)
      discard(doc)
      doc = next
      count = pages.length
      observe(next)
      scrolled()
    } catch (e) {
      void loading.destroy()
      if (id === loadSeq) app.error = `Không đọc được PDF: ${e}`
    }
  }

  function clear() {
    loadSeq++
    observer?.disconnect()
    discard(doc)
    doc = null
    count = 0
    box.replaceChildren()
  }

  function rescale() {
    if (!doc) return
    const next = zoom === 'fit' ? fitScale(doc.pages) : zoom
    if (next === scale) return
    const ratio = next / scale
    const top = box.scrollTop
    scale = next
    doc.pages.forEach(size)
    box.scrollTop = top * ratio
    clearTimeout(repaintTimer)
    repaintTimer = setTimeout(() => doc?.pages.forEach((p) => p.visible && void paint(doc!, p)), 150)
  }

  function setZoom(value: number | 'fit') {
    zoom = value === 'fit' ? value : Math.max(0.3, Math.min(4, value))
    rescale()
  }

  function scrolled() {
    const middle = box.scrollTop + box.clientHeight / 2
    const i = doc?.pages.findIndex((p) => p.div.offsetTop + p.div.offsetHeight >= middle) ?? -1
    current = i < 0 ? count : i + 1
  }

  function flash(pos: PdfPos) {
    const p = doc?.pages[pos.page - 1]
    if (!p) return
    box.scrollTo({ top: p.div.offsetTop + pos.y * scale - box.clientHeight / 3, left: pos.x * scale - PAD })
    const mark = document.createElement('div')
    mark.className = 'flash'
    Object.assign(mark.style, {
      left: `${pos.x * scale}px`, top: `${pos.y * scale}px`,
      width: `${Math.max(pos.w * scale, 24)}px`, height: `${Math.max(pos.h * scale, 12)}px`,
    })
    p.div.append(mark)
    setTimeout(() => mark.remove(), 1600)
  }

  function dblclick(e: MouseEvent) {
    const div = (e.target as HTMLElement).closest<HTMLElement>('.page')
    if (!div) return
    const r = div.getBoundingClientRect()
    void inverse(Number(div.dataset.page), (e.clientX - r.left) / scale, (e.clientY - r.top) / scale)
  }

  $effect(() => {
    // rAF: đổi cỡ trang ngay trong callback sẽ gây vòng lặp ResizeObserver
    const resize = new ResizeObserver(() => requestAnimationFrame(() => zoom === 'fit' && rescale()))
    resize.observe(box)
    box.addEventListener('dblclick', dblclick)
    return () => {
      resize.disconnect()
      box.removeEventListener('dblclick', dblclick)
      clearTimeout(repaintTimer)
      clear()
    }
  })

  $effect(() => {
    const pdf = app.pdf
    untrack(() => (pdf ? void show(pdf.data) : clear()))
  })

  $effect(() => {
    const pos = app.highlight
    if (pos) untrack(() => flash(pos))
  })
</script>

<div class="bar">
  <span>{count ? `Trang ${current} / ${count}` : 'PDF'}</span>
  {#if app.result?.stale && app.pdf}<span class="stale" role="status">Đang xem bản biên dịch trước</span>{/if}
  <span class="spacer"></span>
  <button class="icon" aria-label="Thu nhỏ" title="Thu nhỏ" disabled={!count} onclick={() => setZoom(scale / 1.2)}><Icon name="minus" /></button>
  <span>{Math.round(scale * 75)}%</span>
  <button class="icon" aria-label="Phóng to" title="Phóng to" disabled={!count} onclick={() => setZoom(scale * 1.2)}><Icon name="plus" /></button>
  <button class="icon" aria-label="Vừa chiều rộng" title="Vừa chiều rộng" aria-pressed={zoom === 'fit'} disabled={!count} onclick={() => setZoom('fit')}><Icon name="fit" /></button>
</div>

<div aria-live="polite">
  {#if app.installing}
    <div class="notice">{app.installing}</div>
  {:else if app.result?.missing.length && app.result.missing.join() !== app.dismissed}
    <div class="notice">
      <span>Thiếu {app.result.missing.join(', ')}. Tải và cài đặt?</span>
      <button class="primary" onclick={installMissing}>Cài đặt</button>
      <button onclick={() => (app.dismissed = app.result!.missing.join())}>Bỏ qua</button>
    </div>
  {/if}
</div>

{#if !app.pdf}<p class="muted empty">Bấm Biên dịch (Ctrl+S) để xem PDF.</p>{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (để cuộn PDF bằng bàn phím) -->
<div class="scroll" bind:this={box} onscroll={scrolled} tabindex="0" role="region" aria-label="Bản xem PDF" hidden={!app.pdf}></div>

<style>
  .bar { display: flex; align-items: center; gap: 6px; padding: 3px 8px; min-height: 38px; border-bottom: 1px solid var(--border); white-space: nowrap; overflow: hidden; }
  .spacer { flex: 1; }
  .stale { color: var(--warn); font-weight: 600; overflow: hidden; text-overflow: ellipsis; }
  .empty { padding: 16px; }
  .scroll { position: relative; flex: 1; min-height: 0; overflow: auto; scrollbar-gutter: stable; padding: 16px; background: var(--desk); }
  .scroll :global(.page) { position: relative; margin: 0 auto 12px; background: #fff; box-shadow: 0 1px 6px rgb(0 0 0 / 0.18); }
  .scroll :global(canvas) { display: block; width: 100%; height: 100%; }
  .scroll :global(.flash) { position: absolute; background: rgb(250 204 21 / 0.45); outline: 2px solid #b91c1c; pointer-events: none; animation: fade 1.6s forwards; }
  @keyframes -global-fade { 60% { opacity: 1; } to { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .scroll :global(.flash) { animation: none; } }
</style>
