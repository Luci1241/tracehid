<script lang="ts">
  import type { DeviceCategory, ResetScope } from "../types";

  let {
    deviceCategory,
    pressed,
    latched,
    pressCounts,
    onReset,
  }: {
    deviceCategory: DeviceCategory;
    pressed: number[];
    latched: number[];
    pressCounts: number[];
    onReset: (scope: ResetScope) => void;
  } = $props();

  function formatButtonLabel(btn: number, category: DeviceCategory): string {
    if (category === "mouse") {
      switch (btn) {
        case 1:
          return "Left Click (M1)";
        case 2:
          return "Right Click (M2)";
        case 3:
          return "Middle Click (M3)";
        case 4:
          return "Back (M4)";
        case 5:
          return "Forward (M5)";
        default:
          return `Mouse Button ${btn}`;
      }
    }
    return `Button ${btn}`;
  }

  let activeItems = $derived(
    pressed.map((btn) => ({
      btn,
      label: formatButtonLabel(btn, deviceCategory),
      count: pressCounts[btn - 1] ?? 0,
    })),
  );

  let seenItems = $derived(
    latched
      .slice()
      .sort((a, b) => a - b)
      .map((btn) => ({
        btn,
        label: formatButtonLabel(btn, deviceCategory),
        count: pressCounts[btn - 1] ?? 0,
        isPressed: pressed.includes(btn),
      })),
  );
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">
      Live Buttons ({activeItems.length} pressed · {seenItems.length} seen)
    </h2>
    {#if seenItems.length > 0}
      <button
        type="button"
        class="btn btn-ghost"
        onclick={() => onReset("latchedButtons")}
      >
        Clear History
      </button>
    {/if}
  </div>

  {#if activeItems.length > 0}
    <div class="active-stage">
      {#each activeItems as item (item.btn)}
        <div class="active-pill mono">
          <span class="dot"></span>
          <span class="label">{item.label}</span>
          {#if item.count > 0}
            <span class="count">×{item.count}</span>
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div class="idle-stage">
      No buttons pressed — press any button on the device to inspect it live.
    </div>
  {/if}

  {#if seenItems.length > 0}
    <div class="seen-block">
      <div class="seen-label">Seen this session</div>
      <div class="seen-row">
        {#each seenItems as item (item.btn)}
          <div
            class={item.isPressed ? "seen-chip mono active" : "seen-chip mono"}
            title={`${item.label} — pressed ${item.count} time${item.count === 1 ? "" : "s"}`}
          >
            <span>{item.label}</span>
            <span class="chip-count">×{item.count}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</section>

<style>
  .active-stage {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-canvas);
    border: 1px solid rgba(34, 211, 238, 0.35);
    min-height: 48px;
    align-items: center;
  }

  .active-pill {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 12px;
    border-radius: var(--radius-sm);
    background: var(--accent-cyan);
    color: #041016;
    font-weight: 700;
    font-size: 12.5px;
    box-shadow: 0 0 12px rgba(34, 211, 238, 0.45);
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #041016;
  }

  .count {
    font-size: 10.5px;
    opacity: 0.78;
  }

  .idle-stage {
    padding: 11px 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    color: var(--text-muted);
    font-size: 12px;
  }

  .seen-block {
    margin-top: 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .seen-label {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    font-weight: 600;
  }

  .seen-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .seen-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
    border: 1px solid rgba(16, 185, 129, 0.45);
    background: rgba(16, 185, 129, 0.08);
    color: var(--accent-emerald);
  }

  .seen-chip.active {
    border-color: var(--accent-cyan);
    background: var(--accent-cyan-dim);
    color: var(--accent-cyan);
  }

  .chip-count {
    font-size: 10px;
    opacity: 0.8;
  }
</style>
