<script lang="ts">
  import { onDestroy } from "svelte";
  import { formatUs } from "../format";
  import type { DeviceSnapshot, LogicalDeviceInfo, ResetScope } from "../types";
  import KeyboardMapLab from "./KeyboardMapLab.svelte";

  let {
    device,
    snapshot,
    onSetBounceThreshold,
    onSetRumble,
    onReset,
  }: {
    device: LogicalDeviceInfo;
    snapshot: DeviceSnapshot;
    onSetBounceThreshold: (thresholdMs: number) => void;
    onSetRumble: (deviceId: string, leftPct: number, rightPct: number) => void;
    onReset: (scope: ResetScope) => void;
  } = $props();

  let leftMotor = $state(0);
  let rightMotor = $state(0);

  onDestroy(() => {
    if (device.hasXinput && (leftMotor > 0 || rightMotor > 0)) {
      onSetRumble(device.id, 0, 0);
    }
  });

  function btnLabel(btn: number): string {
    if (device.category === "mouse") {
      if (btn === 1) return "Left (M1)";
      if (btn === 2) return "Right (M2)";
      if (btn === 3) return "Middle (M3)";
      if (btn === 4) return "Back (M4)";
      if (btn === 5) return "Forward (M5)";
    }
    return `Button ${btn}`;
  }

  function pulseRumble() {
    leftMotor = 65;
    rightMotor = 85;
    onSetRumble(device.id, 65, 85);
    setTimeout(() => {
      leftMotor = 0;
      rightMotor = 0;
      onSetRumble(device.id, 0, 0);
    }, 600);
  }
</script>

<div class="labs-stack">
  {#if snapshot.keyboard}
    <KeyboardMapLab keyboard={snapshot.keyboard} labs={snapshot.labs} {onReset} />
  {/if}

  {#if device.hasXinput}
    <section class="panel">
      <div class="panel-header">
        <h2 class="panel-title">XInput Vibration / Rumble Tester</h2>
        <div class="row-actions">
          <button type="button" class="btn active" onclick={pulseRumble}>
            Quick Pulse
          </button>
          <button
            type="button"
            class="btn"
            onclick={() => {
              leftMotor = 0;
              rightMotor = 0;
              onSetRumble(device.id, 0, 0);
            }}
          >
            Stop
          </button>
        </div>
      </div>

      <div class="rumble-grid">
        <label class="slider-row">
          <span>Left Motor (Low Freq)</span>
          <input
            type="range"
            min="0"
            max="100"
            bind:value={leftMotor}
            oninput={() => onSetRumble(device.id, leftMotor, rightMotor)}
          />
          <span class="mono val">{leftMotor}%</span>
        </label>
        <label class="slider-row">
          <span>Right Motor (High Freq)</span>
          <input
            type="range"
            min="0"
            max="100"
            bind:value={rightMotor}
            oninput={() => onSetRumble(device.id, leftMotor, rightMotor)}
          />
          <span class="mono val">{rightMotor}%</span>
        </label>
      </div>
      <div class="hint">Safety auto-stop triggers after 5 seconds of continuous rumble.</div>
    </section>
  {/if}

  {#if device.category !== "keyboard" || snapshot.labs.bounceButtons.length > 0}
    <section class="panel">
      <div class="panel-header">
        <h2 class="panel-title">Switch Debounce &amp; Double-Click Fault Lab</h2>
        <div class="row-actions">
          {#each [50, 80, 100] as ms (ms)}
            <button
              type="button"
              class={snapshot.labs.bounceThresholdMs === ms ? "btn active" : "btn"}
              onclick={() => onSetBounceThreshold(ms)}
            >
              {ms} ms
            </button>
          {/each}
          <button
            type="button"
            class="btn btn-ghost"
            onclick={() => onReset("labs")}
          >
            Reset Labs
          </button>
        </div>
      </div>

      {#if snapshot.labs.bounceButtons.length === 0}
        <div class="empty">
          Click mouse buttons, stick triggers, or gamepad buttons repeatedly to detect unintended double-click chatter below {snapshot.labs.bounceThresholdMs} ms.
        </div>
      {:else}
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Switch</th>
                <th>Presses</th>
                <th>Faults</th>
                <th>Shortest Gap</th>
                <th>Shortest Hold</th>
              </tr>
            </thead>
            <tbody class="mono">
              {#each snapshot.labs.bounceButtons as b (b.button)}
                <tr>
                  <td>{btnLabel(b.button)}</td>
                  <td>{b.pressCount}</td>
                  <td>
                    <span class={b.doubleClickFaults > 0 ? "badge rose" : "badge emerald"}>
                      {b.doubleClickFaults}
                    </span>
                  </td>
                  <td>{b.shortestGapUs ? formatUs(b.shortestGapUs) : "—"}</td>
                  <td>{b.shortestHoldUs ? formatUs(b.shortestHoldUs) : "—"}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}

  {#if snapshot.labs.deadzoneAxes.length > 0}
    <section class="panel">
      <div class="panel-header">
        <h2 class="panel-title">Axis Deadzone &amp; Center-Return Repeatability</h2>
      </div>
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Axis</th>
              <th>Resting Center</th>
              <th>Noise Floor (Suggested DZ)</th>
              <th>Deflection Cycles</th>
              <th>Max Return Error</th>
            </tr>
          </thead>
          <tbody class="mono">
            {#each snapshot.labs.deadzoneAxes as ax (ax.axisId)}
              <tr>
                <td>{ax.name}</td>
                <td>{(ax.restingCenter * 100).toFixed(2)}%</td>
                <td>{ax.noiseBandPct.toFixed(2)}%</td>
                <td>{ax.deflectionCycles}</td>
                <td>
                  <span class={ax.returnErrorMaxPct > 4 ? "badge amber" : "badge emerald"}>
                    {ax.returnErrorMaxPct.toFixed(2)}%
                  </span>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
</div>

<style>
  .labs-stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .row-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .rumble-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 12px;
  }

  .slider-row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 8px 12px;
  }

  .slider-row input {
    flex: 1;
    accent-color: var(--accent-cyan);
  }

  .val {
    width: 38px;
    text-align: right;
    color: var(--accent-cyan);
    font-weight: 600;
  }

  .hint {
    margin-top: 8px;
    font-size: 11px;
    color: var(--text-muted);
  }

  .empty {
    padding: 12px;
    font-size: 12px;
    color: var(--text-muted);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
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
  }

  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(31, 41, 61, 0.5);
  }
</style>
