<script lang="ts">
  import { categoryLabel, formatHz } from "../format";
  import type { DeviceActivitySummary, LogicalDeviceInfo } from "../types";

  let {
    devices,
    selectedDeviceId,
    activities,
    mockModeEnabled,
    onSelect,
    onToggleMock,
  }: {
    devices: LogicalDeviceInfo[];
    selectedDeviceId: string | null;
    activities: Map<string, DeviceActivitySummary>;
    mockModeEnabled: boolean;
    onSelect: (id: string) => void;
    onToggleMock: (enabled: boolean) => void;
  } = $props();

  let search = $state("");

  let filtered = $derived.by(() => {
    const q = search.trim().toLowerCase();
    if (!q) return devices;
    return devices.filter(
      (d) =>
        d.displayName.toLowerCase().includes(q) ||
        d.resolvedName.toLowerCase().includes(q) ||
        d.manufacturer.toLowerCase().includes(q) ||
        `${d.vidHex}:${d.pidHex}`.toLowerCase().includes(q),
    );
  });
</script>

<aside class="sidebar">
  <div class="brand">
    <div class="logo-mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
        <path
          d="M2 12h4l2.5-6 3.5 12 3-8 2 2h5"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </div>
    <div>
      <div class="brand-name">TraceHID</div>
      <div class="brand-sub">Input Diagnostics</div>
    </div>
    <span class="badge mono count">{devices.length}</span>
  </div>

  <div class="search-wrap">
    <input
      type="search"
      class="search-input"
      placeholder="Filter devices or VID:PID…"
      bind:value={search}
    />
  </div>

  <div class="device-list">
    {#if filtered.length === 0}
      <div class="empty-list">
        {devices.length === 0
          ? "No HID devices detected yet."
          : "No devices match your filter."}
      </div>
    {:else}
      {#each filtered as dev (dev.id)}
        {@const act = activities.get(dev.id)}
        {@const isSelected = dev.id === selectedDeviceId}
        <button
          type="button"
          class="device-item"
          class:selected={isSelected}
          onclick={() => onSelect(dev.id)}
        >
          <div class="item-top">
            <span class="pulse-dot" class:active={act?.active}></span>
            <span class="dev-name" title={dev.displayName}>{dev.displayName}</span>
            {#if act && act.pollingHz > 0.5}
              <span class="hz-pill mono">{formatHz(act.pollingHz)}</span>
            {/if}
          </div>

          {#if dev.customAlias}
            <div class="hw-sub" title={dev.resolvedName}>{dev.resolvedName}</div>
          {/if}

          <div class="item-meta">
            <span class="meta-vendor">{dev.manufacturer}</span>
            <span class="mono meta-id">{dev.vidHex}:{dev.pidHex}</span>
          </div>

          <div class="item-tags">
            <span class="tag">{categoryLabel(dev.category)}</span>
            {#if dev.disambiguator}
              <span class="tag cyan mono">{dev.disambiguator}</span>
            {/if}
            {#if dev.interfaces.length > 1}
              <span class="tag">{dev.interfaces.length} ifaces</span>
            {/if}
            {#if dev.isMock}
              <span class="tag amber">DEMO</span>
            {/if}
          </div>
        </button>
      {/each}
    {/if}
  </div>

  <div class="sidebar-footer">
    <button
      type="button"
      class="btn mock-toggle"
      class:warn={mockModeEnabled}
      onclick={() => onToggleMock(!mockModeEnabled)}
      title="Isolated virtual HOTAS (128 btn) & 4000 Hz mouse for testing without hardware"
    >
      <span class="dot" class:on={mockModeEnabled}></span>
      <span>Demo Devices (Mock): {mockModeEnabled ? "ON" : "OFF"}</span>
    </button>
  </div>
</aside>

<style>
  .sidebar {
    width: 300px;
    min-width: 260px;
    height: 100%;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 14px 12px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .logo-mark {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: var(--accent-cyan-dim);
    border: 1px solid rgba(34, 211, 238, 0.35);
    color: var(--accent-cyan);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .brand-name {
    font-weight: 700;
    font-size: 14px;
    letter-spacing: 0.01em;
    color: var(--text-primary);
  }

  .brand-sub {
    font-size: 11px;
    color: var(--text-muted);
  }

  .count {
    margin-left: auto;
  }

  .search-wrap {
    padding: 10px 12px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .search-input {
    width: 100%;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
  }

  .search-input:focus {
    border-color: var(--accent-cyan);
  }

  .device-list {
    flex: 1;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .empty-list {
    color: var(--text-muted);
    font-size: 12px;
    text-align: center;
    padding: 28px 12px;
  }

  .device-item {
    width: 100%;
    text-align: left;
    padding: 10px 11px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-subtle);
    background: var(--bg-panel);
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 4px;
    transition: border-color 0.12s ease, background 0.12s ease;
  }

  .device-item:hover {
    background: var(--bg-elevated);
    border-color: var(--border-strong);
  }

  .device-item.selected {
    background: var(--bg-elevated);
    border-color: var(--accent-cyan);
    box-shadow: inset 2px 0 0 var(--accent-cyan);
  }

  .item-top {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .pulse-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--border-strong);
    flex-shrink: 0;
    transition: background 0.12s ease, box-shadow 0.12s ease;
  }

  .pulse-dot.active {
    background: var(--accent-emerald);
    box-shadow: 0 0 8px rgba(16, 185, 129, 0.8);
  }

  .dev-name {
    font-weight: 600;
    font-size: 12.5px;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .hz-pill {
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--accent-emerald-dim);
    color: var(--accent-emerald);
    flex-shrink: 0;
  }

  .hw-sub {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding-left: 14px;
  }

  .item-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-secondary);
    padding-left: 14px;
  }

  .meta-vendor {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta-id {
    color: var(--text-muted);
    font-size: 10.5px;
    flex-shrink: 0;
  }

  .item-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding-left: 14px;
    margin-top: 2px;
  }

  .tag {
    font-size: 9.5px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .tag.cyan {
    color: var(--accent-cyan);
    border-color: rgba(34, 211, 238, 0.3);
  }

  .tag.amber {
    color: var(--accent-amber);
    border-color: rgba(245, 158, 11, 0.35);
    background: var(--accent-amber-dim);
  }

  .sidebar-footer {
    padding: 10px 12px;
    border-top: 1px solid var(--border-subtle);
  }

  .mock-toggle {
    width: 100%;
    justify-content: center;
    font-size: 11.5px;
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--text-muted);
  }

  .dot.on {
    background: var(--accent-amber);
    box-shadow: 0 0 8px rgba(245, 158, 11, 0.7);
  }
</style>
