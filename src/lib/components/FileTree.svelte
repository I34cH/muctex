<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity'
  import type { Node } from '../api'
  import { app, askName, createEntry, deleteEntry, importFiles, openFile, renameEntry, setMainFile } from '../state.svelte'
  import Icon from './Icon.svelte'

  const expanded = new SvelteSet<string>()
  let selected = $state('')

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

  function activate(node: Node) {
    selected = node.path
    if (!node.dir) void openFile(node.path)
    else if (!expanded.delete(node.path)) expanded.add(node.path)
  }

  const base = $derived(!current ? '' : current.dir ? current.path + '/' : parentOf(current.path))

  async function create(dir: boolean) {
    const name = await askName(`${dir ? 'Thư mục' : 'File'} mới trong ${base || 'thư mục gốc'}`)
    if (!name) return
    if (current?.dir) expanded.add(current.path)
    await createEntry(base + name, dir)
  }

  async function rename(node: Node) {
    const name = await askName(`Đổi tên ${node.path}`, node.name)
    if (!name || name === node.name) return
    const to = parentOf(node.path) + name
    if (expanded.has(node.path)) expanded.add(to)
    selected = to
    await renameEntry(node.path, to)
  }

  function keys(e: KeyboardEvent, node: Node, i: number) {
    const items = (e.currentTarget as HTMLElement).parentElement!.querySelectorAll<HTMLElement>('[role="treeitem"]')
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
    else if (e.key === 'Delete') void deleteEntry(node.path)
    else return
    e.preventDefault()
  }
</script>

<div class="head">
  <strong>{app.project?.name}</strong>
  <button class="icon" aria-label="File mới" title="File mới" onclick={() => create(false)}><Icon name="newFile" /></button>
  <button class="icon" aria-label="Thêm file có sẵn" title="Thêm file có sẵn (ảnh, .bib...)" onclick={() => importFiles(base.slice(0, -1))}><Icon name="figure" /></button>
  <button class="icon" aria-label="Thư mục mới" title="Thư mục mới" onclick={() => create(true)}><Icon name="newFolder" /></button>
</div>
<div class="head actions">
  <button class="icon" aria-label="Đổi tên (F2)" title="Đổi tên (F2)" disabled={!current} onclick={() => rename(current!)}><Icon name="pencil" /></button>
  <button class="icon" aria-label="Xoá vào thùng rác (Delete)" title="Xoá vào thùng rác (Delete)" disabled={!current} onclick={() => deleteEntry(current!.path)}><Icon name="trash" /></button>
  <button class="icon" aria-label="Đặt làm file chính" title="Đặt làm file chính"
    disabled={!current || current.dir || !/\.tex$/i.test(current.path) || current.path === app.project?.main}
    onclick={() => setMainFile(current!.path)}><Icon name="star" /></button>
</div>

<div role="tree" aria-label="Cây file">
  {#each rows as { node, depth }, i (node.path)}
    <div role="treeitem" class={[selected === node.path && 'selected', app.active?.path === node.path && 'open']}
      tabindex={(current ? selected === node.path : i === 0) ? 0 : -1}
      aria-level={depth + 1} aria-selected={selected === node.path}
      aria-expanded={node.dir ? expanded.has(node.path) : undefined}
      style:padding-left="{8 + depth * 14}px" title={node.path}
      onclick={() => activate(node)} onkeydown={(e) => keys(e, node, i)}>
      <span class={['chevron', expanded.has(node.path) && 'down']}>{#if node.dir}<Icon name="chevron" />{/if}</span>
      <Icon name={node.dir ? 'folder' : 'file'} />
      <span class="name">{node.name}</span>
      {#if node.path === app.project?.main}<span class="badge">chính</span>{/if}
    </div>
  {/each}
</div>

<style>
  .head { display: flex; align-items: center; gap: 2px; }
  .head strong { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actions { justify-content: flex-end; margin-bottom: 4px; }
  [role='treeitem'] { display: flex; align-items: center; gap: 6px; padding: 5px 8px; border-radius: 6px; cursor: pointer; white-space: nowrap; }
  [role='treeitem']:hover, .selected { background: var(--hover); }
  .open { background: var(--accent-soft); color: var(--accent-text); }
  .chevron { display: grid; width: 14px; flex: none; }
  .chevron :global(svg) { width: 14px; }
  .down { transform: rotate(90deg); }
  .name { flex: 1; overflow: hidden; text-overflow: ellipsis; }
  .badge { font-size: 12px; color: var(--accent-text); }
</style>
