<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { performAction, toggleAutoStart } from "$lib/system";
  import { settings, supportedInhibitors, toggleInhibitor, togglePause } from "$lib/settings";
  import { actionOptions } from "$lib/actions";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Select from "$lib/components/Select.svelte";
  import Slider from "$lib/components/Slider.svelte";
  import Switch from "$lib/components/Switch.svelte";

  const SHUTDOWN_CONFIRM_MS = 3000;

  let confirmingShutdown = $state(false);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
      settings.load();
  });

  onDestroy(() => clearTimeout(confirmTimer));

  function onShutdownClick() {
      clearTimeout(confirmTimer);

      if (confirmingShutdown) {
          confirmingShutdown = false;
          performAction("shutdown");
          return;
      }

      confirmingShutdown = true;
      confirmTimer = setTimeout(() => (confirmingShutdown = false), SHUTDOWN_CONFIRM_MS);
  }
</script>

<TitleBar />
{#if $settings.isLoaded}
<main class="panel">
  <!-- Quick Actions -->
  <section class="settings-group">
    <h2 class="dfg-title-2">Quick Actions</h2>
      <div class="action-grid">
        <button class="dfg-button action-btn" onclick={() => performAction("sleep")}>Sleep Displays</button>
        <button class="dfg-button action-btn" onclick={() => performAction("lock")}>Lock</button>
        <button class="dfg-button action-btn" onclick={() => performAction("lock_and_sleep")}>Lock & Sleep</button>
        <button class="dfg-button action-btn" onclick={() => performAction("suspend")}>Suspend</button>
        <button
            class="dfg-button dfg-button-danger danger-btn {confirmingShutdown ? "is-confirming" : ""}"
            onclick={onShutdownClick}
        >
            {confirmingShutdown ? "Click again to shut down" : "Shutdown"}
        </button>
      </div>
  </section>

  <hr class="divider" />

  <!-- System Behaviors -->
  <section class="settings-group">
      <div class="row-between">
          <h2 class="dfg-title-2" id="autostart-label">Launch on Boot</h2>
          <Switch
              bind:checked={() => $settings.isAutostart, () => toggleAutoStart(settings)}
              ariaLabelledby="autostart-label"
          />
      </div>

      <div class="row-between">
          <h2 class="dfg-title-2" id="timer-label">Auto Timer</h2>
          <Switch
              bind:checked={() => !$settings.isPaused, () => togglePause(settings)}
              ariaLabelledby="timer-label"
          />
      </div>

      <div class="control-row">
          <span class="dfg-body-1" id="timeout-label">
              Idle Timeout: <span class="dfg-text-brand">{$settings.timeoutMinutes} min</span>
          </span>
          <Slider
              bind:value={$settings.timeoutMinutes}
              min={1}
              max={120}
              ariaLabelledby="timeout-label"
          />
      </div>

      <div class="control-row">
          <span class="dfg-body-1" id="action-label">Action on Timeout</span>
          <Select
              options={actionOptions}
              bind:value={$settings.selectedAction}
              ariaLabelledby="action-label"
          />
      </div>
  </section>

  {#if $supportedInhibitors.fullscreen || $supportedInhibitors.wakeLocks}
  <hr class="divider" />

  <section class="settings-group">
      <h2 class="dfg-title-2">Hold Off While</h2>

      {#if $supportedInhibitors.fullscreen}
      <div class="row-between">
          <div class="inhibitor-label">
              <span class="dfg-body-1" id="fullscreen-label">Fullscreen App</span>
              <span class="dfg-body-2 dfg-text-muted">Games, presentations, fullscreen video</span>
          </div>
          <Switch
              bind:checked={() => $settings.inhibitors.fullscreen, () => toggleInhibitor(settings, "fullscreen")}
              ariaLabelledby="fullscreen-label"
          />
      </div>
      {/if}

      {#if $supportedInhibitors.wakeLocks}
      <div class="row-between">
          <div class="inhibitor-label">
              <span class="dfg-body-1" id="wake-locks-label">App Keeping Screen On</span>
              <span class="dfg-body-2 dfg-text-muted">Video playback, calls, media players</span>
          </div>
          <Switch
              bind:checked={() => $settings.inhibitors.wakeLocks, () => toggleInhibitor(settings, "wakeLocks")}
              ariaLabelledby="wake-locks-label"
          />
      </div>
      {/if}
  </section>
  {/if}
</main>
{:else}
  <div class="loading-state">
      <span class="dfg-body-1 dfg-text-muted">Loading settings...</span>
  </div>
{/if}

<style lang="scss">
  .loading-state {
      display: flex;
      justify-content: center;
      align-items: center;
      height: 100vh;
  }

  .panel {
      display: flex;
      flex-direction: column;
      padding: 10px var(--dfg-space-5) var(--dfg-space-5);
      gap: var(--dfg-space-5);
  }

  .divider {
      border: 0;
      height: 1px;
      background: var(--dfg-border);
  }

  .settings-group {
      display: flex;
      flex-direction: column;
      gap: var(--dfg-space-4);

      .row-between {
          display: flex;
          justify-content: space-between;
          align-items: center;
      }

      .action-grid {
          display: grid;
          grid-template-columns: repeat(3, 1fr);
          gap: 10px;
      }

      .inhibitor-label {
          display: flex;
          flex-direction: column;
          gap: 2px;
      }

      .action-btn {
          padding: 10px 0;
      }

      .danger-btn {
          padding: 10px 0;
          grid-column: span 2;

          &.is-confirming {
              background: var(--dfg-danger);
              color: var(--dfg-on-danger);
          }
      }

      .control-row {
          display: flex;
          flex-direction: column;
          gap: 10px;
      }
  }
</style>