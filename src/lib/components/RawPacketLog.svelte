<script lang="ts">
  import { formatUs } from "../format";
  import type { RawPacketEntry, ResetScope } from "../types";

  let {
    packets,
    enabled,
    onToggleEnabled,
    onReset,
  }: {
    packets: RawPacketEntry[];
    enabled: boolean;
    onToggleEnabled: (enabled: boolean) => void;
    onReset: (scope: ResetScope) => void;
  } = $props();

  let paused = $state(false);
  let frozen: RawPacketEntry[] = [];

  $effect(() => {
    if (!paused) frozen = packets;
  });

  let rows = $derived((paused ? frozen : packets).slice(-80).reverse());
</script>

<section class="panel raw-panel">
  <div class="panel-header" style="margin-bottom: {enabled ? '10px' : '0'}">
    <div class="left">
      <h2 class="panel-title">Raw HID Packet Log</h2>
      <span class="badge mono">{enabled ? `${packets.length} buffered` : "Disabled (0 overhead)"}</span>
    </div>
    <div class="controls">
      {#if enabled}
        <button
          type="button"
          class="btn btn-ghost"
          onclick={() => (paused = !paused)}
        >
          {paused ? "Resume" : "Pause"}
        </button>
        <button
          type="button"
          class="btn btn-ghost"
          onclick={() => onReset("rawLog")}
        >
          Clear
        </button>
      {/if}
      <button
        type="button"
        class="btn"
        class:active={enabled}
        onclick={() => onToggleEnabled(!enabled)}
      >
        {enabled ? "Hide Log" : "Enable Raw Log"}
      </button>
    </div>
  </div>

  {#if enabled}
    <div class="log-scroll">
      <table>
        <thead>
          <tr>
            <th>Seq</th>
            <th>Δ Interval</th>
            <th>Interface</th>
            <th>Len</th>
            <th>Payload / Event</th>
          </tr>
        </thead>
        <tbody class="mono">
          {#if rows.length === 0}
            <tr>
              <td colspan="5" class="empty">Waiting for packets…</td>
            </tr>
          {:else}
            {#each rows as pkt (pkt.seq)}
              <tr>
                <td class="muted">#{pkt.seq}</td>
                <td class="delta">{formatUs(pkt.deltaUs)}</td>
                <td>{pkt.interfaceLabel}</td>
                <td class="muted">{pkt.len}B</td>
                <td class="hex">{pkt.hex}</td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<style>
  .left,
  .controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .log-scroll {
    max-height: 220px;
    overflow: auto;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 11px;
  }

  th {
    position: sticky;
    top: 0;
    background: var(--bg-elevated);
    text-align: left;
    padding: 5px 8px;
    font-weight: 600;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-subtle);
  }

  td {
    padding: 4px 8px;
    border-bottom: 1px solid rgba(31, 41, 61, 0.45);
    white-space: nowrap;
  }

  .muted {
    color: var(--text-muted);
  }

  .delta {
    color: var(--accent-cyan);
  }

  .hex {
    color: var(--text-primary);
  }

  .empty {
    text-align: center;
    padding: 18px;
    color: var(--text-muted);
  }
</style>
