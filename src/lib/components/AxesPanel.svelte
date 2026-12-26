<script lang="ts">
  import { axisMarkerPercent, formatAxisPct } from "../format";
  import type { AxisState, ResetScope } from "../types";

  let {
    axes,
    onReset,
  }: {
    axes: AxisState[];
    onReset: (scope: ResetScope) => void;
  } = $props();

  let axisViews = $derived(
    axes.map((axis) => {
      const valPct = axisMarkerPercent(axis.raw, axis.logicalMin, axis.logicalMax);
      const minPct = axisMarkerPercent(axis.observedMin, axis.logicalMin, axis.logicalMax);
      const maxPct = axisMarkerPercent(axis.observedMax, axis.logicalMin, axis.logicalMax);
      return {
        axis,
        valPct,
        obsStyle: `left: ${minPct}%; width: ${Math.max(1, maxPct - minPct)}%`,
        fillStyle: axis.bipolar
          ? `left: ${Math.min(50, valPct)}%; width: ${Math.abs(valPct - 50)}%`
          : `left: 0%; width: ${valPct}%`,
        thumbStyle: `left: ${valPct}%`,
      };
    }),
  );
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">Axes &amp; Sliders ({axes.length})</h2>
    <button
      type="button"
      class="btn btn-ghost"
      onclick={() => onReset("observedAxes")}
    >
      Reset Min/Max
    </button>
  </div>

  <div class="axes-grid">
    {#each axisViews as view (view.axis.id)}
      <div class="axis-card">
        <div class="axis-top">
          <span class="axis-name">{view.axis.name}</span>
          <span class="axis-norm mono">
            {formatAxisPct(view.axis.normalized, view.axis.bipolar)}
          </span>
        </div>

        <div class="bar-track">
          <div class="obs-span" style={view.obsStyle}></div>
          {#if view.axis.bipolar}
            <div class="center-tick"></div>
          {/if}
          <div class="bar-fill" style={view.fillStyle}></div>
          <div class="bar-thumb" style={view.thumbStyle}></div>
        </div>

        <div class="axis-meta mono">
          <span>RAW {view.axis.raw}</span>
          <span class="range">[{view.axis.logicalMin}..{view.axis.logicalMax}]</span>
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .axes-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 10px;
  }

  .axis-card {
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 9px 10px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .axis-top {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }

  .axis-name {
    font-weight: 600;
    font-size: 12px;
    color: var(--text-primary);
  }

  .axis-norm {
    font-size: 12px;
    font-weight: 600;
    color: var(--accent-cyan);
  }

  .bar-track {
    position: relative;
    height: 10px;
    border-radius: 5px;
    background: var(--bg-elevated);
    overflow: hidden;
  }

  .obs-span {
    position: absolute;
    top: 0;
    bottom: 0;
    background: rgba(16, 185, 129, 0.16);
  }

  .center-tick {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 50%;
    width: 1px;
    background: var(--border-strong);
  }

  .bar-fill {
    position: absolute;
    top: 0;
    bottom: 0;
    background: linear-gradient(90deg, rgba(34, 211, 238, 0.65), var(--accent-cyan));
  }

  .bar-thumb {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    transform: translateX(-1px);
    background: #ffffff;
    box-shadow: 0 0 6px var(--accent-cyan);
  }

  .axis-meta {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--text-secondary);
  }

  .range {
    color: var(--text-muted);
  }
</style>
