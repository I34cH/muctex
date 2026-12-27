<script lang="ts">
  import * as api from '../api'
  import type { ProjectInfo } from '../api'
  import { ago, matches, nextSort, sortRows, type Sort } from '../projects'
  import { app, deleteProject, duplicateProject, exportZip, forgetProject, importZip, load, openMenu, openPath, pickProject, renameProject, revealProject, store, type MenuItem, type Recent } from '../state.svelte'
  import Icon, { type IconName } from './Icon.svelte'

  let infos = $state.raw<Record<string, ProjectInfo>>({})
  let now = $state(Date.now())
  let focused = $state(0)
  let query = $state('')
  let sort = $state(load<Sort>('sort', ''))

  $effect(() => {
    void focused
    const roots = app.recent.map((r) => r.root)
    let stale = false
    api.projectInfos(roots).then(
      (list) => {
        if (stale) return
        infos = Object.fromEntries(list.map((i) => [i.root, i]))
        now = Date.now()
      },
      (e) => stale || (app.error = String(e)),
    )
    return () => (stale = true)
  })

  const rows = $derived(sortRows(app.recent.map((r) => ({ ...r, exists: infos[r.root]?.exists ?? true, modified: infos[r.root]?.modified })), sort))
  const shown = $derived(rows.filter((r) => matches(r, query)))

  function sortBy(key: 'name' | 'modified') {
    sort = nextSort(sort, key)
    store('sort', sort)
  }

  type Row = Recent & { exists: boolean }
  const forget = (r: Row): MenuItem => ({ label: 'Bỏ khỏi danh sách', icon: 'close', run: () => forgetProject(r.root) })

  function menu(e: MouseEvent, r: Row) {
    openMenu(e, r.name, r.exists ? [
      { label: 'Mở', icon: 'folder', run: () => openPath(r.root) },
      { label: 'Đổi tên', icon: 'pencil', run: () => renameProject(r.root) },
      { label: 'Nhân bản', icon: 'copy', run: () => duplicateProject(r.root) },
      { label: 'Tải về .zip', icon: 'download', run: () => exportZip(r.root) },
      { label: 'Mở trong Explorer', icon: 'external', run: () => revealProject(r.root) },
      null,
      forget(r),
      { label: 'Chuyển vào thùng rác', icon: 'trash', danger: true, run: () => deleteProject(r.root) },
    ] : [forget(r)])
  }
</script>

<svelte:window onfocus={() => focused++} />

{#snippet starts(kind: string)}
  <button class={kind} onclick={pickProject}><Icon name="folder" />Mở thư mục</button>
  <button class={kind} onclick={importZip}><Icon name="upload" />Nhập file .zip</button>
{/snippet}

{#snippet action(label: string, icon: IconName, name: string, run: (e: MouseEvent) => unknown)}
  <button class="icon" aria-label="{label}: {name}" title={label} onclick={run}><Icon name={icon} /></button>
{/snippet}

{#snippet heading(key: 'name' | 'modified', label: string)}
  <th class={key} aria-sort={sort === key ? 'ascending' : sort === `-${key}` ? 'descending' : undefined}>
    <button onclick={() => sortBy(key)}>
      {label}
      {#if sort.endsWith(key)}<span class={['arrow', { up: !sort.startsWith('-') }]}><Icon name="chevron" /></span>{/if}
    </button>
  </th>
{/snippet}

<!-- inert khi đang mở/nhập dự án: không cho bắt đầu thao tác thứ hai -->
<main inert={app.busy} aria-busy={app.busy}>
  <nav aria-label="Trang chủ">
    <div class="brand"><img src="/favicon.svg" alt="" width="32" height="32" />MucTeX</div>
    <button class="primary" onclick={() => (app.newDialog = true)}><Icon name="plus" />Dự án mới</button>
    {@render starts('side')}
    <p class="tex muted">{app.tex ? (app.tex.latexmk ? (app.tex.version ?? 'Đã có TeX') : 'Chưa có TeX') : ''}</p>
  </nav>

  <section aria-labelledby="projects-title">
    <header>
      <h1 id="projects-title">Dự án {#if app.recent.length}<span class="muted">{app.recent.length}</span>{/if}</h1>
      {#if app.recent.length}
        <input type="search" bind:value={query} placeholder="Tìm theo tên hoặc đường dẫn" aria-label="Tìm dự án" />
      {/if}
    </header>

    {#if !app.recent.length}
      <div class="empty">
        <p class="muted">Chưa có dự án nào. Tạo dự án mới, mở thư mục có sẵn, hoặc nhập file .zip tải từ Overleaf.</p>
        <div>
          <button class="outline" onclick={() => (app.newDialog = true)}><Icon name="plus" />Dự án mới</button>
          {@render starts('outline')}
        </div>
      </div>
    {:else}
      <div class="scroll">
        <table>
          <thead>
            <tr>
              {@render heading('name', 'Tên')}
              {@render heading('modified', 'Sửa lần cuối')}
              <th class="actions"><span class="hidden">Thao tác</span></th>
            </tr>
          </thead>
          <tbody>
            {#each shown as r (r.root)}
              <tr class={{ gone: !r.exists }} oncontextmenu={(e) => menu(e, r)}>
                <td>
                  {#if r.exists}
                    <button class="open" onclick={() => openPath(r.root)}>{r.name}</button>
                  {:else}
                    <span class="open">{r.name}</span>
                  {/if}
                  <div class="path muted" title={r.root}><bdi dir="ltr">{r.root}</bdi></div>
                </td>
                <td class="muted">
                  {#if !r.exists}
                    Không còn thư mục
                  {:else if r.modified != null}
                    <span title={new Date(r.modified).toLocaleString('vi-VN')}>{ago(r.modified, now)}</span>
                  {/if}
                </td>
                <td class="actions">
                  {#if r.exists}
                    {@render action('Nhân bản', 'copy', r.name, () => duplicateProject(r.root))}
                    {@render action('Tải về .zip', 'download', r.name, () => exportZip(r.root))}
                    {@render action('Chuyển vào thùng rác', 'trash', r.name, () => deleteProject(r.root))}
                    {@render action('Thao tác khác', 'more', r.name, (e) => menu(e, r))}
                  {:else}
                    {@render action('Bỏ khỏi danh sách', 'close', r.name, () => forgetProject(r.root))}
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if !shown.length}<p class="none muted" role="status">Không có dự án nào khớp “{query.trim()}”.</p>{/if}
      </div>
    {/if}
  </section>
</main>

<style>
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 220px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 14px 12px; overflow: auto; background: var(--panel); border-right: 1px solid var(--border); }
  .brand { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; font-size: 16px; font-weight: 600; }
  nav .primary { margin-bottom: 8px; padding-block: 7px; }
  nav :global(.side) { justify-content: flex-start; gap: 10px; }
  .tex { margin: auto 0 0; padding-top: 12px; font-size: 12px; overflow-wrap: anywhere; }

  section { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 20px 10px; }
  h1 { margin: 0; font-size: 18px; }
  h1 span { margin-left: 4px; font-size: 14px; font-weight: 400; }
  input { width: min(300px, 55%); }

  .empty { padding: 4px 20px; }
  .empty div { display: flex; flex-wrap: wrap; gap: 8px; }

  .scroll { flex: 1; overflow: auto; padding: 0 20px 20px; }
  table { width: 100%; table-layout: fixed; border-collapse: collapse; }
  th { position: sticky; top: 0; z-index: 1; padding: 2px 8px; background: var(--surface); box-shadow: inset 0 -1px var(--border); text-align: left; font-size: 13px; font-weight: 600; }
  th button { margin-left: -8px; padding: 4px 8px; gap: 2px; }
  th.modified { width: 150px; }
  th.actions { width: 150px; }
  .arrow { display: inline-flex; transform: rotate(90deg); }
  .arrow.up { transform: rotate(-90deg); }
  .arrow :global(svg) { width: 14px; height: 14px; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  td { padding: 6px 8px; border-bottom: 1px solid var(--border); }
  tbody tr:hover { background: var(--panel); }
  td.actions { padding-inline: 0; text-align: right; white-space: nowrap; }
  .actions button { vertical-align: middle; }
  /* dấu ba chấm của Icon quá mảnh ở cỡ này */
  .actions [title='Thao tác khác'] :global(svg) { stroke-width: 3; }
  .open:focus-visible { outline-offset: 2px; }
  .open { display: block; max-width: 100%; padding: 0; border: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; text-align: left; }
  button.open:hover { background: none; text-decoration: underline; }
  /* rtl để dấu … nằm ở đầu đường dẫn; bdi giữ chữ đúng chiều */
  .path { direction: rtl; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; }
  .gone td:not(.actions) { opacity: 0.6; }
  .none { padding: 0 8px; }
</style>
