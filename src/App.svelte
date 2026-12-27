<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { ask } from '@tauri-apps/plugin-dialog'
  import { onMount } from 'svelte'
  import Editor from './lib/components/Editor.svelte'
  import Menu from './lib/components/Menu.svelte'
  import NameDialog from './lib/components/NameDialog.svelte'
  import NewProjectDialog from './lib/components/NewProjectDialog.svelte'
  import PdfView from './lib/components/PdfView.svelte'
  import Problems from './lib/components/Problems.svelte'
  import Sidebar from './lib/components/Sidebar.svelte'
  import TopBar from './lib/components/TopBar.svelte'
  import Projects from './lib/components/Projects.svelte'
  import { app, cancel, checkTex, compile, forward, saveAll, store, syncDisk } from './lib/state.svelte'

  const saved = (() => {
    try {
      return JSON.parse(localStorage.getItem('muctex.layout') ?? 'null')
    } catch {
      return null
    }
  })()
  let left = $state<number>(saved?.left ?? 240)
  let right = $state<number>(saved?.right ?? Math.round(innerWidth * 0.4))
  let sidebar = $state<boolean>(saved?.sidebar ?? true)

  $effect(() => store('layout', { left, right, sidebar }))

  type Side = 'left' | 'right'
  const limits = (side: Side): [number, number] => (side === 'left' ? [160, 480] : [240, Math.max(240, innerWidth - 400)])

  function resize(side: Side, width: number) {
    const [min, max] = limits(side)
    const w = Math.round(Math.max(min, Math.min(max, width)))
    if (side === 'left') left = w
    else right = w
  }

  function drag(e: PointerEvent, side: Side) {
    const el = e.currentTarget as HTMLElement
    el.setPointerCapture(e.pointerId)
    el.onpointermove = (m) => resize(side, side === 'left' ? m.clientX : innerWidth - m.clientX)
    el.onlostpointercapture = () => (el.onpointermove = null)
  }

  function arrows(e: KeyboardEvent, side: Side) {
    const step = e.key === 'ArrowRight' ? 16 : e.key === 'ArrowLeft' ? -16 : 0
    if (!step) return
    e.preventDefault()
    resize(side, side === 'left' ? left + step : right - step)
  }

  function shortcuts(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey
    const key = e.key.toLowerCase()
    // Tải lại trang sẽ mất phần chưa kịp tự lưu
    if (key === 'f5' || (mod && key === 'r')) e.preventDefault()
    else if (mod && !e.altKey && key === 's') {
      e.preventDefault()
      if (!app.project) return
      // Đang biên dịch dở thì compile() phải đợi, còn lưu thì không
      void saveAll()
      void compile()
    } else if (mod && e.altKey && e.code === 'KeyJ') {
      e.preventDefault()
      void forward()
    }
  }

  // Thả file ngoài cây thư mục: WebView sẽ rời app để mở file, còn khung soạn thảo sẽ chèn nội dung nhị phân
  function blockDrop(e: DragEvent) {
    if (!e.dataTransfer?.types.includes('Files') || (e.target as Element).closest?.('[data-drop]')) return
    e.preventDefault()
    e.stopPropagation()
    e.dataTransfer.dropEffect = 'none'
  }

  onMount(() => {
    void checkTex()
    let closing = false
    let unlisten: (() => void) | undefined
    try {
      const win = getCurrentWindow()
      void win.onCloseRequested(async (event) => {
        event.preventDefault()
        if (closing) return
        closing = true
        try {
          const ok = await saveAll()
          if (ok || (await ask(`Có file chưa lưu được. ${app.error}\nVẫn đóng và bỏ thay đổi?`, { kind: 'warning', okLabel: 'Vẫn đóng', cancelLabel: 'Quay lại' }))) {
            if (app.compiling) await cancel()
            await win.destroy()
          }
        } catch (e) {
          app.error = String(e)
        } finally {
          closing = false
        }
      }).then((u) => (unlisten = u), (e) => (app.error = String(e)))
    } catch (e) {
      app.error = String(e)
    }
    return () => unlisten?.()
  })
</script>

<svelte:window onfocus={syncDisk} ondragovercapture={blockDrop} ondropcapture={blockDrop} onkeydown={shortcuts} onbeforeunload={(e) => app.tabs.some((t) => t.dirty) && e.preventDefault()} />

{#snippet separator(side: Side, value: number)}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (separator kéo được là widget) -->
  <div class="separator" role="separator" tabindex="0" aria-orientation="vertical" aria-label={side === 'left' ? 'Độ rộng cột trái' : 'Độ rộng khung PDF'}
    aria-valuenow={value} aria-valuemin={limits(side)[0]} aria-valuemax={limits(side)[1]}
    onpointerdown={(e) => drag(e, side)} onkeydown={(e) => arrows(e, side)}></div>
{/snippet}

{#if app.project}<TopBar {sidebar} toggle={() => (sidebar = !sidebar)} />{/if}

{#if app.tex && !app.tex.latexmk}
  <div class="notice" role="alert">
    <span>Chưa tìm thấy latexmk. MucTeX cần một bộ TeX cài trên máy để biên dịch: hãy cài <strong>TinyTeX</strong> (gọn nhẹ) hoặc <strong>TeX Live</strong> (đầy đủ), rồi kiểm tra lại.</span>
    <button class="outline" onclick={checkTex}>Kiểm tra lại</button>
  </div>
{/if}
{#if app.error}
  <div class="notice error" role="alert">
    <span>{app.error}</span>
    <button onclick={() => (app.error = '')}>Đóng</button>
  </div>
{/if}

{#if app.project}
  <!-- inert khi đang đổi dự án: gõ lúc này sẽ mất -->
  <main inert={app.busy} style:grid-template-columns="{sidebar ? `${left}px 5px ` : ''}minmax(300px, 1fr) 5px minmax(0, {right}px)">
    {#if sidebar}
      <Sidebar />
      {@render separator('left', left)}
    {/if}
    <div class="column"><Editor /><Problems /></div>
    {@render separator('right', right)}
    <div class="column"><PdfView /></div>
  </main>
{:else}
  <Projects />
{/if}

{#if app.newDialog}<NewProjectDialog />{/if}
{#if app.prompt}<NameDialog />{/if}
{#if app.menu}{#key app.menu}<Menu />{/key}{/if}

<style>
  main { flex: 1; min-height: 0; display: grid; grid-template-rows: minmax(0, 1fr); }
  .column { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .separator { cursor: col-resize; background: var(--border); background-clip: content-box; padding: 0 2px; touch-action: none; }
  .separator:hover, .separator:focus-visible { background-color: var(--accent); }
</style>
