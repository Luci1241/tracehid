<script lang="ts">
  import { formatHz, formatUs } from "../format";
  import type { PollingStats, ResetScope } from "../types";

  let {
    polling,
    onReset,
  }: {
    polling: PollingStats;
    onReset: (scope: ResetScope) => void;
  } = $props();

  let canvas: HTMLCanvasElement | undefined = $state();
  let paused = $state(false);
  let frozenHistory: PollingStats["history"] = [];

  $effect(() => {
    const history = paused ? frozenHistory : polling.history;
    if (!paused) frozenHistory = polling.history;
    if (!canvas) return;

    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(220, Math.floor(rect.width));
    const h = Math.max(150, Math.floor(rect.height));
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
      canvas.width = Math.floor(w * dpr);
      canvas.height = Math.floor(h * dpr);
    }

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, w, h);

    const padL = 46;
    const padR = 10;
    const padT = 12;
    const padB = 18;
    const plotW = w - padL - padR;
    const plotH = h - padT - padB;

    const peakHz = history.reduce((m, s) => Math.max(m, s.hz), 100);
    const maxScale =
      peakHz <= 250
        ? 250
        : peakHz <= 500
          ? 500
          : peakHz <= 1000
            ? 1000
            : peakHz <= 2000
              ? 2000
              : peakHz <= 4000
                ? 4000
                : 8000;

    // Horizontal grid
    ctx.font = '10px "JetBrains Mono", Consolas, monospace';
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";
    for (let i = 0; i <= 4; i++) {
      const y = padT + (plotH * i) / 4;
      const val = Math.round(maxScale * (1 - i / 4));
      ctx.strokeStyle = "#1f293d";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + plotW, y);
      ctx.stroke();

      ctx.fillStyle = "#66758f";
      ctx.fillText(`${val}`, padL - 6, y);
    }

    if (history.length > 1) {
      // Trace fill
      ctx.beginPath();
      for (let i = 0; i < history.length; i++) {
        const x = padL + (i / Math.max(1, history.length - 1)) * plotW;
        const y = padT + plotH - Math.min(1, history[i].hz / maxScale) * plotH;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.lineTo(padL + plotW, padT + plotH);
      ctx.lineTo(padL, padT + plotH);
      ctx.closePath();
      const grad = ctx.createLinearGradient(0, padT, 0, padT + plotH);
      grad.addColorStop(0, "rgba(34, 211, 238, 0.28)");
      grad.addColorStop(1, "rgba(34, 211, 238, 0.0)");
      ctx.fillStyle = grad;
      ctx.fill();

      // Trace stroke
      ctx.beginPath();
      for (let i = 0; i < history.length; i++) {
        const x = padL + (i / Math.max(1, history.length - 1)) * plotW;
        const y = padT + plotH - Math.min(1, history[i].hz / maxScale) * plotH;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.strokeStyle = "#22d3ee";
      ctx.lineWidth = 1.75;
      ctx.stroke();
    } else {
      ctx.fillStyle = "#66758f";
      ctx.textAlign = "center";
      ctx.fillText("Waiting for input packets…", padL + plotW / 2, padT + plotH / 2);
    }

    ctx.restore();
  });
</script>

<section class="panel poll-panel">
  <div class="panel-header">
    <h2 class="panel-title">Polling Rate &amp; Jitter</h2>
    <div class="controls">
      <span class="badge cyan mono">{formatHz(polling.rateHz)}</span>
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
        onclick={() => onReset("polling")}
      >
        Reset
      </button>
    </div>
  </div>

  <div class="canvas-wrap">
    <canvas bind:this={canvas}></canvas>
  </div>

  <div class="stats mono">
    <div class="stat">
      <span class="label">Min</span>
      <span>{formatUs(polling.intervalMinUs)}</span>
    </div>
    <div class="stat">
      <span class="label">Avg</span>
      <span>{formatUs(polling.intervalAvgUs)}</span>
    </div>
    <div class="stat">
      <span class="label">p99</span>
      <span>{formatUs(polling.intervalP99Us)}</span>
    </div>
    <div class="stat">
      <span class="label">Max</span>
      <span>{formatUs(polling.intervalMaxUs)}</span>
    </div>
    <div class="stat">
      <span class="label">Jitter (σ)</span>
      <span>{formatUs(polling.jitterUs)}</span>
    </div>
    <div class="stat">
      <span class="label">Packets</span>
      <span>{polling.totalPackets.toLocaleString()}</span>
    </div>
  </div>
</section>

<style>
  .poll-panel {
    display: flex;
    flex-direction: column;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .canvas-wrap {
    flex: 1;
    min-height: 170px;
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

  .stats {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 6px;
    margin-top: 10px;
    font-size: 11px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 5px 7px;
  }

  .label {
    font-size: 9.5px;
    color: var(--text-muted);
    font-family: var(--font-sans);
  }
</style>
