<script lang="ts">
  import { categoryLabel, formatHz } from "../format";
  import type { LogicalDeviceInfo, OverviewDeviceCard } from "../types";

  let {
    devices,
    cards,
    onOpenInspector,
  }: {
    devices: LogicalDeviceInfo[];
    cards: Map<string, OverviewDeviceCard>;
    onOpenInspector: (deviceId: string) => void;
  } = $props();

  let visibleDevices = $derived(
    devices
      .filter((d) => d.isInputDevice && !d.isHidden)
      .map((dev) => ({ dev, card: cards.get(dev.id) })),
  );
</script>

<section class="overview-wrap">
  <div class="ov-header">
    <div>
      <h1>Multi-Device Overview</h1>
      <p>Live simultaneous monitor for all visible input devices. Click any card to inspect.</p>
    </div>
    <span class="badge mono">{visibleDevices.length} active devices</span>
  </div>

  <div class="ov-grid">
    {#each visibleDevices as item (item.dev.id)}
      <button
        type="button"
        class={item.card?.active ? "ov-card active" : "ov-card"}
        onclick={() => onOpenInspector(item.dev.id)}
      >
        <div class="card-top">
          <span class={item.card?.active ? "pulse active" : "pulse"}></span>
          <span class="card-name" title={item.dev.displayName}>
            {item.dev.displayName}
          </span>
          {#if item.card && item.card.pollingHz > 0.5}
            <span class="badge emerald mono">{formatHz(item.card.pollingHz)}</span>
          {:else}
            <span class="badge mono">0 Hz</span>
          {/if}
        </div>

        <div class="card-meta">
          <span>{item.dev.manufacturer}</span>
          <span class="mono">{item.dev.vidHex}:{item.dev.pidHex}</span>
          <span class="badge">{categoryLabel(item.dev.category)}</span>
          {#if item.dev.isMock}
            <span class="badge amber">DEMO</span>
          {/if}
        </div>

        {#if item.card && item.card.axes.length > 0}
          <div class="mini-axes">
            {#each item.card.axes as axis (axis.name)}
              <div class="mini-axis">
                <span class="a-name">{axis.name}</span>
                <div class="a-track">
                  {#if axis.bipolar}
                    <div
                      class="a-fill"
                      style={`left: ${Math.min(50, (axis.normalized * 0.5 + 0.5) * 100)}%; width: ${Math.abs(axis.normalized) * 50}%`}
                    ></div>
                  {:else}
                    <div
                      class="a-fill"
                      style={`left: 0%; width: ${Math.max(0, Math.min(100, axis.normalized * 100))}%`}
                    ></div>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        {/if}

        {#if item.card && item.card.activeKeys.length > 0}
          <div class="chip-row">
            {#each item.card.activeKeys as keyLabel (keyLabel)}
              <span class="chip cyan mono">{keyLabel}</span>
            {/each}
          </div>
        {/if}

        {#if item.card && item.card.buttonsPressed.length > 0}
          <div class="chip-row">
            {#each item.card.buttonsPressed as btn (btn)}
              <span class="chip cyan mono">B{btn}</span>
            {/each}
          </div>
        {/if}

        {#if item.card && item.card.mouseVelocityPxS !== null && item.card.mouseVelocityPxS > 0}
          <div class="vel-row mono">
            Sensor speed: {Math.round(item.card.mouseVelocityPxS)} px/s
          </div>
        {/if}

        <div class="card-foot mono">
          <span>{(item.card?.totalPackets ?? 0).toLocaleString()} pkts</span>
          <span class="open-hint">Open Inspector →</span>
        </div>
      </button>
    {/each}
  </div>
</section>

<style>
  .overview-wrap {
    height: 100%;
    overflow-y: auto;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .ov-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .ov-header h1 {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
  }

  .ov-header p {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }

  .ov-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 12px;
  }

  .ov-card {
    text-align: left;
    padding: 13px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-subtle);
    background: var(--bg-panel);
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 9px;
    transition: border-color 0.12s ease, background 0.12s ease;
  }

  .ov-card:hover {
    background: var(--bg-elevated);
    border-color: var(--accent-cyan);
  }

  .ov-card.active {
    border-color: rgba(16, 185, 129, 0.55);
  }

  .card-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .pulse {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--border-strong);
    flex-shrink: 0;
  }

  .pulse.active {
    background: var(--accent-emerald);
    box-shadow: 0 0 8px rgba(16, 185, 129, 0.85);
  }

  .card-name {
    font-size: 13.5px;
    font-weight: 700;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .card-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 11px;
    color: var(--text-muted);
  }

  .mini-axes {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px 10px;
  }

  .mini-axis {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10.5px;
  }

  .a-name {
    width: 54px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .a-track {
    position: relative;
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .a-fill {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--accent-cyan);
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .chip {
    padding: 2px 7px;
    border-radius: 4px;
    font-size: 10.5px;
    font-weight: 600;
    background: var(--accent-cyan-dim);
    border: 1px solid rgba(34, 211, 238, 0.45);
    color: var(--accent-cyan);
  }

  .vel-row {
    font-size: 11px;
    color: var(--text-secondary);
  }

  .card-foot {
    margin-top: auto;
    padding-top: 6px;
    border-top: 1px solid rgba(31, 41, 61, 0.6);
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .open-hint {
    color: var(--accent-cyan);
  }
</style>
