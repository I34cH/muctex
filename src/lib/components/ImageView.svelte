<script lang="ts">
  import { revealEntry, showPage, type Tab } from '../state.svelte'
  import Icon from './Icon.svelte'

  let { tab }: { tab: Tab } = $props()
  const image = $derived(tab.image!)

  // Nhớ kèm url để đổi tab hay đổi trang là tự quên kích thước và lỗi cũ
  let size = $state({ url: '', text: '' })
  let failed = $state('')
  const broken = $derived(failed === image.url)

  const go = (page: number) => page >= 1 && page <= image.pages && showPage(tab, page)
  const measure = (img: HTMLImageElement) => (size = { url: image.url, text: `${img.naturalWidth} × ${img.naturalHeight} px` })
</script>

<div class="bar">
  {#if image.pages > 1}
    <button class="icon" aria-label="Trang trước" title="Trang trước" aria-disabled={image.page <= 1} onclick={() => go(image.page - 1)}><Icon name="left" /></button>
    <span aria-live="polite">Trang {image.page} / {image.pages}</span>
    <button class="icon" aria-label="Trang sau" title="Trang sau" aria-disabled={image.page >= image.pages} onclick={() => go(image.page + 1)}><Icon name="right" /></button>
  {:else if size.url === image.url && !broken}
    <span class="muted">{size.text}</span>
  {/if}
  <button class="outline reveal" onclick={() => revealEntry(tab.path)}><Icon name="external" />Mở trong Explorer</button>
</div>

<div class="stage">
  {#if broken}
    <p class="muted" role="alert">Ảnh bị hỏng hoặc sai định dạng nên không hiển thị được.</p>
  {:else}
    <img src={image.url} alt={tab.path}
      onload={(e) => measure(e.currentTarget as HTMLImageElement)}
      onerror={() => (failed = image.url)} />
  {/if}
</div>

<style>
  .bar { display: flex; align-items: center; gap: 6px; flex: none; padding: 4px 8px; border-bottom: 1px solid var(--border); font-variant-numeric: tabular-nums; }
  .reveal { margin-left: auto; white-space: nowrap; }
  .bar > span { white-space: nowrap; }
  [aria-disabled='true'] { opacity: 0.4; cursor: default; }
  /* Lề nằm ở khung ngoài để 100cqw/100cqh là đúng phần còn lại */
  .stage { flex: 1; min-height: 0; border: 16px solid var(--desk); background: var(--desk); container-type: size; display: flex; align-items: center; justify-content: center; }
  img { display: block; flex: none; max-width: 100cqw; max-height: 100cqh; background: #fff; }
  p { max-width: 100cqw; margin: 0; }
</style>
