<script lang="ts">
  import type { Engine } from '../api'
  import { app, cancel, compile, exportPdf, pickProject, saveAll, setAuto, setEngine } from '../state.svelte'
  import { seconds } from '../latex'
  import Icon from './Icon.svelte'

  let { toggle, sidebar }: { toggle: () => void; sidebar: boolean } = $props()

  const errors = $derived(app.result?.diagnostics.filter((d) => d.level === 'error').length ?? 0)
  const status = $derived(
    app.compiling ? 'Đang biên dịch…'
    : !app.result ? ''
    : app.result.ok ? `✓ ${seconds(app.result.ms)} giây`
    : errors ? `${errors} lỗi`
    : 'Biên dịch lỗi',
  )
</script>

<header>
  <button class="icon" aria-label="Ẩn hoặc hiện cột trái" title="Ẩn hoặc hiện cột trái" aria-pressed={sidebar} onclick={toggle}><Icon name="sidebar" /></button>
  <span class="logo" role="img" aria-label="MucTeX"><Icon name="drop" /></span>
  <button aria-label="Dự án mới" title="Dự án mới" onclick={() => (app.newDialog = true)}><Icon name="newFile" /><span class="label">Mới</span></button>
  <button aria-label="Mở thư mục" title="Mở thư mục" onclick={pickProject}><Icon name="folder" /><span class="label">Mở</span></button>
  <button aria-label="Lưu tất cả" title="Lưu tất cả" disabled={!app.tabs.some((t) => t.dirty)} onclick={saveAll}><Icon name="save" /><span class="label">Lưu</span></button>

  <strong>{app.project?.name}</strong>

  <span class={['status', !app.compiling && app.result && !app.result.ok && 'bad']} aria-live="polite">{status}</span>
  <label title="Tự biên dịch sau khi ngừng gõ">
    <input type="checkbox" checked={app.auto} onchange={(e) => setAuto(e.currentTarget.checked)} />
    Tự biên dịch
  </label>
  <select aria-label="Trình biên dịch" title="Trình biên dịch. Dòng &quot;% !TEX program = …&quot; trong file chính được ưu tiên hơn lựa chọn này." value={app.engine} onchange={(e) => setEngine(e.currentTarget.value as Engine)}>
    <option value="pdflatex">pdfLaTeX</option>
    <option value="latex">LaTeX</option>
    <option value="xelatex">XeLaTeX</option>
    <option value="lualatex">LuaLaTeX</option>
  </select>
  {#if app.compiling}
    <button aria-label="Huỷ biên dịch" title="Huỷ biên dịch" onclick={cancel}><Icon name="stop" />Huỷ</button>
  {:else}
    <button aria-label="Biên dịch (Ctrl+S)" title="Biên dịch (Ctrl+S)" onclick={compile}><Icon name="play" />Biên dịch</button>
  {/if}
  <button class="primary" aria-label="Xuất PDF" title="Xuất PDF" disabled={!app.pdf} onclick={exportPdf}><Icon name="export" />Xuất PDF</button>
</header>

<style>
  header { display: flex; align-items: center; gap: 8px; padding: 10px 14px; border-bottom: 1px solid var(--border); background: var(--panel); white-space: nowrap; }
  .logo { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 8px; background: var(--accent); color: #fff; }
  strong { flex: 1; text-align: center; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  label { display: flex; align-items: center; gap: 4px; }
  input { accent-color: var(--accent); }
  .status { color: var(--ok); font-variant-numeric: tabular-nums; }
  .status.bad { color: var(--danger); }
  @media (max-width: 1100px) { .label { display: none; } }
</style>
