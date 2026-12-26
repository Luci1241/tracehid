<script lang="ts">
  import { formatHz, formatUs } from "../format";
  import type { DeviceLabStats, KeyboardState, ResetScope } from "../types";

  let {
    keyboard,
    labs,
    onReset,
  }: {
    keyboard: KeyboardState;
    labs: DeviceLabStats;
    onReset?: (scope: ResetScope) => void;
  } = $props();

  type KeyDef = { vk: number | null; label: string; w?: number };

  // Authentic full-size 104-key ANSI layout (Main 15u + Nav/Arrow 3u + Numpad 4u)
  const MAIN_ROWS: KeyDef[][] = [
    // Function row with real ANSI gaps
    [
      { vk: 0x1b, label: "ESC", w: 1 },
      { vk: null, label: "", w: 1 },
      { vk: 0x70, label: "F1" }, { vk: 0x71, label: "F2" }, { vk: 0x72, label: "F3" }, { vk: 0x73, label: "F4" },
      { vk: null, label: "", w: 0.5 },
      { vk: 0x74, label: "F5" }, { vk: 0x75, label: "F6" }, { vk: 0x76, label: "F7" }, { vk: 0x77, label: "F8" },
      { vk: null, label: "", w: 0.5 },
      { vk: 0x78, label: "F9" }, { vk: 0x79, label: "F10" }, { vk: 0x7a, label: "F11" }, { vk: 0x7b, label: "F12" },
    ],
    [
      { vk: 0xc0, label: "`" },
      { vk: 0x31, label: "1" }, { vk: 0x32, label: "2" }, { vk: 0x33, label: "3" }, { vk: 0x34, label: "4" },
      { vk: 0x35, label: "5" }, { vk: 0x36, label: "6" }, { vk: 0x37, label: "7" }, { vk: 0x38, label: "8" },
      { vk: 0x39, label: "9" }, { vk: 0x30, label: "0" }, { vk: 0xbd, label: "-" }, { vk: 0xbb, label: "=" },
      { vk: 0x08, label: "BKSP", w: 2 },
    ],
    [
      { vk: 0x09, label: "TAB", w: 1.5 },
      { vk: 0x51, label: "Q" }, { vk: 0x57, label: "W" }, { vk: 0x45, label: "E" }, { vk: 0x52, label: "R" },
      { vk: 0x54, label: "T" }, { vk: 0x59, label: "Y" }, { vk: 0x55, label: "U" }, { vk: 0x49, label: "I" },
      { vk: 0x4f, label: "O" }, { vk: 0x50, label: "P" }, { vk: 0xdb, label: "[" }, { vk: 0xdd, label: "]" },
      { vk: 0xdc, label: "\\", w: 1.5 },
    ],
    [
      { vk: 0x14, label: "CAPS", w: 1.75 },
      { vk: 0x41, label: "A" }, { vk: 0x53, label: "S" }, { vk: 0x44, label: "D" }, { vk: 0x46, label: "F" },
      { vk: 0x47, label: "G" }, { vk: 0x48, label: "H" }, { vk: 0x4a, label: "J" }, { vk: 0x4b, label: "K" },
      { vk: 0x4c, label: "L" }, { vk: 0xba, label: ";" }, { vk: 0xde, label: "'" },
      { vk: 0x0d, label: "ENTER", w: 2.25 },
    ],
    [
      { vk: 0xa0, label: "LSHIFT", w: 2.25 },
      { vk: 0x5a, label: "Z" }, { vk: 0x58, label: "X" }, { vk: 0x43, label: "C" }, { vk: 0x56, label: "V" },
      { vk: 0x42, label: "B" }, { vk: 0x4e, label: "N" }, { vk: 0x4d, label: "M" }, { vk: 0xbc, label: "," },
      { vk: 0xbe, label: "." }, { vk: 0xbf, label: "/" },
      { vk: 0xa1, label: "RSHIFT", w: 2.75 },
    ],
    [
      { vk: 0xa2, label: "LCTRL", w: 1.25 },
      { vk: 0x5b, label: "LWIN", w: 1.25 },
      { vk: 0xa4, label: "LALT", w: 1.25 },
      { vk: 0x20, label: "SPACE", w: 6.25 },
      { vk: 0xa5, label: "RALT", w: 1.25 },
      { vk: 0x5c, label: "RWIN", w: 1.25 },
      { vk: 0x5d, label: "MENU", w: 1.25 },
      { vk: 0xa3, label: "RCTRL", w: 1.25 },
    ],
  ];

  const NAV_ROWS: KeyDef[][] = [
    [{ vk: 0x2c, label: "PRTSC" }, { vk: 0x91, label: "SCRLK" }, { vk: 0x13, label: "PAUSE" }],
    [{ vk: 0x2d, label: "INS" }, { vk: 0x24, label: "HOME" }, { vk: 0x21, label: "PGUP" }],
    [{ vk: 0x2e, label: "DEL" }, { vk: 0x23, label: "END" }, { vk: 0x22, label: "PGDN" }],
    [{ vk: null, label: "" }, { vk: null, label: "" }, { vk: null, label: "" }],
    [{ vk: null, label: "" }, { vk: 0x26, label: "↑" }, { vk: null, label: "" }],
    [{ vk: 0x25, label: "←" }, { vk: 0x28, label: "↓" }, { vk: 0x27, label: "→" }],
  ];

  let activeSet = $derived(new Set(keyboard.activeKeys.map((k) => k.vkey)));
  let seenSet = $derived(new Set(labs.keySeenVkeys));

  function keyClass(vk: number | null): string {
    if (vk === null) return "k-spacer";
    if (activeSet.has(vk)) return "k-cap mono active";
    if (seenSet.has(vk)) return "k-cap mono seen";
    return "k-cap mono";
  }

  function npClass(vk: number, extra = ""): string {
    const base = activeSet.has(vk)
      ? "k-cap mono active"
      : seenSet.has(vk)
        ? "k-cap mono seen"
        : "k-cap mono";
    return extra ? `${base} ${extra}` : base;
  }
</script>

<section class="panel">
  <div class="panel-header">
    <h2 class="panel-title">Full 100% ANSI Keyboard NKRO &amp; Scan-Rate Lab</h2>
    <div class="kb-metrics mono">
      <span class="badge cyan">Peak NKRO: {keyboard.maxRolloverSeen}</span>
      <span class="badge emerald">Seen: {labs.keySeenVkeys.length}/104</span>
      <span class="badge">Strokes: {labs.keyTotalStrokes}</span>
      <span class="badge">
        Min Hold: {labs.keyShortestHoldUs ? formatUs(labs.keyShortestHoldUs) : "—"}
      </span>
      {#if labs.keyEstScanHz}
        <span class="badge cyan">Est. ≥ {formatHz(labs.keyEstScanHz)}</span>
      {/if}
      {#if onReset}
        <button type="button" class="btn btn-ghost" onclick={() => onReset("labs")}>
          Reset
        </button>
      {/if}
    </div>
  </div>

  <div class="kb-scroll">
    <div class="kb-full">
      <!-- Zone 1: Main 15u ANSI block -->
      <div class="zone-main">
        {#each MAIN_ROWS as row, rIdx (rIdx)}
          <div class="kb-row">
            {#each row as key, kIdx (`m-${rIdx}-${kIdx}`)}
              <div class={keyClass(key.vk)} style={`flex-grow: ${key.w ?? 1}`}>
                {key.label}
              </div>
            {/each}
          </div>
        {/each}
      </div>

      <!-- Zone 2: Navigation & Arrow cluster (3u) -->
      <div class="zone-nav">
        {#each NAV_ROWS as row, rIdx (rIdx)}
          <div class="kb-row">
            {#each row as key, kIdx (`n-${rIdx}-${kIdx}`)}
              <div class={keyClass(key.vk)}>
                {key.label}
              </div>
            {/each}
          </div>
        {/each}
      </div>

      <!-- Zone 3: Full Numpad block (4u with tall + / Enter and 2u 0) -->
      <div class="zone-numpad">
        <div class="k-spacer np-empty-row"></div>
        <div class={npClass(0x90)}>NUM</div>
        <div class={npClass(0x6f)}>/</div>
        <div class={npClass(0x6a)}>*</div>
        <div class={npClass(0x6d)}>-</div>

        <div class={npClass(0x67)}>7</div>
        <div class={npClass(0x68)}>8</div>
        <div class={npClass(0x69)}>9</div>
        <div class={npClass(0x6b, "tall")}>+</div>

        <div class={npClass(0x64)}>4</div>
        <div class={npClass(0x65)}>5</div>
        <div class={npClass(0x66)}>6</div>

        <div class={npClass(0x61)}>1</div>
        <div class={npClass(0x62)}>2</div>
        <div class={npClass(0x63)}>3</div>
        <div class={npClass(0xe00d, "tall")}>ENT</div>

        <div class={npClass(0x60, "wide")}>0</div>
        <div class={npClass(0x6e)}>.</div>
      </div>
    </div>
  </div>
</section>

<style>
  .kb-metrics {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .kb-scroll {
    overflow-x: auto;
    padding: 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
  }

  .kb-full {
    display: grid;
    grid-template-columns: 15fr 3fr 4fr;
    gap: 14px;
    min-width: 920px;
  }

  .zone-main,
  .zone-nav {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .kb-row {
    display: flex;
    gap: 4px;
    height: 36px;
  }

  .zone-numpad {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: repeat(6, 36px);
    gap: 4px;
  }

  .np-empty-row {
    grid-column: 1 / -1;
  }

  .k-spacer {
    flex: 1 1 0;
    pointer-events: none;
  }

  .k-cap {
    flex: 1 1 0;
    height: 36px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-elevated);
    color: var(--text-muted);
    font-size: 9.5px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    white-space: nowrap;
    transition: background 0.06s ease, border-color 0.06s ease, color 0.06s ease;
  }

  .k-cap.tall {
    grid-row: span 2;
    height: 100%;
  }

  .k-cap.wide {
    grid-column: span 2;
  }

  .k-cap.seen {
    border-color: rgba(16, 185, 129, 0.55);
    background: rgba(16, 185, 129, 0.12);
    color: var(--accent-emerald);
  }

  .k-cap.active {
    border-color: var(--accent-cyan);
    background: var(--accent-cyan);
    color: #041016;
    box-shadow: 0 0 10px rgba(34, 211, 238, 0.55);
  }
</style>
