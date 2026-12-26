<script lang="ts">
  import { circularityRating } from "../format";
  import type { AxisState, CircularityStats, ResetScope } from "../types";

  let {
    circularity,
    axes,
    onSelectAxes,
    onReset,
  }: {
    circularity: CircularityStats;
    axes: AxisState[];
    onSelectAxes: (xAxisId: number, yAxisId: number) => void;
    onReset: (scope: ResetScope) => void;
  } = $props();

  let canvas: HTMLCanvasElement | undefined = $state();
  let trail: Array<{ x: number; y: number }> = [];

  $effect(() => {
    const cx = circularity.x;
    const cy = circularity.y;
    const sectors = circularity.sectorRadii;
    if (!canvas) return;

    const last = trail[trail.length - 1];
    if (!last || Math.hypot(cx - last.x, cy - last.y) > 0.012) {
      trail.push({ x: cx, y: cy });
      if (trail.length > 90) trail.shift();
    }

    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(180, Math.floor(rect.width));
    const h = Math.max(180, Math.floor(rect.height));
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
      canvas.width = Math.floor(w * dpr);
      canvas.height = Math.floor(h * dpr);
    }

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, w, h);

    const midX = w / 2;
    const midY = h / 2;
    const radius = Math.min(w, h) * 0.39;

    // Background square boundary (+/-1.0)
    ctx.strokeStyle = "#1f293d";
    ctx.lineWidth = 1;
    ctx.strokeRect(midX - radius, midY - radius, radius * 2, radius * 2);

    // Inner guide rings (0.5 and 1.0)
    for (const frac of [0.5, 1.0]) {
      ctx.beginPath();
      ctx.arc(midX, midY, radius * frac, 0, Math.PI * 2);
      ctx.strokeStyle = frac === 1.0 ? "#2d3a55" : "rgba(45, 58, 85, 0.5)";
      ctx.setLineDash(frac === 1.0 ? [] : [4, 4]);
      ctx.stroke();
    }
    ctx.setLineDash([]);

    // Crosshair
    ctx.beginPath();
    ctx.moveTo(midX - radius - 8, midY);
    ctx.lineTo(midX + radius + 8, midY);
    ctx.moveTo(midX, midY - radius - 8);
    ctx.lineTo(midX, midY + radius + 8);
    ctx.strokeStyle = "#1f293d";
    ctx.stroke();

    // 72-sector polar circularity envelope
    const count = sectors.length;
    if (count > 0) {
      ctx.beginPath();
      let started = false;
      for (let i = 0; i <= count; i++) {
        const idx = i % count;
        const rVal = sectors[idx];
        if (rVal <= 0) continue;
        const angle = (idx / count) * Math.PI * 2;
        const px = midX + Math.cos(angle) * rVal * radius;
        const py = midY + Math.sin(angle) * rVal * radius;
        if (!started) {
          ctx.moveTo(px, py);
          started = true;
        } else {
          ctx.lineTo(px, py);
        }
      }
      if (started) {
        ctx.closePath();
        ctx.fillStyle = "rgba(34, 211, 238, 0.14)";
        ctx.fill();
        ctx.strokeStyle = "rgba(34, 211, 238, 0.85)";
        ctx.lineWidth = 1.5;
        ctx.stroke();
      }
    }

    // Recent motion trail
    if (trail.length > 1) {
      ctx.beginPath();
      for (let i = 0; i < trail.length; i++) {
        const px = midX + trail[i].x * radius;
        const py = midY + trail[i].y * radius;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.strokeStyle = "rgba(16, 185, 129, 0.55)";
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }

    // Live point
    const lx = midX + cx * radius;
    const ly = midY + cy * radius;
    ctx.beginPath();
    ctx.arc(lx, ly, 5, 0, Math.PI * 2);
    ctx.fillStyle = "#22d3ee";
    ctx.fill();
    ctx.strokeStyle = "#0b0e14";
    ctx.lineWidth = 1.5;
    ctx.stroke();

    ctx.restore();
  });

  let rating = $derived(circularityRating(circularity.avgErrorPct));
  let ratingClass = $derived(
    rating === "good" ? "emerald" : rating === "warn" ? "amber" : "rose",
  );
</script>

<section class="panel circ-panel">
  <div class="panel-header">
    <h2 class="panel-title">2D XY &amp; Circularity</h2>
    <div class="controls">
      {#if axes.length >= 2}
        <select
          class="axis-select"
          value={circularity.xAxisId}
          onchange={(e) =>
            onSelectAxes(Number(e.currentTarget.value), circularity.yAxisId)}
        >
          {#each axes as a (a.id)}
            <option value={a.id}>X: {a.name}</option>
          {/each}
        </select>
        <select
          class="axis-select"
          value={circularity.yAxisId}
          onchange={(e) =>
            onSelectAxes(circularity.xAxisId, Number(e.currentTarget.value))}
        >
          {#each axes as a (a.id)}
            <option value={a.id}>Y: {a.name}</option>
          {/each}
        </select>
      {/if}
      <button
        type="button"
        class="btn btn-ghost"
        onclick={() => {
          trail = [];
          onReset("circularity");
        }}
      >
        Clear
      </button>
    </div>
  </div>

  <div class="canvas-wrap">
    <canvas bind:this={canvas}></canvas>
  </div>

  <div class="metrics mono">
    <div class="metric">
      <span class="label">Avg Error</span>
      <span class="badge {ratingClass}">
        {circularity.avgErrorPct.toFixed(2)}%
      </span>
    </div>
    <div class="metric">
      <span class="label">Sectors</span>
      <span>{circularity.populatedSectors}/72</span>
    </div>
    <div class="metric">
      <span class="label">Pos</span>
      <span>{circularity.x.toFixed(3)}, {circularity.y.toFixed(3)}</span>
    </div>
    <div class="metric">
      <span class="label">Drift</span>
      <span>
        {circularity.centerDriftX.toFixed(3)}, {circularity.centerDriftY.toFixed(3)}
      </span>
    </div>
  </div>
</section>

<style>
  .circ-panel {
    display: flex;
    flex-direction: column;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .axis-select {
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 3px 6px;
    font-size: 11px;
    color: var(--text-primary);
  }

  .canvas-wrap {
    flex: 1;
    min-height: 220px;
    position: relative;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }

  .metrics {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
    margin-top: 10px;
    font-size: 11px;
  }

  .metric {
    display: flex;
    flex-direction: column;
    gap: 2px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 5px 8px;
  }

  .label {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--font-sans);
  }
</style>
