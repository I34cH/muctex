<script lang="ts">
  import { app, openPath, pickProject } from '../state.svelte'
  import Icon from './Icon.svelte'
</script>

<main>
  <span class="logo"><Icon name="drop" /></span>
  <h1>MucTeX</h1>
  <p class="muted">Soạn LaTeX ngay trên máy của bạn.</p>
  <div>
    <button class="primary" onclick={() => (app.newDialog = true)}><Icon name="newFile" />Mới</button>
    <button class="outline" onclick={pickProject}><Icon name="folder" />Mở thư mục</button>
  </div>
  {#if app.recent.length}
    <h2>Gần đây</h2>
    <ul>
      {#each app.recent as r (r.root)}
        <li><button class="row" onclick={() => openPath(r.root)}><strong>{r.name}</strong><br /><span class="muted">{r.root}</span></button></li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  main { flex: 1; overflow: auto; display: flex; flex-direction: column; align-items: center; padding: 48px 16px; }
  .logo { display: grid; place-items: center; width: 56px; height: 56px; border-radius: 14px; background: var(--accent); color: #fff; }
  .logo :global(svg) { width: 32px; height: 32px; }
  h1 { margin: 12px 0 0; }
  h2 { font-size: 15px; margin: 32px 0 8px; }
  div { display: flex; gap: 10px; }
  ul { list-style: none; margin: 0; padding: 0; width: min(480px, 100%); }
</style>
