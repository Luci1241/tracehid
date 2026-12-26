<script lang="ts">
  import { categoryLabel, formatHz } from "../format";
  import type { DeviceActivitySummary, LogicalDeviceInfo } from "../types";

  let {
    devices,
    selectedDeviceId,
    activities,
    mockModeEnabled,
    overviewMode,
    onSelect,
    onToggleOverview,
    onToggleMock,
    onContextRename,
    onContextToggleHidden,
    onContextClearAlias,
    onContextReset,
  }: {
    devices: LogicalDeviceInfo[];
    selectedDeviceId: string | null;
    activities: Map<string, DeviceActivitySummary>;
    mockModeEnabled: boolean;
    overviewMode: boolean;
    onSelect: (id: string) => void;
    onToggleOverview: (enabled: boolean) => void;
    onToggleMock: (enabled: boolean) => void;
    onContextRename: (deviceId: string) => void;
    onContextToggleHidden: (hardwareKey: string, hidden: boolean) => void;
    onContextClearAlias: (hardwareKey: string) => void;
    onContextReset: (deviceId: string) => void;
  } = $props();

  let search = $state("");
  let showSystemHid = $state(false);
  let showHiddenDevices = $state(false);
  let contextMenu = $state<{
    x: number;
    y: number;
    device: LogicalDeviceInfo;
  } | null>(null);

  let hiddenSystemCount = $derived(
    devices.filter((d) => !d.isInputDevice && !d.isHidden).length,
  );

  let hiddenUserCount = $derived(devices.filter((d) => d.isHidden).length);

  let filtered = $derived.by(() => {
    const base = devices.filter((d) => {
      if (d.isHidden && !showHiddenDevices) return false;
      if (!d.isInputDevice && !showSystemHid && d.id !== selectedDeviceId) return false;
      return true;
    });
    const q = search.trim().toLowerCase();
    const list = !q
      ? base
      : base.filter(
          (d) =>
            d.displayName.toLowerCase().includes(q) ||
            d.resolvedName.toLowerCase().includes(q) ||
            d.manufacturer.toLowerCase().includes(q) ||
            `${d.vidHex}:${d.pidHex}`.toLowerCase().includes(q),
        );
    return list.map((dev) => ({
      dev,
      act: activities.get(dev.id),
      isSelected: dev.id === selectedDeviceId && !overviewMode,
    }));
  });

  let visibleCount = $derived(filtered.length);

  function openContextMenu(e: MouseEvent, dev: LogicalDeviceInfo) {
    e.preventDefault();
    const menuW = 200;
    const menuH = 165;
    const x = Math.min(e.clientX, window.innerWidth - menuW - 8);
    const y = Math.min(e.clientY, window.innerHeight - menuH - 8);
    contextMenu = { x: Math.max(8, x), y: Math.max(8, y), device: dev };
  }

  function closeContextMenu() {
    contextMenu = null;
  }
</script>

<svelte:window
  onclick={closeContextMenu}
  onkeydown={(e) => {
    if (e.key === "Escape") closeContextMenu();
  }}
/>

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
    <span class="badge mono count">{visibleCount}</span>
  </div>

  <div class="mode-switch">
    <button
      type="button"
      class={!overviewMode ? "mode-btn active" : "mode-btn"}
      onclick={() => onToggleOverview(false)}
    >
      Inspector
    </button>
    <button
      type="button"
      class={overviewMode ? "mode-btn active" : "mode-btn"}
      onclick={() => onToggleOverview(true)}
    >
      Overview Grid
    </button>
  </div>

  <div class="search-wrap">
    <input
      type="search"
      class="search-input"
      placeholder="Filter devices or VID:PID…"
      bind:value={search}
    />
  </div>

  <div class="device-list" onscroll={closeContextMenu}>
    {#if filtered.length === 0}
      <div class="empty-list">
        {devices.length === 0
          ? "No HID input devices detected yet."
          : "No input devices match your filter."}
      </div>
    {:else}
      {#each filtered as row (row.dev.id)}
        <button
          type="button"
          class={row.isSelected ? "device-item selected" : "device-item"}
          onclick={() => onSelect(row.dev.id)}
          oncontextmenu={(e) => openContextMenu(e, row.dev)}
        >
          <div class="item-top">
            <span class={row.act?.active ? "pulse-dot active" : "pulse-dot"}></span>
            <span class="dev-name" title={row.dev.displayName}>
              {row.dev.displayName}
            </span>
            {#if row.act && row.act.pollingHz > 0.5}
              <span class="hz-pill mono">{formatHz(row.act.pollingHz)}</span>
            {/if}
          </div>

          {#if row.dev.customAlias}
            <div class="hw-sub" title={row.dev.resolvedName}>
              {row.dev.resolvedName}
            </div>
          {/if}

          <div class="item-meta">
            <span class="meta-vendor">{row.dev.manufacturer}</span>
            <span class="mono meta-id">{row.dev.vidHex}:{row.dev.pidHex}</span>
          </div>

          <div class="item-tags">
            <span class="tag">{categoryLabel(row.dev.category)}</span>
            {#if row.dev.disambiguator}
              <span class="tag cyan mono">{row.dev.disambiguator}</span>
            {/if}
            {#if row.dev.interfaces.length > 1}
              <span class="tag">{row.dev.interfaces.length} ifaces</span>
            {/if}
            {#if row.dev.isHidden}
              <span class="tag muted">HIDDEN</span>
            {/if}
            {#if !row.dev.isInputDevice}
              <span class="tag muted">SYSTEM</span>
            {/if}
            {#if row.dev.isMock}
              <span class="tag amber">DEMO</span>
            {/if}
          </div>
        </button>
      {/each}
    {/if}
  </div>

  <div class="sidebar-footer">
    {#if hiddenUserCount > 0}
      <button
        type="button"
        class={showHiddenDevices ? "btn footer-btn active" : "btn footer-btn"}
        onclick={() => (showHiddenDevices = !showHiddenDevices)}
        title="Show devices you manually hid"
      >
        <span>Hidden Devices (+{hiddenUserCount}): {showHiddenDevices ? "ON" : "OFF"}</span>
      </button>
    {/if}

    {#if hiddenSystemCount > 0}
      <button
        type="button"
        class={showSystemHid ? "btn footer-btn active" : "btn footer-btn"}
        onclick={() => (showSystemHid = !showSystemHid)}
        title="Show non-input system HIDs (PSUs, RGB controllers, AIO coolers, USB audio, vendor endpoints)"
      >
        <span>System HID (+{hiddenSystemCount}): {showSystemHid ? "ON" : "OFF"}</span>
      </button>
    {/if}

    <button
      type="button"
      class={mockModeEnabled ? "btn footer-btn warn" : "btn footer-btn"}
      onclick={() => onToggleMock(!mockModeEnabled)}
      title="Isolated virtual HOTAS (128 btn) & 4000 Hz mouse for testing without hardware"
    >
      <span class={mockModeEnabled ? "dot on" : "dot"}></span>
      <span>Demo Devices (Mock): {mockModeEnabled ? "ON" : "OFF"}</span>
    </button>
  </div>
</aside>

{#if contextMenu}
  <div
    class="ctx-menu"
    role="menu"
    tabindex="-1"
    style={`left: ${contextMenu.x}px; top: ${contextMenu.y}px;`}
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <button
      type="button"
      class="ctx-item"
      onclick={() => {
        const id = contextMenu?.device.id;
        closeContextMenu();
        if (id) onContextRename(id);
      }}
    >
      Rename / Set Alias…
    </button>
    <button
      type="button"
      class="ctx-item"
      onclick={() => {
        const key = contextMenu?.device.hardwareKey;
        const nextHidden = !contextMenu?.device.isHidden;
        closeContextMenu();
        if (key) onContextToggleHidden(key, nextHidden);
      }}
    >
      {contextMenu.device.isHidden ? "Unhide Device" : "Hide Device"}
    </button>
    {#if contextMenu.device.customAlias}
      <button
        type="button"
        class="ctx-item"
        onclick={() => {
          const key = contextMenu?.device.hardwareKey;
          closeContextMenu();
          if (key) onContextClearAlias(key);
        }}
      >
        Clear Custom Alias
      </button>
    {/if}
    <div class="ctx-sep"></div>
    <button
      type="button"
      class="ctx-item"
      onclick={() => {
        const id = contextMenu?.device.id;
        closeContextMenu();
        if (id) onContextReset(id);
      }}
    >
      Reset Diagnostics
    </button>
  </div>
{/if}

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
    padding: 8px 12px 10px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .mode-switch {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px;
    padding: 8px 12px 0;
  }

  .mode-btn {
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-secondary);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .mode-btn.active {
    background: var(--accent-cyan-dim);
    border-color: var(--accent-cyan);
    color: var(--accent-cyan);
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

  .tag.muted {
    color: var(--text-muted);
  }

  .sidebar-footer {
    padding: 10px 12px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .footer-btn {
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

  .ctx-menu {
    position: fixed;
    z-index: 200;
    min-width: 184px;
    padding: 5px;
    border-radius: var(--radius-sm);
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ctx-item {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
  }

  .ctx-item:hover {
    background: var(--accent-cyan-dim);
    color: var(--accent-cyan);
  }

  .ctx-sep {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 4px;
  }
</style>
