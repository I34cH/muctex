<script lang="ts">
  import { setDiagnostics } from '@codemirror/lint'
  import { EditorState } from '@codemirror/state'
  import { EditorView } from '@codemirror/view'
  import { untrack } from 'svelte'
  import { format, visual, type Format } from '../codemirror'
  import { arrowTabs } from '../dom'
  import { app, closeTab, copyText, editing, editor, forward, openMenu, revealEntry, setVisual, type Tab } from '../state.svelte'
  import { IMAGE } from '../latex'
  import { visualMode } from '../visual-mode'
  import Icon, { type IconName } from './Icon.svelte'
  import ImageView from './ImageView.svelte'

  const TOOLS: [Format, IconName, string][] = [
    ['bold', 'bold', 'Đậm (Ctrl+B)'], ['italic', 'italic', 'Nghiêng (Ctrl+I)'], ['heading', 'heading', 'Đề mục'],
    ['math', 'math', 'Công thức trong dòng'], ['display', 'display', 'Công thức riêng dòng'], ['fraction', 'fraction', 'Phân số'],
    ['itemize', 'itemize', 'Danh sách chấm'], ['enumerate', 'enumerate', 'Danh sách số'], ['table', 'table', 'Bảng'],
    ['figure', 'figure', 'Hình'],
  ]

  let host: HTMLDivElement
  let strip: HTMLDivElement
  let shown: Tab | null = null

  async function closeOthers(keep: Tab) {
    app.active = keep
    for (const tab of app.tabs.filter((x) => x !== keep)) await closeTab(tab)
  }

  const tabMenu = (e: MouseEvent, tab: Tab) =>
    openMenu(e, tab.path, [
      { label: 'Đóng', icon: 'close', run: () => closeTab(tab) },
      { label: 'Đóng các tab khác', disabled: app.tabs.length < 2, run: () => closeOthers(tab) },
      { label: 'Sao chép đường dẫn', icon: 'link', run: () => copyText(tab.path) },
      { label: 'Mở trong Explorer', icon: 'external', run: () => revealEntry(tab.path) },
    ])

  $effect(() => {
    if (app.active) strip.querySelector('.tab.active')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  })

  // Lấy chỗ cuộn trước khi khung bị ẩn (tab ảnh), ẩn rồi thì đọc ra 0
  $effect.pre(() => {
    const tab = app.active
    untrack(() => {
      if (shown && tab !== shown && editor.view) shown.scroll = editor.view.scrollSnapshot()
    })
  })

  $effect(() => {
    editor.view = new EditorView({ parent: host })
    return () => {
      editor.view?.destroy()
      editor.view = null
      shown = null
    }
  })

  $effect(() => {
    const tab = app.active
    const jump = app.jump
    const view = editor.view!
    untrack(() => {
      // Tab ảnh: để khung rỗng, có chèn nhầm (bảng ký hiệu) cũng không sửa vào file đang ẩn
      const text = tab && !tab.image ? tab : null
      if (text !== shown) {
        shown = text
        view.setState(text?.state ?? EditorState.create())
        if (text?.scroll) view.dispatch({ effects: text.scroll })
      }
      if (text && jump?.tab === text) {
        app.jump = null
        const pos = view.state.doc.line(Math.min(Math.max(jump.line, 1), view.state.doc.lines)).from
        view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: 'center' }) })
        view.focus()
      }
    })
  })

  $effect(() => {
    const tab = app.active
    if (!tab || tab.image) return
    const wanted = app.visual && /\.tex$/i.test(tab.path) ? visualMode : []
    untrack(() => {
      const view = editor.view!
      if (visual.get(view.state) !== wanted) view.dispatch({ effects: visual.reconfigure(wanted) })
    })
  })

  $effect(() => {
    const tab = app.active
    const all = app.result?.diagnostics ?? []
    if (!tab || tab.image) return
    const path = tab.path
    untrack(() => {
      const view = editor.view!
      const doc = view.state.doc
      const list = all
        .filter((d) => d.line && d.file?.replace(/^\.\//, '') === path)
        .map((d) => {
          const line = doc.line(Math.min(Math.max(d.line!, 1), doc.lines))
          return { from: line.from, to: line.to, severity: d.level, message: d.message }
        })
      view.dispatch(setDiagnostics(view.state, list))
    })
  })
</script>

<div bind:this={strip} class="tabs" role="tablist" tabindex="-1" aria-label="File đang mở" onkeydown={arrowTabs}>
  {#each app.tabs as tab (tab)}
    <div class={['tab', app.active === tab && 'active']} role="presentation" oncontextmenu={(e) => tabMenu(e, tab)}>
      <button role="tab" aria-selected={app.active === tab} tabindex={app.active === tab ? 0 : -1} title={tab.path}
        onclick={() => (app.active = tab)} onauxclick={(e) => e.button === 1 && closeTab(tab)}>
        <Icon name={IMAGE.test(tab.path) ? 'figure' : 'file'} />{tab.path.split('/').pop()}{#if tab.dirty}<span role="img" aria-label="chưa lưu"> •</span>{/if}
      </button>
      <button class="icon" aria-label="Đóng {tab.path}" title="Đóng {tab.path}" onclick={() => closeTab(tab)}><Icon name="close" /></button>
    </div>
  {/each}
</div>

<div class="tools" role="toolbar" aria-label="Chèn nhanh" hidden={!!app.active?.image}>
  {#each TOOLS as [kind, icon, label] (kind)}
    <button class="icon" aria-label={label} title={label} disabled={!editing()} onclick={() => format(editor.view!, kind)}><Icon name={icon} /></button>
  {/each}
  <button class="icon" aria-label="Nhảy tới PDF (Ctrl+Alt+J)" title="Nhảy tới PDF (Ctrl+Alt+J)" disabled={!editing() || !app.pdf} onclick={forward}><Icon name="target" /></button>
  <div class="mode" role="group" aria-label="Chế độ soạn thảo">
    <button aria-pressed={!app.visual} title="Xem mã nguồn" onclick={() => setVisual(false)}>Code</button>
    <button aria-pressed={app.visual} title="Xem trực quan (chỉ với file .tex)" onclick={() => setVisual(true)}>Visual</button>
  </div>
</div>

{#if !app.active}<p class="muted empty">Chọn một file ở cột trái để soạn thảo.</p>{/if}
{#if app.active?.image}<ImageView tab={app.active} />{/if}
<div class="cm" bind:this={host} hidden={!editing()}></div>

<style>
  .tabs { display: flex; overflow-x: auto; scrollbar-width: thin; min-height: 38px; flex: none; border-bottom: 1px solid var(--border); }
  .tab { display: flex; align-items: center; border-right: 1px solid var(--border); border-top: 2px solid transparent; white-space: nowrap; }
  .tab [role='tab'] :global(svg) { width: 15px; }
  .tab.active { border-top-color: var(--accent); background: var(--surface); }
  .tools { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px 8px; border-bottom: 1px solid var(--border); }
  .mode { display: flex; margin-left: auto; padding: 2px; border-radius: 8px; background: var(--hover); }
  .mode button { padding: 2px 10px; }
  .mode [aria-pressed='true'] { background: var(--surface); font-weight: 600; }
  .cm { flex: 1; min-height: 0; overflow: hidden; }
  .empty { flex: 1; padding: 16px; margin: 0; }
</style>
