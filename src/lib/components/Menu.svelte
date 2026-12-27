<script lang="ts">
  import { app } from '../state.svelte'
  import Icon from './Icon.svelte'

  const menu = app.menu!
  const { x, y, label, items } = menu
  let box: HTMLDivElement

  $effect(() => {
    // popover="auto" tự lo Esc, bấm ra ngoài và trả focus về chỗ cũ
    box.showPopover()
    const { width, height } = box.getBoundingClientRect()
    box.style.left = `${Math.max(4, Math.min(x, innerWidth - width - 4))}px`
    box.style.top = `${Math.max(4, Math.min(y, innerHeight - height - 4))}px`
    box.querySelector('button')?.focus()
  })

  function keys(e: KeyboardEvent) {
    const list = [...box.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')]
    const i = list.indexOf(document.activeElement as HTMLButtonElement)
    const next = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: -1 }[e.key]
    if (e.key === 'Tab') box.hidePopover()
    if (next === undefined) return
    e.preventDefault()
    list.at(next % list.length)?.focus()
  }
</script>

<div bind:this={box} popover="auto" role="menu" tabindex="-1" aria-label={label} onkeydown={keys}
  ontoggle={(e) => e.newState === 'closed' && app.menu === menu && (app.menu = null)}>
  {#each items as item, i (i)}
    {#if item}
      <button role="menuitem" tabindex="-1" class={{ danger: item.danger }} disabled={item.disabled}
        onclick={() => { box.hidePopover(); void item.run() }}>
        {#if item.icon}<Icon name={item.icon} />{/if}{item.label}
      </button>
    {:else}
      <hr />
    {/if}
  {/each}
</div>

<style>
  div { position: fixed; inset: auto; margin: 0; min-width: 200px; padding: 5px; border: 1px solid var(--border); border-radius: 10px; background: var(--panel); color: var(--text); box-shadow: 0 8px 24px rgb(0 0 0 / 0.25); }
  button { display: flex; justify-content: flex-start; gap: 10px; width: 100%; padding: 6px 10px; white-space: nowrap; }
  .danger { color: var(--danger); }
  hr { height: 1px; margin: 5px 8px; border: 0; background: var(--border); }
</style>
