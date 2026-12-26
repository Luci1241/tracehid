<script lang="ts">
  import { hatCompassLabel } from "../format";
  import type { HatState } from "../types";

  let { hats }: { hats: HatState[] } = $props();
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">POV Hats ({hats.length})</h2>
  </div>
  <div class="hats-row">
    {#each hats as hat (hat.id)}
      {@const angle = hat.angleDeg}
      <div class="hat-card">
        <svg viewBox="0 0 100 100" width="96" height="96">
          <circle cx="50" cy="50" r="42" fill="#0b0e14" stroke="#232d42" stroke-width="2" />
          {#each [0, 45, 90, 135, 180, 225, 270, 315] as deg (deg)}
            {@const rad = ((deg - 90) * Math.PI) / 180}
            {@const x = 50 + Math.cos(rad) * 32}
            {@const y = 50 + Math.sin(rad) * 32}
            <circle
              cx={x}
              cy={y}
              r={angle === deg ? 7 : 3.5}
              fill={angle === deg ? "#22d3ee" : "#2d3a55"}
            />
          {/each}
          {#if angle !== null}
            {@const rad = ((angle - 90) * Math.PI) / 180}
            <line
              x1="50"
              y1="50"
              x2={50 + Math.cos(rad) * 28}
              y2={50 + Math.sin(rad) * 28}
              stroke="#22d3ee"
              stroke-width="3"
              stroke-linecap="round"
            />
          {/if}
          <circle
            cx="50"
            cy="50"
            r="11"
            fill={angle === null ? "#10b981" : "#171e2e"}
            stroke="#2d3a55"
            stroke-width="1.5"
          />
          <text
            x="50"
            y="54"
            text-anchor="middle"
            font-size="10"
            font-weight="700"
            fill={angle === null ? "#041016" : "#e6edf7"}
          >
            {hatCompassLabel(angle)}
          </text>
        </svg>
        <div class="hat-meta">
          <div class="hat-name">{hat.name}</div>
          <div class="hat-deg mono">
            {angle === null ? "Centered" : `${angle}°`} (raw {hat.raw})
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
