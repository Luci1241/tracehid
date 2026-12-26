<script lang="ts">
  import { tick } from "svelte";
  import { categoryLabel, nameSourceLabel } from "../format";
  import type {
    CaptureOptions,
    ExportFormat,
    LogicalDeviceInfo,
    ResetScope,
  } from "../types";

  let {
    device,
    options,
    renameTrigger = 0,
    onSaveAlias,
    onToggleHidden,
    onExport,
    onUpdateOptions,
    onReset,
  }: {
    device: LogicalDeviceInfo;
    options: CaptureOptions;
    renameTrigger?: number;
    onSaveAlias: (hardwareKey: string, alias: string | null) => void;
    onToggleHidden: (hardwareKey: string, hidden: boolean) => void;
    onExport: (format: ExportFormat) => void;
    onUpdateOptions: (patch: Partial<CaptureOptions>) => void;
    onReset: (scope: ResetScope) => void;
  } = $props();

  let editingAlias = $state(false);
  let aliasDraft = $state("");
  let aliasInputEl: HTMLInputElement | undefined = $state();
  let showInterfaces = $state(false);
  let lastTrigger = 0;

  $effect(() => {
    device.id;
    editingAlias = false;
    aliasDraft = device.customAlias ?? "";
  });

  $effect(() => {
    if (renameTrigger > 0 && renameTrigger !== lastTrigger) {
      lastTrigger = renameTrigger;
      void startEdit();
    }
  });

  async function startEdit() {
    aliasDraft = device.customAlias ?? "";
    editingAlias = true;
    await tick();
    aliasInputEl?.focus();
    aliasInputEl?.select();
  }

  function submitAlias() {
    const trimmed = aliasDraft.trim();
    onSaveAlias(device.hardwareKey, trimmed.length > 0 ? trimmed : null);
    editingAlias = false;
  }

  let isMouseOrKbd = $derived(
    device.category === "mouse" || device.category === "keyboard",
  );
</script>

<header class="header panel">
  <div class="header-main">
    <div class="title-block">
      {#if editingAlias}
        <form
          class="alias-form"
          onsubmit={(e) => {
            e.preventDefault();
            submitAlias();
          }}
        >
          <input
            bind:this={aliasInputEl}
            type="text"
            class="alias-input"
            placeholder="Custom alias (leave blank to reset)"
            bind:value={aliasDraft}
          />
          <button type="submit" class="btn active">Save</button>
          <button
            type="button"
            class="btn btn-ghost"
            onclick={() => (editingAlias = false)}
          >
            Cancel
          </button>
        </form>
      {:else}
        <div class="title-row">
          <h1>{device.displayName}</h1>
          {#if device.isMock}
            <span class="badge amber">Simulated Demo</span>
          {/if}
          {#if device.disambiguator}
            <span class="badge cyan mono">{device.disambiguator}</span>
          {/if}
        </div>
        {#if device.customAlias}
          <div class="resolved-sub">Hardware: {device.resolvedName}</div>
        {/if}
      {/if}

      <div class="meta-row">
        <span class="badge">{device.manufacturer}</span>
        <span class="badge mono">VID:{device.vidHex} PID:{device.pidHex}</span>
        <span class="badge">{categoryLabel(device.category)}</span>
        <span class="badge">{device.connectionType.toUpperCase()}</span>
        <span class="badge cyan" title="How the primary product name was resolved">
          Source: {nameSourceLabel(device.nameSource)}
        </span>
        {#if device.serial}
          <span class="badge mono">SN: {device.serial}</span>
        {/if}
      </div>
    </div>

    <div class="actions">
      <button
        type="button"
        class="btn rename-btn"
        onclick={() => void startEdit()}
        title="Set a persistent custom label/alias for this hardware"
      >
        <svg viewBox="0 0 24 24" width="13" height="13" fill="none" aria-hidden="true">
          <path
            d="M12 20h9M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        <span>Rename</span>
      </button>

      {#if isMouseOrKbd}
        <button
          type="button"
          class={options.backgroundMouseKeyboard ? "btn active" : "btn"}
          onclick={() =>
            onUpdateOptions({
              backgroundMouseKeyboard: !options.backgroundMouseKeyboard,
            })}
          title="Capture Mouse & Keyboard even when TraceHID is not focused"
        >
          {options.backgroundMouseKeyboard ? "Global Capture: ON" : "Focused Only"}
        </button>
      {/if}

      <button
        type="button"
        class={showInterfaces ? "btn active" : "btn"}
        onclick={() => (showInterfaces = !showInterfaces)}
      >
        Interfaces ({device.interfaces.length})
      </button>

      <button
        type="button"
        class="btn"
        onclick={() => onToggleHidden(device.hardwareKey, !device.isHidden)}
        title="Hide this device from the default sidebar (restore from sidebar footer)"
      >
        {device.isHidden ? "Unhide" : "Hide"}
      </button>

      <button
        type="button"
        class="btn"
        onclick={() => onExport("json")}
        title="Export full diagnostic snapshot to Downloads as JSON"
      >
        JSON
      </button>

      <button
        type="button"
        class="btn"
        onclick={() => onExport("csv")}
        title="Export telemetry & raw packet log to Downloads as CSV"
      >
        CSV
      </button>

      <button
        type="button"
        class="btn"
        onclick={() => onReset("all")}
        title="Reset polling, circularity, seen buttons, labs, and observed axis min/max"
      >
        Reset All
      </button>
    </div>
  </div>

  {#if showInterfaces}
    <div class="interfaces-drawer">
      <div class="drawer-meta mono">
        <span>Hardware Key: {device.hardwareKey}</span>
        {#if device.location}
          <span>Location: {device.location}</span>
        {/if}
      </div>
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Role</th>
              <th>Usage</th>
              <th>Page:ID</th>
              <th>Report</th>
              <th>Controls</th>
              <th>Raw HID Product</th>
              <th>Raw Bus Desc</th>
            </tr>
          </thead>
          <tbody>
            {#each device.interfaces as iface (iface.interfaceId)}
              <tr>
                <td>
                  {#if iface.isPrimaryInput}
                    <span class="badge emerald">Primary</span>
                  {:else}
                    <span class="badge">Secondary</span>
                  {/if}
                </td>
                <td>{iface.usageLabel}</td>
                <td class="mono">
                  0x{iface.usagePage.toString(16).toUpperCase().padStart(4, "0")}:0x{iface.usage
                    .toString(16)
                    .toUpperCase()
                    .padStart(2, "0")}
                </td>
                <td class="mono">{iface.inputReportBytes} B</td>
                <td class="mono">
                  {iface.axisCount}A / {iface.buttonCount}B / {iface.hatCount}H
                </td>
                <td class="muted">{iface.rawHidProduct ?? "—"}</td>
                <td class="muted">{iface.rawBusDesc ?? "—"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {/if}
</header>

<style>
  .header {
    padding: 14px 16px;
  }

  .header-main {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .title-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  h1 {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--text-primary);
  }

  .rename-btn {
    border-color: rgba(34, 211, 238, 0.45);
    color: var(--accent-cyan);
    background: var(--accent-cyan-dim);
  }

  .rename-btn:hover {
    background: rgba(34, 211, 238, 0.24);
    border-color: var(--accent-cyan);
  }

  .resolved-sub {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .alias-form {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .alias-input {
    min-width: 240px;
    padding: 5px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--accent-cyan);
    background: var(--bg-canvas);
    font-size: 13px;
    outline: none;
  }

  .meta-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .interfaces-drawer {
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--border-subtle);
  }

  .drawer-meta {
    display: flex;
    gap: 18px;
    flex-wrap: wrap;
    font-size: 11px;
    color: var(--text-muted);
    margin-bottom: 8px;
  }

  .table-wrap {
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 11.5px;
  }

  th {
    text-align: left;
    color: var(--text-muted);
    font-weight: 600;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border-subtle);
    white-space: nowrap;
  }

  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(31, 41, 61, 0.55);
    white-space: nowrap;
  }

  td.muted {
    color: var(--text-secondary);
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
