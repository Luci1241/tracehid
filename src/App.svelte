<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import AxesPanel from "./lib/components/AxesPanel.svelte";
  import ButtonMatrix from "./lib/components/ButtonMatrix.svelte";
  import CircularityCanvas from "./lib/components/CircularityCanvas.svelte";
  import DeviceHeader from "./lib/components/DeviceHeader.svelte";
  import DeviceSidebar from "./lib/components/DeviceSidebar.svelte";
  import DiagnosticLabs from "./lib/components/DiagnosticLabs.svelte";
  import HatCompass from "./lib/components/HatCompass.svelte";
  import MouseKeyboardPanel from "./lib/components/MouseKeyboardPanel.svelte";
  import OverviewGrid from "./lib/components/OverviewGrid.svelte";
  import PollingCanvas from "./lib/components/PollingCanvas.svelte";
  import RawPacketLog from "./lib/components/RawPacketLog.svelte";
  import { InputStore } from "./lib/stores/inputStore.svelte";

  const store = new InputStore();
  let renameTrigger = $state(0);
  let activeTab = $state<"telemetry" | "labs">("telemetry");

  let dev = $derived(store.selectedDevice);
  let snap = $derived(store.snapshot);

  // Only show Mouse Sensor Telemetry on composite keyboard/mouse receivers once mouse activity actually occurs
  let hasMouseActivity = $derived(
    snap?.mouse != null &&
      (snap.mouse.totalDx !== 0 ||
        snap.mouse.totalDy !== 0 ||
        snap.mouse.wheelV !== 0 ||
        snap.mouse.wheelH !== 0 ||
        snap.mouse.buttonsMask !== 0),
  );
  let showMousePanel = $derived(
    snap?.mouse != null && (hasMouseActivity || snap.keyboard === null),
  );
  let showButtonsPanel = $derived(
    snap != null &&
      (snap.buttonsPressed.length > 0 ||
        snap.buttonsLatched.length > 0 ||
        (snap.keyboard === null &&
          dev?.category !== "keyboard" &&
          (snap.buttonCount > 0 || snap.mouse !== null))),
  );

  function handleGlobalKeydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    const isEditable =
      target !== null &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.tagName === "SELECT" ||
        target.isContentEditable);

    // Always block browser refresh / find / print / devtools-style shortcuts inside the tester
    const blockedAlways =
      e.key === "F1" ||
      e.key === "F3" ||
      e.key === "F5" ||
      e.key === "F6" ||
      e.key === "F7" ||
      e.key === "F11" ||
      e.key === "F12" ||
      e.key === "ContextMenu" ||
      ((e.ctrlKey || e.metaKey) &&
        ["r", "R", "f", "F", "p", "P", "s", "S", "u", "U", "g", "G", "h", "H", "j", "J"].includes(
          e.key,
        )) ||
      (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight"));

    if (blockedAlways) {
      e.preventDefault();
      e.stopPropagation();
      return;
    }

    // When not typing in Rename/Filter inputs, block navigation keys so testing any key is disruption-free
    if (!isEditable) {
      const isFunctionKey = /^F([1-9]|1[0-2])$/.test(e.key);
      const isNavKey = [
        "Tab",
        " ",
        "Backspace",
        "Alt",
        "Meta",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "/",
        "'",
      ].includes(e.key);
      if (isFunctionKey || isNavKey) {
        e.preventDefault();
      }
    }
  }

  onMount(() => {
    window.addEventListener("keydown", handleGlobalKeydown, { capture: true });
    void store.init();
  });

  onDestroy(() => {
    window.removeEventListener("keydown", handleGlobalKeydown, { capture: true });
    store.destroy();
  });

  async function handleContextRename(deviceId: string) {
    if (store.options.overviewMode) {
      await store.updateOptions({ overviewMode: false });
    }
    if (store.selectedDeviceId !== deviceId) {
      await store.selectDevice(deviceId);
    }
    renameTrigger += 1;
  }

  async function openFromOverview(deviceId: string) {
    await store.selectDevice(deviceId);
    await store.updateOptions({ overviewMode: false });
  }
</script>

<div class="app-shell">
  <DeviceSidebar
    devices={store.devices}
    selectedDeviceId={store.selectedDeviceId}
    activities={store.activities}
    mockModeEnabled={store.options.mockModeEnabled}
    overviewMode={store.options.overviewMode}
    onSelect={(id) => {
      void store.selectDevice(id);
      if (store.options.overviewMode) {
        void store.updateOptions({ overviewMode: false });
      }
    }}
    onToggleOverview={(enabled) => void store.updateOptions({ overviewMode: enabled })}
    onToggleMock={(enabled) => void store.updateOptions({ mockModeEnabled: enabled })}
    onContextRename={(id) => void handleContextRename(id)}
    onContextToggleHidden={(key, hidden) => void store.setHidden(key, hidden)}
    onContextClearAlias={(key) => void store.updateAlias(key, null)}
    onContextReset={async (id) => {
      await store.selectDevice(id);
      await store.reset("all");
    }}
  />

  <main class="workspace">
    {#if store.options.overviewMode}
      <OverviewGrid
        devices={store.devices}
        cards={store.overviewCards}
        onOpenInspector={(id) => void openFromOverview(id)}
      />
    {:else if dev}
      <div class="inspector-scroll">
        <DeviceHeader
          device={dev}
          options={store.options}
          {renameTrigger}
          onSaveAlias={(key, alias) => void store.updateAlias(key, alias)}
          onToggleHidden={(key, hidden) => void store.setHidden(key, hidden)}
          onExport={(fmt) => void store.exportReport(fmt)}
          onUpdateOptions={(patch) => void store.updateOptions(patch)}
          onReset={(scope) => void store.reset(scope)}
        />

        {#if snap}
          <div class="sub-tabs">
            <button
              type="button"
              class={activeTab === "telemetry" ? "sub-tab active" : "sub-tab"}
              onclick={() => (activeTab = "telemetry")}
            >
              Live Telemetry
            </button>
            <button
              type="button"
              class={activeTab === "labs" ? "sub-tab active" : "sub-tab"}
              onclick={() => (activeTab = "labs")}
            >
              Diagnostic Labs
            </button>
          </div>

          {#if activeTab === "telemetry"}
            <div class="top-grid">
              {#if snap.circularity}
                <CircularityCanvas
                  circularity={snap.circularity}
                  axes={snap.axes}
                  onSelectAxes={(x, y) => void store.setCircularityAxes(x, y)}
                  onReset={(scope) => void store.reset(scope)}
                />
              {/if}
              <PollingCanvas
                polling={snap.polling}
                onReset={(scope) => void store.reset(scope)}
              />
            </div>

            {#if showMousePanel || snap.keyboard}
              <MouseKeyboardPanel
                mouse={showMousePanel ? snap.mouse : null}
                keyboard={snap.keyboard}
              />
            {/if}

            {#if snap.axes.length > 0}
              <AxesPanel
                axes={snap.axes}
                onReset={(scope) => void store.reset(scope)}
              />
            {/if}

            {#if snap.hats.length > 0}
              <HatCompass hats={snap.hats} />
            {/if}

            {#if showButtonsPanel}
              <ButtonMatrix
                deviceCategory={dev.category}
                pressed={snap.buttonsPressed}
                latched={snap.buttonsLatched}
                pressCounts={snap.buttonPressCounts}
                onReset={(scope) => void store.reset(scope)}
              />
            {/if}

            <RawPacketLog
              packets={snap.rawPackets}
              enabled={store.options.rawLogEnabled}
              onToggleEnabled={(enabled) =>
                void store.updateOptions({ rawLogEnabled: enabled })}
              onReset={(scope) => void store.reset(scope)}
            />
          {:else}
            <DiagnosticLabs
              device={dev}
              snapshot={snap}
              onSetBounceThreshold={(ms) => void store.setBounceThreshold(ms)}
              onSetRumble={(id, l, r) => void store.setRumble(id, l, r)}
              onReset={(scope) => void store.reset(scope)}
            />
          {/if}
        {:else}
          <section class="panel waiting">
            <h2>Waiting for input from {dev.displayName}…</h2>
            <p>
              Move an axis, press a button, or move the device to populate live
              microsecond polling and telemetry diagnostics.
            </p>
          </section>
        {/if}
      </div>
    {:else}
      <div class="empty-state">
        <h2>No Input Device Selected</h2>
        <p>
          Plug in any USB/HID peripheral (HOTAS, throttle, rudder pedals, wheel,
          gamepad, mouse, or keyboard) — hot-plugging is detected automatically.
        </p>
        <button
          type="button"
          class="btn warn"
          onclick={() => void store.updateOptions({ mockModeEnabled: true })}
        >
          Enable Demo Devices (Mock)
        </button>
      </div>
    {/if}

    {#if store.toast}
      <div class="toast">{store.toast}</div>
    {/if}
  </main>
</div>

<style>
  .app-shell {
    display: flex;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
  }

  .workspace {
    position: relative;
    flex: 1;
    min-width: 0;
    height: 100%;
    overflow: hidden;
    background: var(--bg-canvas);
  }

  .inspector-scroll {
    height: 100%;
    overflow-y: auto;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .sub-tabs {
    display: flex;
    gap: 6px;
    border-bottom: 1px solid var(--border-subtle);
    padding-bottom: 6px;
  }

  .sub-tab {
    padding: 5px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .sub-tab:hover {
    background: var(--bg-panel);
    color: var(--text-primary);
  }

  .sub-tab.active {
    background: var(--accent-cyan-dim);
    border-color: rgba(34, 211, 238, 0.45);
    color: var(--accent-cyan);
  }

  .top-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(360px, 1fr));
    gap: 12px;
  }

  .waiting {
    padding: 36px 24px;
    text-align: center;
    color: var(--text-secondary);
  }

  .waiting h2 {
    margin: 0 0 6px;
    font-size: 15px;
    color: var(--text-primary);
  }

  .waiting p {
    margin: 0;
    font-size: 12.5px;
  }

  .empty-state {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px;
    text-align: center;
    color: var(--text-secondary);
  }

  .empty-state h2 {
    margin: 0;
    color: var(--text-primary);
    font-size: 18px;
  }

  .empty-state p {
    max-width: 440px;
    margin: 0 0 6px;
  }

  .toast {
    position: fixed;
    bottom: 18px;
    right: 22px;
    padding: 8px 14px;
    border-radius: var(--radius-sm);
    background: var(--bg-elevated);
    border: 1px solid var(--accent-cyan);
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 500;
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.45);
    z-index: 50;
  }
</style>
