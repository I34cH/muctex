<script lang="ts">
  import type { Diagnostic } from '../api'
  import { app, openFile } from '../state.svelte'

  let open = $state(true)
  let raw = $state(false)

  const list = $derived([...(app.result?.diagnostics ?? [])].sort((a, b) => Number(a.level !== 'error') - Number(b.level !== 'error')))

  function jump(d: Diagnostic) {
    const file = d.file?.replace(/^\.\//, '') ?? app.project?.main
    if (file) void openFile(file, d.line)
  }
</script>

<section aria-label="Bảng lỗi">
  <div class="head">
    <button aria-expanded={open} onclick={() => (open = !open)}>{open ? '▾' : '▸'} Vấn đề ({list.length})</button>
    {#if open && app.result}
      <button aria-pressed={raw} onclick={() => (raw = !raw)}>Log gốc</button>
    {/if}
  </div>
  {#if open}
    <div class="body">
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
  section { border-top: 1px solid var(--border); background: var(--panel); flex: none; }
  .head { display: flex; justify-content: space-between; padding: 2px 6px; }
  .body { max-height: 28vh; overflow: auto; padding: 0 8px 6px; }
  pre { margin: 0; font-size: 12px; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .error { color: var(--danger); font-weight: 600; }
  .warning { color: var(--warn); font-weight: 600; }
</style>
