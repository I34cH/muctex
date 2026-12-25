<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import type { Template } from '../api'
  import { app, newProject } from '../state.svelte'

  let dialog: HTMLDialogElement
  let name = $state('')
  let parent = $state('')
  let template = $state<Template>('blank')

  $effect(() => dialog.showModal())

  async function pick() {
    try {
      parent = (await open({ directory: true, title: 'Chọn thư mục chứa dự án' })) ?? parent
    } catch (e) {
      app.error = String(e)
    }
  }

  function submit(e: SubmitEvent) {
    e.preventDefault()
    if (!name.trim() || !parent) return
    app.newDialog = false
    void newProject(parent, name.trim(), template)
  }
</script>

<dialog bind:this={dialog} onclose={() => (app.newDialog = false)} aria-labelledby="new-title">
  <form onsubmit={submit}>
    <h2 id="new-title">Dự án mới</h2>
    <label>Tên dự án <input bind:value={name} required /></label>
    <label>Thư mục chứa
      <span class="pick">
        <input value={parent} readonly required placeholder="Chưa chọn" />
        <button type="button" class="outline" onclick={pick}>Chọn…</button>
      </span>
    </label>
    <label>Mẫu
      <select bind:value={template}>
        <option value="blank">Trống</option>
        <option value="report">Báo cáo</option>
        <option value="exam">Đề kiểm tra</option>
      </select>
    </label>
    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Huỷ</button>
      <button class="primary" disabled={!name.trim() || !parent}>Tạo</button>
    </div>
  </form>
</dialog>

<style>
  .pick { display: flex; gap: 6px; }
  .pick input { flex: 1; min-width: 0; }
</style>
