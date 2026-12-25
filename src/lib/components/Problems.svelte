<script lang="ts">
  import type { Diagnostic } from '../api'
  import { app, load, openFile, store } from '../state.svelte'

  let open = $state(true)
  let raw = $state(false)
  let height = $state(load('problems', Math.round(innerHeight * 0.28)))
  let body = $state<HTMLDivElement>()

  const MIN = 48
  const max = () => Math.max(MIN, Math.round(innerHeight * 0.7))

  function resize(h: number) {
    // Kéo xuống sát đáy thì gập lại, kéo lên thì mở ra
    open = h >= MIN / 2
    if (open) store('problems', (height = Math.round(Math.max(MIN, Math.min(max(), h)))))
  }

  function drag(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement
    const start = e.clientY + (open ? body!.offsetHeight : 0)
    el.setPointerCapture(e.pointerId)
    el.onpointermove = (m) => resize(start - m.clientY)
    el.onlostpointercapture = () => (el.onpointermove = null)
  }

  function arrows(e: KeyboardEvent) {
    const step = e.key === 'ArrowUp' ? 24 : e.key === 'ArrowDown' ? -24 : 0
    if (!step) return
    e.preventDefault()
    if (!open) open = step > 0
    else if (height + step < MIN) open = false
    else resize(height + step)
  }

  const list = $derived([...(app.result?.diagnostics ?? [])].sort((a, b) => Number(a.level !== 'error') - Number(b.level !== 'error')))

  function jump(d: Diagnostic) {
    const file = d.file?.replace(/^\.\//, '') ?? app.project?.main
    if (file) void openFile(file, d.line)
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (separator kéo được là widget) -->
<div class="separator" role="separator" tabindex="0" aria-orientation="horizontal" aria-label="Chiều cao khung Vấn đề"
  aria-valuenow={open ? height : 0} aria-valuemin={0} aria-valuemax={max()} onpointerdown={drag} onkeydown={arrows}></div>
<section aria-label="Bảng lỗi">
  <div class="head">
    <button aria-expanded={open} onclick={() => (open = !open)}>{open ? '▾' : '▸'} Vấn đề ({list.length})</button>
    {#if open && app.result}
      <button aria-pressed={raw} onclick={() => (raw = !raw)}>Log gốc</button>
    {/if}
  </div>
  {#if open}
    <div class="body" bind:this={body} style:height="{height}px">
      {#if raw && app.result}
        <pre>{app.result.log}</pre>
      {:else}
        {#each list as d, i (i)}
          <button class="row" onclick={() => jump(d)}>
            <span class={d.level}>{d.level === 'error' ? 'Lỗi' : 'Cảnh báo'}</span>
            {d.message}
            {#if d.file}<span class="muted">{d.file}{d.line ? `:${d.line}` : ''}</span>{/if}
          </button>
        {:else}
          <p class="muted">{app.result ? 'Không có lỗi hay cảnh báo.' : 'Chưa biên dịch.'}</p>
        {/each}
      {/if}
    </div>
  {/if}
</section>

<style>
  .separator { flex: none; height: 5px; padding: 2px 0; cursor: row-resize; background: var(--border); background-clip: content-box; touch-action: none; }
  .separator:hover, .separator:focus-visible { background-color: var(--accent); }
  section { background: var(--panel); flex: none; }
  .head { display: flex; justify-content: space-between; padding: 2px 6px; }
  .body { box-sizing: border-box; max-height: 70vh; overflow: auto; padding: 0 8px 6px; }
  pre { margin: 0; font-size: 12px; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .error { color: var(--danger); font-weight: 600; }
  .warning { color: var(--warn); font-weight: 600; }
</style>
