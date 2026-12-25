<script lang="ts">
  import { app } from '../state.svelte'

  let dialog: HTMLDialogElement
  const prompt = app.prompt!
  let value = $state(prompt.value)

  $effect(() => dialog.showModal())

  function close() {
    prompt.done(dialog.returnValue === 'ok' ? value.trim() : null)
    app.prompt = null
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-labelledby="name-title">
  <form onsubmit={(e) => { e.preventDefault(); dialog.close('ok') }}>
    <h2 id="name-title">{prompt.title}</h2>
    <label>Tên <input bind:value required /></label>
    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Huỷ</button>
      <button class="primary">Đồng ý</button>
    </div>
  </form>
</dialog>
