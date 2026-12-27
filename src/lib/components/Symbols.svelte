<script lang="ts">
  import { insert } from '../codemirror'
  import { editing, editor } from '../state.svelte'

  const pairs = (s: string) => s.split(' ').map((p) => p.split(':') as [string, string])
  const GROUPS = [
    ['Chữ Hy Lạp', pairs('α:alpha β:beta γ:gamma δ:delta ε:varepsilon ζ:zeta η:eta θ:theta ι:iota κ:kappa λ:lambda μ:mu ν:nu ξ:xi π:pi ρ:rho σ:sigma τ:tau υ:upsilon φ:varphi χ:chi ψ:psi ω:omega Γ:Gamma Δ:Delta Θ:Theta Λ:Lambda Ξ:Xi Π:Pi Σ:Sigma Φ:Phi Ψ:Psi Ω:Omega')],
    ['Toán tử', pairs('±:pm ∓:mp ×:times ÷:div ⋅:cdot ∘:circ ∑:sum ∏:prod ∫:int ∮:oint ∂:partial ∇:nabla √:sqrt{} ∞:infty')],
    ['Quan hệ', pairs('≤:leq ≥:geq ≠:neq ≈:approx ≡:equiv ∼:sim ≅:cong ∝:propto ⊥:perp ∥:parallel ≪:ll ≫:gg')],
    ['Mũi tên', pairs('→:to ←:leftarrow ↔:leftrightarrow ⇒:Rightarrow ⇐:Leftarrow ⇔:Leftrightarrow ↦:mapsto ↑:uparrow ↓:downarrow ⟶:longrightarrow')],
    ['Tập hợp và lôgic', pairs('∈:in ∉:notin ⊂:subset ⊆:subseteq ⊃:supset ∪:cup ∩:cap ∖:setminus ∅:emptyset ∀:forall ∃:exists ¬:neg ∧:wedge ∨:vee')],
  ] as const
</script>

<p class="muted">Lệnh toán, dùng trong $…$.</p>
{#each GROUPS as [title, symbols] (title)}
  <h3>{title}</h3>
  <div>
    {#each symbols as [char, name] (name)}
      <button class="icon" aria-label="Chèn \{name}" title="\{name}" disabled={!editing()}
        onclick={() => editor.view && insert(editor.view, '\\' + name)}>{char}</button>
    {/each}
  </div>
{/each}

<style>
  h3 { font-size: 13px; margin: 12px 0 4px; }
  div { display: grid; grid-template-columns: repeat(auto-fill, minmax(32px, 1fr)); gap: 2px; }
  button { font-size: 17px; }
</style>
