<script lang="ts">
  import { hatCompassLabel } from "../format";
  import type { HatState } from "../types";

  let { hats }: { hats: HatState[] } = $props();

  const COMPASS_POINTS = [0, 45, 90, 135, 180, 225, 270, 315].map((deg) => {
    const rad = ((deg - 90) * Math.PI) / 180;
    return {
      deg,
      x: 50 + Math.cos(rad) * 32,
      y: 50 + Math.sin(rad) * 32,
    };
  });

  function needleEnd(angleDeg: number): { x2: number; y2: number } {
    const rad = ((angleDeg - 90) * Math.PI) / 180;
    return {
      x2: 50 + Math.cos(rad) * 28,
      y2: 50 + Math.sin(rad) * 28,
    };
  }

  let hatViews = $derived(
    hats.map((hat) => ({
      hat,
      needle: hat.angleDeg === null ? null : needleEnd(hat.angleDeg),
      compassLabel: hatCompassLabel(hat.angleDeg),
    })),
  );
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">POV Hats ({hats.length})</h2>
  </div>
  <div class="hats-row">
    {#each hatViews as view (view.hat.id)}
      <div class="hat-card">
        <svg viewBox="0 0 100 100" width="96" height="96">
          <circle cx="50" cy="50" r="42" fill="#0b0e14" stroke="#232d42" stroke-width="2" />
          {#each COMPASS_POINTS as pt (pt.deg)}
            <circle
              cx={pt.x}
              cy={pt.y}
              r={view.hat.angleDeg === pt.deg ? 7 : 3.5}
              fill={view.hat.angleDeg === pt.deg ? "#22d3ee" : "#2d3a55"}
            />
          {/each}
          {#if view.needle}
            <line
              x1="50"
              y1="50"
              x2={view.needle.x2}
              y2={view.needle.y2}
              stroke="#22d3ee"
              stroke-width="3"
              stroke-linecap="round"
            />
          {/if}
          <circle
            cx="50"
            cy="50"
            r="11"
            fill={view.hat.angleDeg === null ? "#10b981" : "#171e2e"}
            stroke="#2d3a55"
            stroke-width="1.5"
          />
          <text
            x="50"
            y="54"
            text-anchor="middle"
            font-size="10"
            font-weight="700"
            fill={view.hat.angleDeg === null ? "#041016" : "#e6edf7"}
          >
            {view.compassLabel}
          </text>
        </svg>
        <div class="hat-meta">
          <div class="hat-name">{view.hat.name}</div>
          <div class="hat-deg mono">
            {view.hat.angleDeg === null ? "Centered" : `${view.hat.angleDeg}°`} (raw {view.hat.raw})
          </div>
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .hats-row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }

  .hat-card {
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: 8px 12px;
  }

  .hat-name {
    font-weight: 600;
    font-size: 12px;
  }

  .hat-deg {
    font-size: 11px;
    color: var(--text-secondary);
  }
</style>
