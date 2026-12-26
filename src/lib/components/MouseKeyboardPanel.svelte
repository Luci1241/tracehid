<script lang="ts">
  import type { KeyboardState, MouseState } from "../types";

  let {
    mouse,
    keyboard,
  }: {
    mouse: MouseState | null;
    keyboard: KeyboardState | null;
  } = $props();

  let vectorCanvas: HTMLCanvasElement | undefined = $state();

  $effect(() => {
    if (!mouse || !vectorCanvas) return;
    const dpr = window.devicePixelRatio || 1;
    const w = 180;
    const h = 110;
    if (vectorCanvas.width !== w * dpr || vectorCanvas.height !== h * dpr) {
      vectorCanvas.width = w * dpr;
      vectorCanvas.height = h * dpr;
    }
    const ctx = vectorCanvas.getContext("2d");
    if (!ctx) return;

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, w, h);

    const cx = w / 2;
    const cy = h / 2;
    ctx.strokeStyle = "#1f293d";
    ctx.beginPath();
    ctx.moveTo(0, cy);
    ctx.lineTo(w, cy);
    ctx.moveTo(cx, 0);
    ctx.lineTo(cx, h);
    ctx.stroke();

    const vx = Math.max(-cx + 10, Math.min(cx - 10, mouse.dx * 3));
    const vy = Math.max(-cy + 10, Math.min(cy - 10, mouse.dy * 3));
    ctx.strokeStyle = "#22d3ee";
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(cx, cy);
    ctx.lineTo(cx + vx, cy + vy);
    ctx.stroke();

    ctx.fillStyle = "#22d3ee";
    ctx.beginPath();
    ctx.arc(cx + vx, cy + vy, 4, 0, Math.PI * 2);
    ctx.fill();

    ctx.restore();
  });
</script>

{#if mouse}
  <section class="panel">
    <div class="panel-header">
      <h2 class="panel-title">Mouse Sensor Telemetry</h2>
      <span class="badge mono">{Math.round(mouse.velocityPxS)} px/s</span>
    </div>
    <div class="mouse-layout">
      <div class="vector-box">
        <canvas bind:this={vectorCanvas}></canvas>
      </div>
      <div class="mouse-stats mono">
        <div class="m-stat"><span class="l">ΔX</span><span>{mouse.dx}</span></div>
        <div class="m-stat"><span class="l">ΔY</span><span>{mouse.dy}</span></div>
        <div class="m-stat"><span class="l">Total X</span><span>{mouse.totalDx}</span></div>
        <div class="m-stat"><span class="l">Total Y</span><span>{mouse.totalDy}</span></div>
        <div class="m-stat"><span class="l">Wheel V</span><span>{mouse.wheelV}</span></div>
        <div class="m-stat"><span class="l">Wheel H</span><span>{mouse.wheelH}</span></div>
      </div>
    </div>
  </section>
{/if}

{#if keyboard}
  <section class="panel">
    <div class="panel-header">
      <h2 class="panel-title">Keyboard State &amp; Rollover</h2>
      <div class="kb-badges mono">
        <span class="badge cyan">Active: {keyboard.rolloverCount}</span>
        <span class="badge emerald">Peak NKRO: {keyboard.maxRolloverSeen}</span>
      </div>
    </div>
    {#if keyboard.activeKeys.length === 0}
      <div class="kb-empty">
        Press keys while TraceHID is focused (or enable Global Capture in the header).
      </div>
    {:else}
      <div class="keycaps">
        {#each keyboard.activeKeys as key (`${key.vkey}-${key.scancode}`)}
          <div class="keycap mono">
            <span class="key-label">{key.label}</span>
            <span class="key-code">
              VK:{key.vkey.toString(16).toUpperCase().padStart(2, "0")} SC:{key.scancode
                .toString(16)
                .toUpperCase()
                .padStart(2, "0")}
            </span>
          </div>
        {/each}
      </div>
    {/if}
  </section>
{/if}

<style>
  .mouse-layout {
    display: flex;
    gap: 12px;
    align-items: center;
    flex-wrap: wrap;
  }

  .vector-box {
    width: 180px;
    height: 110px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .vector-box canvas {
    width: 100%;
    height: 100%;
    display: block;
  }

  .mouse-stats {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 8px;
  }

  .m-stat {
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 6px 9px;
    display: flex;
    flex-direction: column;
    font-size: 12px;
  }

  .l {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--font-sans);
  }

  .kb-badges {
    display: flex;
    gap: 6px;
  }

  .kb-empty {
    color: var(--text-muted);
    font-size: 12px;
    padding: 12px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
  }

  .keycaps {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .keycap {
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--accent-cyan-dim);
    border: 1px solid var(--accent-cyan);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .key-label {
    font-weight: 700;
    font-size: 13px;
    color: var(--text-primary);
  }

  .key-code {
    font-size: 9.5px;
    color: var(--accent-cyan);
  }
</style>
