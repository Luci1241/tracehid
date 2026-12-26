<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import AxesPanel from "./lib/components/AxesPanel.svelte";
  import ButtonMatrix from "./lib/components/ButtonMatrix.svelte";
  import CircularityCanvas from "./lib/components/CircularityCanvas.svelte";
  import DeviceHeader from "./lib/components/DeviceHeader.svelte";
  import DeviceSidebar from "./lib/components/DeviceSidebar.svelte";
  import HatCompass from "./lib/components/HatCompass.svelte";
  import MouseKeyboardPanel from "./lib/components/MouseKeyboardPanel.svelte";
  import PollingCanvas from "./lib/components/PollingCanvas.svelte";
  import RawPacketLog from "./lib/components/RawPacketLog.svelte";
  import { InputStore } from "./lib/stores/inputStore.svelte";

  const store = new InputStore();
  let renameTrigger = $state(0);
  let dev = $derived(store.selectedDevice);
  let snap = $derived(store.snapshot);

  onMount(() => {
    void store.init();
  });

  onDestroy(() => {
    store.destroy();
  });

  async function handleContextRename(deviceId: string) {
    if (store.selectedDeviceId !== deviceId) {
      await store.selectDevice(deviceId);
    }
    renameTrigger += 1;
  }
</script>

<div class="app-shell">
  <DeviceSidebar
    devices={store.devices}
    selectedDeviceId={store.selectedDeviceId}
    activities={store.activities}
    mockModeEnabled={store.options.mockModeEnabled}
    onSelect={(id) => void store.selectDevice(id)}
    onToggleMock={(enabled) => void store.updateOptions({ mockModeEnabled: enabled })}
    onContextRename={(id) => void handleContextRename(id)}
    onContextClearAlias={(key) => void store.updateAlias(key, null)}
    onContextReset={async (id) => {
      await store.selectDevice(id);
      await store.reset("all");
    }}
  />

  <main class="workspace">
    {#if dev}
      <div class="inspector-scroll">
        <DeviceHeader
          device={dev}
          options={store.options}
          {renameTrigger}
          onSaveAlias={(key, alias) => void store.updateAlias(key, alias)}
          onUpdateOptions={(patch) => void store.updateOptions(patch)}
          onReset={(scope) => void store.reset(scope)}
        />

        {#if snap}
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

          {#if snap.mouse || snap.keyboard}
            <MouseKeyboardPanel mouse={snap.mouse} keyboard={snap.keyboard} />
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

          {#if dev.category !== "keyboard" && (snap.buttonCount > 0 || snap.mouse !== null || snap.buttonsPressed.length > 0 || snap.buttonsLatched.length > 0)}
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
