<script lang="ts">
  import type { Component } from 'svelte'
  import { app } from '../state.svelte'
  import FileTree from './FileTree.svelte'
  import Icon, { type IconName } from './Icon.svelte'
  import Outline from './Outline.svelte'
  import Search from './Search.svelte'
  import Symbols from './Symbols.svelte'
  import { arrowTabs } from '../dom'

  const TABS: [string, IconName, Component<any, any, any>][] = [
    ['File', 'folder', FileTree], ['Mục lục', 'outline', Outline], ['Tìm', 'search', Search], ['Ký hiệu', 'omega', Symbols],
  ]
  let current = $state(0)
</script>

<nav aria-label="Cột trái">
  <div class="tabs" role="tablist" tabindex="-1" onkeydown={arrowTabs}>
    {#each TABS as [label, icon], i (label)}
      <button class="icon" role="tab" id="side-{i}" aria-controls="side-panel" aria-selected={current === i}
        tabindex={current === i ? 0 : -1} aria-label={label} title={label} onclick={() => (current = i)}><Icon name={icon} /></button>
    {/each}
  </div>
  <div class="body" id="side-panel" role="tabpanel" aria-labelledby="side-{current}">
    {#key app.project?.root}
      <!-- Giữ nguyên từng bảng để không mất từ khoá tìm kiếm khi đổi tab -->
      {#each TABS as [label, , Panel], i (label)}
        <div hidden={current !== i}><Panel /></div>
      {/each}
    {/key}
  </div>
</nav>

<style>
  nav { display: flex; flex-direction: column; min-height: 0; background: var(--panel); }
  .tabs { display: flex; justify-content: space-around; padding: 6px; border-bottom: 1px solid var(--border); }
  .tabs [aria-selected='true'] { background: var(--accent-soft); color: var(--accent-text); }
  .body { flex: 1; overflow: auto; padding: 8px; }
  /* Cao hết bảng để vùng trống dưới cây file nhận được thả và chuột phải */
  .body > div { height: 100%; }
</style>
