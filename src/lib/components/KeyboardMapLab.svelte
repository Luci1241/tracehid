<script lang="ts">
  import { formatHz, formatUs } from "../format";
  import type { DeviceLabStats, KeyboardState } from "../types";

  let {
    keyboard,
    labs,
  }: {
    keyboard: KeyboardState;
    labs: DeviceLabStats;
  } = $props();

  type KeyDef = { vk: number; label: string; w?: number };

  const ROWS: KeyDef[][] = [
    [
      { vk: 0x1b, label: "ESC" },
      { vk: 0x70, label: "F1" }, { vk: 0x71, label: "F2" }, { vk: 0x72, label: "F3" }, { vk: 0x73, label: "F4" },
      { vk: 0x74, label: "F5" }, { vk: 0x75, label: "F6" }, { vk: 0x76, label: "F7" }, { vk: 0x77, label: "F8" },
      { vk: 0x78, label: "F9" }, { vk: 0x79, label: "F10" }, { vk: 0x7a, label: "F11" }, { vk: 0x7b, label: "F12" },
    ],
    [
      { vk: 0xc0, label: "`" },
      { vk: 0x31, label: "1" }, { vk: 0x32, label: "2" }, { vk: 0x33, label: "3" }, { vk: 0x34, label: "4" },
      { vk: 0x35, label: "5" }, { vk: 0x36, label: "6" }, { vk: 0x37, label: "7" }, { vk: 0x38, label: "8" },
      { vk: 0x39, label: "9" }, { vk: 0x30, label: "0" }, { vk: 0xbd, label: "-" }, { vk: 0xbb, label: "=" },
      { vk: 0x08, label: "BKSP", w: 1.8 },
    ],
    [
      { vk: 0x09, label: "TAB", w: 1.4 },
      { vk: 0x51, label: "Q" }, { vk: 0x57, label: "W" }, { vk: 0x45, label: "E" }, { vk: 0x52, label: "R" },
      { vk: 0x54, label: "T" }, { vk: 0x59, label: "Y" }, { vk: 0x55, label: "U" }, { vk: 0x49, label: "I" },
      { vk: 0x4f, label: "O" }, { vk: 0x50, label: "P" }, { vk: 0xdb, label: "[" }, { vk: 0xdd, label: "]" },
      { vk: 0xdc, label: "\\", w: 1.4 },
    ],
    [
      { vk: 0x14, label: "CAPS", w: 1.7 },
      { vk: 0x41, label: "A" }, { vk: 0x53, label: "S" }, { vk: 0x44, label: "D" }, { vk: 0x46, label: "F" },
      { vk: 0x47, label: "G" }, { vk: 0x48, label: "H" }, { vk: 0x4a, label: "J" }, { vk: 0x4b, label: "K" },
      { vk: 0x4c, label: "L" }, { vk: 0xba, label: ";" }, { vk: 0xde, label: "'" },
      { vk: 0x0d, label: "ENTER", w: 2.1 },
    ],
    [
      { vk: 0x10, label: "SHIFT", w: 2.1 },
      { vk: 0x5a, label: "Z" }, { vk: 0x58, label: "X" }, { vk: 0x43, label: "C" }, { vk: 0x56, label: "V" },
      { vk: 0x42, label: "B" }, { vk: 0x4e, label: "N" }, { vk: 0x4d, label: "M" }, { vk: 0xbc, label: "," },
      { vk: 0xbe, label: "." }, { vk: 0xbf, label: "/" },
      { vk: 0x26, label: "↑" },
      { vk: 0xa1, label: "RSHIFT", w: 1.7 },
    ],
    [
      { vk: 0x11, label: "CTRL", w: 1.3 },
      { vk: 0x5b, label: "WIN", w: 1.2 },
      { vk: 0x12, label: "ALT", w: 1.2 },
      { vk: 0x20, label: "SPACE", w: 5.8 },
      { vk: 0x25, label: "←" },
      { vk: 0x28, label: "↓" },
      { vk: 0x27, label: "→" },
    ],
  ];

  let activeSet = $derived(new Set(keyboard.activeKeys.map((k) => k.vkey)));
  let seenSet = $derived(new Set(labs.keySeenVkeys));

  function keyClass(vk: number): string {
    if (activeSet.has(vk)) return "k-cap mono active";
    if (seenSet.has(vk)) return "k-cap mono seen";
    return "k-cap mono";
  }
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">Interactive Keyboard NKRO &amp; Scan-Rate Lab</h2>
    <div class="kb-metrics mono">
      <span class="badge cyan">Peak NKRO: {keyboard.maxRolloverSeen}</span>
      <span class="badge emerald">Seen: {labs.keySeenVkeys.length}</span>
      <span class="badge">Strokes: {labs.keyTotalStrokes}</span>
      <span class="badge">
        Min Hold: {labs.keyShortestHoldUs ? formatUs(labs.keyShortestHoldUs) : "—"}
      </span>
      {#if labs.keyEstScanHz}
        <span class="badge cyan">Est. ≥ {formatHz(labs.keyEstScanHz)}</span>
      {/if}
    </div>
  </div>

  <div class="kb-board">
    {#each ROWS as row, rIdx (rIdx)}
      <div class="kb-row">
        {#each row as key (`${rIdx}-${key.vk}`)}
          <div class={keyClass(key.vk)} style={`flex-grow: ${key.w ?? 1}`}>
            {key.label}
          </div>
        {/each}
      </div>
    {/each}
  </div>
</section>

<style>
  .kb-metrics {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .kb-board {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    overflow-x: auto;
  }

  .kb-row {
    display: flex;
    gap: 5px;
    min-width: 620px;
  }

  .k-cap {
    flex: 1 1 0;
    height: 34px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-elevated);
    color: var(--text-muted);
    font-size: 10px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    transition: background 0.06s ease, border-color 0.06s ease, color 0.06s ease;
  }

  .k-cap.seen {
    border-color: rgba(16, 185, 129, 0.55);
    background: rgba(16, 185, 129, 0.1);
    color: var(--accent-emerald);
  }

  .k-cap.active {
    border-color: var(--accent-cyan);
    background: var(--accent-cyan);
    color: #041016;
    box-shadow: 0 0 10px rgba(34, 211, 238, 0.55);
  }
</style>
