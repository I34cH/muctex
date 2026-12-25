<script lang="ts">
  import { app } from '../state.svelte'

  let dialog: HTMLDialogElement
  const { path, url, info } = app.image!
  let size = $state('')
  let failed = $state(false)

  $effect(() => {
    dialog.showModal()
    return () => URL.revokeObjectURL(url)
  })
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (bàn phím đã có Esc và nút Đóng; detail: bấm đúp vào cây file không được đóng ngay) -->
<dialog bind:this={dialog} onclose={() => (app.image = null)} onclick={(e) => e.target === dialog && e.detail < 2 && dialog.close()} aria-labelledby="image-title">
  <div class="view">
    {#if failed}
      <p>Ảnh bị hỏng hoặc sai định dạng nên không hiển thị được.</p>
    {:else}
      <img src={url} alt={path} onerror={() => (failed = true)}
        onload={(e) => { const i = e.currentTarget as HTMLImageElement; size = `${i.naturalWidth} × ${i.naturalHeight}` }} />
    {/if}
    <div class="foot">
      <strong id="image-title">{path}</strong>
      <span class="muted">{info || size}</span>
      <button onclick={() => dialog.close()}>Đóng</button>
    </div>
  </div>
</dialog>

<style>
  dialog { width: fit-content; max-width: 92vw; max-height: 94vh; padding: 0; }
  .view { display: grid; gap: 12px; padding: 16px; }
  /* Nền trắng như trang giấy để ảnh trong suốt vẫn nhìn rõ */
  img { display: block; margin: auto; max-width: 100%; max-height: 78vh; background: #fff; }
  .foot { display: flex; align-items: center; gap: 12px; }
  strong { flex: 1; overflow-wrap: anywhere; }
</style>
