<script lang="ts">
  import type { ResetScope } from "../types";

  let {
    buttonCount,
    pressed,
    latched,
    pressCounts,
    onReset,
  }: {
    buttonCount: number;
    pressed: number[];
    latched: number[];
    pressCounts: number[];
    onReset: (scope: ResetScope) => void;
  } = $props();

  let pressedSet = $derived(new Set(pressed));
  let latchedSet = $derived(new Set(latched));
  let dense = $derived(buttonCount > 32);
  let indices = $derived(Array.from({ length: buttonCount }, (_, i) => i + 1));
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">
      Buttons ({pressed.length} active · {latched.length}/{buttonCount} tested)
    </h2>
    <button
      type="button"
      class="btn btn-ghost"
      onclick={() => onReset("latchedButtons")}
    >
      Clear Tested
    </button>
  </div>

  <div class="btn-grid" class:dense>
    {#each indices as btn (btn)}
      {@const isPressed = pressedSet.has(btn)}
      {@const isLatched = latchedSet.has(btn)}
      {@const count = pressCounts[btn - 1] ?? 0}
      <div
        class="btn-cell mono"
        class:pressed={isPressed}
        class:latched={isLatched && !isPressed}
        title={`Button ${btn} — ${count} press${count === 1 ? "" : "es"}`}
      >
        {btn}
      </div>
    {/each}
  </div>
</section>

<style>
  .btn-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(40px, 1fr));
    gap: 5px;
  }

  .btn-grid.dense {
    grid-template-columns: repeat(auto-fill, minmax(30px, 1fr));
    gap: 4px;
  }

  .btn-cell {
    height: 32px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    transition: background 0.06s ease, border-color 0.06s ease, color 0.06s ease;
  }

  .dense .btn-cell {
    height: 26px;
    font-size: 10px;
  }

  .btn-cell.latched {
    border-color: rgba(16, 185, 129, 0.55);
    background: rgba(16, 185, 129, 0.08);
    color: var(--accent-emerald);
  }

  .btn-cell.pressed {
    border-color: var(--accent-cyan);
    background: var(--accent-cyan);
    color: #041016;
    box-shadow: 0 0 10px rgba(34, 211, 238, 0.55);
  }
</style>
