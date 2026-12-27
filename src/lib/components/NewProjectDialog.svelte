<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import type { Template } from '../api'
  import { app, load, newProject, store } from '../state.svelte'

  let dialog: HTMLDialogElement
  let name = $state('')
  let parent = $state(load('parent', ''))
  let template = $state<Template>('blank')

  const templates: [Template, string, string][] = [
    ['blank', 'Trống', 'Một file main.tex để bắt đầu.'],
    ['report', 'Báo cáo', 'Báo cáo chia chương, mỗi chương một file.'],
    ['exam', 'Đề kiểm tra', 'Đề thi với câu hỏi tách theo từng phần.'],
  ]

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
    store('parent', parent)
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
    <fieldset>
      <legend>Mẫu</legend>
      {#each templates as [value, label, note] (value)}
        <label class="choice">
          <input type="radio" name="template" {value} bind:group={template} aria-describedby="note-{value}" />
          <span>{label}<span class="muted" id="note-{value}">{note}</span></span>
        </label>
      {/each}
    </fieldset>
    <div class="actions">
      <button type="button" onclick={() => dialog.close()}>Huỷ</button>
      <button class="primary" disabled={!name.trim() || !parent}>Tạo</button>
    </div>
  </form>
</dialog>

<style>
  .pick { display: flex; gap: 6px; }
  .pick input { flex: 1; min-width: 0; }
  fieldset { margin: 0 0 12px; padding: 0; border: 0; }
  legend { padding: 0; margin-bottom: 4px; }
  .choice { flex-direction: row; align-items: flex-start; gap: 8px; margin: 0; padding: 4px 0; cursor: pointer; }
  .choice input { margin: 3px 0 0; accent-color: var(--accent); }
  .choice span span { display: block; font-size: 12px; }
</style>
