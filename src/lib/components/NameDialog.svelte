<script lang="ts">
  import { app } from '../state.svelte'

  let dialog: HTMLDialogElement
  let input: HTMLInputElement
  const prompt = app.prompt!
  let value = $state(prompt.value)

  $effect(() => {
    dialog.showModal()
    // Chỉ chọn phần tên, chừa đuôi file. Đuôi phải bắt đầu bằng chữ để "v1.2" không bị cắt
    const ext = /(?<=.)\.[a-z]\w{0,7}$/i.exec(prompt.value)
    input.setSelectionRange(0, ext?.index ?? prompt.value.length)
  })

  function close() {
    prompt.done(dialog.returnValue === 'ok' ? value.trim() : null)
    app.prompt = null
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-labelledby="name-title">
  <form onsubmit={(e) => { e.preventDefault(); dialog.close('ok') }}>
    <h2 id="name-title">{prompt.title}</h2>
    <label>Tên <input bind:this={input} bind:value required /></label>
    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Huỷ</button>
      <button class="primary">Đồng ý</button>
    </div>
  </form>
</dialog>
