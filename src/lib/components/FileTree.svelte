<script lang="ts">
  import { tick } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import type { Node } from '../api'
  import { IMAGE, isUnder, rebase } from '../latex'
  import {
    app, askName, copyText, createEntry, deleteEntry, dropFiles, duplicateEntry, importFiles, moveEntry, openFile, openMenu,
    renameEntry, revealEntry, setMainFile, type MenuItem,
  } from '../state.svelte'
  import Icon from './Icon.svelte'

  const expanded = new SvelteSet<string>()
  let selected = $state('')
  let list: HTMLDivElement

  const rows = $derived.by(() => {
    const out: { node: Node; depth: number }[] = []
    const walk = (nodes: Node[], depth: number) => {
      for (const node of nodes) {
        out.push({ node, depth })
        if (node.dir && expanded.has(node.path)) walk(node.children, depth + 1)
      }
    }
    walk(app.tree, 0)
    return out
  })
  const current = $derived(rows.find((r) => r.node.path === selected)?.node)
  const parentOf = (path: string) => path.slice(0, path.lastIndexOf('/') + 1)
  const dirOf = (node: Node) => (node.dir ? node.path : parentOf(node.path).slice(0, -1))

  function activate(node: Node) {
    selected = node.path
    if (!node.dir) void openFile(node.path)
    else if (!expanded.delete(node.path)) expanded.add(node.path)
  }

  const base = $derived(current ? dirOf(current) : '')

  async function create(dir: boolean, parent: string) {
    const name = await askName(`${dir ? 'Thư mục' : 'File'} mới trong ${parent ? parent + '/' : 'thư mục gốc'}`)
    if (!name) return
    if (parent) expanded.add(parent)
    await createEntry(parent ? `${parent}/${name}` : name, dir)
  }

  function add(parent: string) {
    if (parent) expanded.add(parent)
    void importFiles(parent)
  }

  const exists = (path: string) => app.tree.some(function has(n: Node): boolean { return n.path === path || n.children.some(has) })

  /** Sau khi đổi tên hoặc chuyển: trạng thái mở và dòng đang chọn đi theo đường dẫn mới. */
  function follow(from: string, to: string) {
    // Thao tác lỗi thì cây giữ nguyên, không đổi gì
    if (exists(from) || !exists(to)) return
    for (const path of [...expanded]) {
      if (!isUnder(path, from)) continue
      expanded.delete(path)
      expanded.add(rebase(path, from, to))
    }
    selected = rebase(selected, from, to)
  }

  // Dòng cũ bị dựng lại nên focus rơi mất, đưa về dòng đang chọn
  async function refocus() {
    await tick()
    if (document.activeElement === document.body) list.querySelector<HTMLElement>('[role="treeitem"][tabindex="0"]')?.focus()
  }

  async function rename(node: Node) {
    const name = await askName(`Đổi tên ${node.path}`, node.name)
    if (!name || name === node.name) return
    const to = parentOf(node.path) + name
    selected = node.path
    await renameEntry(node.path, to)
    follow(node.path, to)
    await refocus()
  }

  async function remove(node: Node) {
    await deleteEntry(node.path)
    await refocus()
  }

  async function duplicate(node: Node) {
    const copy = await duplicateEntry(node.path)
    if (copy) selected = copy
    await refocus()
  }

  const newItems = (dir: string): MenuItem[] => [
    { label: 'File mới', icon: 'newFile', run: () => create(false, dir) },
    { label: 'Thư mục mới', icon: 'newFolder', run: () => create(true, dir) },
    { label: 'Thêm file có sẵn', icon: 'upload', run: () => add(dir) },
  ]

  function menu(e: MouseEvent, node: Node) {
    selected = node.path
    const items: MenuItem[] = [
      { label: 'Đổi tên', icon: 'pencil', run: () => rename(node) },
      { label: 'Nhân bản', icon: 'copy', run: () => duplicate(node) },
      { label: 'Sao chép đường dẫn', icon: 'link', run: () => copyText(node.path) },
    ]
    items.push({ label: 'Mở trong Explorer', icon: 'external', run: () => revealEntry(node.path) })
    if (!node.dir && /\.tex$/i.test(node.path) && node.path !== app.project?.main)
      items.push({ label: 'Đặt làm file chính', icon: 'star', run: () => setMainFile(node.path) })
    items.push(null, ...newItems(dirOf(node)), null, { label: 'Xoá', icon: 'trash', danger: true, run: () => remove(node) })
    openMenu(e, node.name, items)
  }

  // Kiểu riêng, không dùng text/plain để khung soạn thảo không chèn đường dẫn vào văn bản
  const DRAG = 'application/x-muctex'
  let dragging = ''
  /** Thư mục đang được kéo vào, '' là gốc, null là không có */
  let over = $state<string | null>(null)
  let hovered = ''
  let timer: ReturnType<typeof setTimeout>

  function leave() {
    clearTimeout(timer)
    over = null
    hovered = ''
  }

  const rowOf = (e: Event) => (e.target as Element).closest<HTMLElement>('[role="treeitem"]')

  function dragover(e: DragEvent) {
    const types = e.dataTransfer!.types
    const files = types.includes('Files')
    if (!files && !types.includes(DRAG)) return
    const row = rowOf(e)
    const path = row?.dataset.path ?? ''
    if (path !== hovered) {
      hovered = path
      clearTimeout(timer)
      if (row?.ariaExpanded === 'false') timer = setTimeout(() => expanded.add(path), 600)
    }
    const dir = row?.dataset.dir ?? ''
    // Không nhận khi thả xong cũng chẳng đổi gì: thư mục đang chứa nó, hoặc chính nó
    if (!files && (dir === parentOf(dragging).slice(0, -1) || isUnder(dir, dragging))) return void (over = null)
    e.preventDefault()
    e.dataTransfer!.dropEffect = files ? 'copy' : 'move'
    over = dir
  }

  async function drop(e: DragEvent) {
    const data = e.dataTransfer!
    const from = data.getData(DRAG)
    const dir = rowOf(e)?.dataset.dir ?? ''
    leave()
    if (!from && !data.types.includes('Files')) return
    e.preventDefault()
    if (dir) expanded.add(dir)
    if (!from) return void dropFiles([...data.files], dir)
    const name = from.slice(from.lastIndexOf('/') + 1)
    const to = dir ? `${dir}/${name}` : name
    await moveEntry(from, dir)
    if (exists(to) && !exists(from)) selected = from
    follow(from, to)
  }

  function keys(e: KeyboardEvent, node: Node, i: number) {
    // Phím bấm trên nút "…" là của nút đó
    if (e.target !== e.currentTarget) return
    const items = list.querySelectorAll<HTMLElement>('[role="treeitem"]')
    const move = (n: number) => {
      const row = rows[n]
      if (!row) return
      selected = row.node.path
      items[n].focus()
    }
    if (e.key === 'ArrowDown') move(i + 1)
    else if (e.key === 'ArrowUp') move(i - 1)
    else if (e.key === 'Home') move(0)
    else if (e.key === 'End') move(rows.length - 1)
    else if (e.key === 'ArrowRight' && node.dir) {
      if (expanded.has(node.path)) move(i + 1)
      else expanded.add(node.path)
    } else if (e.key === 'ArrowLeft') {
      if (!expanded.delete(node.path)) move(rows.findIndex((r) => r.node.path + '/' === parentOf(node.path)))
    } else if (e.key === 'Enter' || e.key === ' ') activate(node)
    else if (e.key === 'F2') void rename(node)
    else if (e.key === 'Delete') void remove(node)
    else return
    e.preventDefault()
  }
</script>

<div class="files" role="presentation" data-drop ondragover={dragover} ondrop={drop}
  ondragleave={(e) => !e.currentTarget.contains(e.relatedTarget as globalThis.Node | null) && leave()}>
  <div class="head">
    <strong>{app.project?.name}</strong>
    <button class="icon" aria-label="File mới" title="File mới" onclick={() => create(false, base)}><Icon name="newFile" /></button>
    <button class="icon" aria-label="Thêm file có sẵn" title="Thêm file có sẵn (ảnh, .bib...)" onclick={() => add(base)}><Icon name="upload" /></button>
    <button class="icon" aria-label="Thư mục mới" title="Thư mục mới" onclick={() => create(true, base)}><Icon name="newFolder" /></button>
  </div>

  <div bind:this={list} class={['tree', over === '' && 'target']} role="tree" tabindex="-1" aria-label="Cây file"
    oncontextmenu={(e) => openMenu(e, 'Thư mục gốc', newItems(''))}>
    {#each rows as { node, depth }, i (node.path)}
      {const stop = $derived(current ? selected === node.path : i === 0)}
      <div role="treeitem" class={[selected === node.path && 'selected', app.active?.path === node.path && 'open', over === node.path && 'target']}
        tabindex={stop ? 0 : -1} data-path={node.path} data-dir={dirOf(node)} draggable="true"
        aria-level={depth + 1} aria-selected={selected === node.path}
        aria-expanded={node.dir ? expanded.has(node.path) : undefined}
        style:padding-left="{8 + depth * 14}px" title={node.path}
        onclick={() => activate(node)} onkeydown={(e) => keys(e, node, i)} oncontextmenu={(e) => menu(e, node)}
        ondragstart={(e) => { dragging = node.path; e.dataTransfer!.setData(DRAG, node.path); e.dataTransfer!.effectAllowed = 'move' }}
        ondragend={leave}>
        <span class={['chevron', expanded.has(node.path) && 'down']}>{#if node.dir}<Icon name="chevron" />{/if}</span>
        <Icon name={node.dir ? 'folder' : IMAGE.test(node.path) ? 'image' : 'file'} />
        <span class="name">{node.name}</span>
        {#if node.path === app.project?.main}<span class="badge">chính</span>{/if}
        <button class="icon more" tabindex={stop ? 0 : -1} aria-label="Tuỳ chọn cho {node.name}" title="Tuỳ chọn" aria-haspopup="menu"
          onclick={(e) => menu(e, node)}><Icon name="more" /></button>
      </div>
    {/each}
  </div>
</div>

<style>
  /* Khung bọc nằm ở Sidebar: kéo nó cao hết bảng để vùng trống nhận được thả và chuột phải */
  :global(#side-panel > div:has(> .files)) { height: 100%; }
  .files { display: flex; flex-direction: column; min-height: 100%; }
  .head { display: flex; align-items: center; gap: 2px; margin-bottom: 4px; }
  .head strong { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tree { flex: 1; padding-bottom: 32px; border-radius: 6px; }
  [role='treeitem'] { display: flex; align-items: center; gap: 6px; padding: 3px 4px 3px 8px; border-radius: 6px; cursor: pointer; white-space: nowrap; user-select: none; }
  [role='treeitem'] > :global(svg) { flex: none; }
  [role='treeitem']:hover, .selected { background: var(--hover); }
  .open { background: var(--accent-soft); color: var(--accent-text); }
  .target { background: var(--hover); outline: 1px dashed var(--muted); outline-offset: -1px; }
  .chevron { display: grid; width: 14px; flex: none; }
  .chevron :global(svg) { width: 14px; }
  .down { transform: rotate(90deg); }
  .name { flex: 1; overflow: hidden; text-overflow: ellipsis; }
  .badge { font-size: 12px; color: var(--accent-text); }
  .more { flex: none; min-width: 24px; padding: 1px 3px; opacity: 0; }
  [role='treeitem']:hover .more, [role='treeitem']:focus-within .more, .selected .more { opacity: 1; }
</style>
