<script lang="ts">
  import * as api from '../api'
  import { app, openFile, saveAll } from '../state.svelte'

  let query = $state('')
  let hits = $state.raw<api.Hit[]>([])
  let note = $state('')
  let seq = 0
  let timer: ReturnType<typeof setTimeout>

  function input() {
    clearTimeout(timer)
    const id = ++seq
    hits = []
    note = query ? 'Đang tìm…' : ''
    if (!query) return
    timer = setTimeout(async () => {
      try {
        // Backend tìm trên đĩa nên phải lưu trước
        await saveAll()
        const found = await api.search(query)
        if (id !== seq) return
        hits = found
        note = found.length ? `${found.length} kết quả` : 'Không tìm thấy.'
      } catch (e) {
        if (id === seq) {
          note = ''
          app.error = String(e)
        }
      }
    }, 250)
  }
</script>

<input type="search" aria-label="Tìm trong dự án" placeholder="Tìm trong dự án" bind:value={query} oninput={input} />
<p class="muted" aria-live="polite">{note}</p>
{#each hits as hit, i (i)}
  <button class="row" onclick={() => openFile(hit.path, hit.line)}>
    <span class="muted">{hit.path}:{hit.line}</span><br />{hit.text}
  </button>
{/each}

<style>
  input { width: 100%; }
</style>
