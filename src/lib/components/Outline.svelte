<script lang="ts">
  import { outline } from '../latex'
  import { app } from '../state.svelte'

  // version đổi mỗi lần sửa; state của CodeMirror không reactive
  const headings = $derived(app.active && app.active.version >= 0 ? outline(app.active.state.doc.toString()) : [])
</script>

{#each headings as h (h.line + ':' + h.level + h.title)}
  <button class="row" style:padding-left="{8 + h.level * 10}px" onclick={() => (app.jump = { tab: app.active!, line: h.line })}>
    {h.title || '(không tên)'}
  </button>
{:else}
  <p class="muted">File đang mở chưa có đề mục.</p>
{/each}
