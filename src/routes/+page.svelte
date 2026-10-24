<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { performAction, toggleAutoStart } from "$lib/system";
  import { settings, supportedInhibitors, toggleInhibitor, togglePause } from "$lib/settings";
  import { actionOptions } from "$lib/actions";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Select from "$lib/components/Select.svelte";
  import Slider from "$lib/components/Slider.svelte";
  import Switch from "$lib/components/Switch.svelte";
  import NumberInput from "$lib/components/NumberInput.svelte";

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
  <section class="group">
      <h2 class="dfg-title-3">Quick Actions</h2>
      <div class="action-grid">
          <button class="dfg-button action-btn" onclick={() => performAction("sleep")}>Sleep Displays</button>
          <button class="dfg-button action-btn" onclick={() => performAction("lock")}>Lock</button>
          <button class="dfg-button action-btn" onclick={() => performAction("lock_and_sleep")}>Lock & Sleep</button>
          <button class="dfg-button action-btn" onclick={() => performAction("suspend")}>Suspend</button>
          <button
              class="dfg-button dfg-button-danger action-btn {confirmingShutdown ? "is-confirming" : ""}"
              onclick={onShutdownClick}
          >
              {confirmingShutdown ? "Click to confirm" : "Shutdown"}
          </button>
      </div>
  </section>

  <section class="group">
      <h2 class="dfg-title-3">Timer</h2>
      <div class="card">
          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="timer-label">Auto Timer</span>
                  <span class="dfg-body-3 dfg-text-muted">Run an action once you've been idle</span>
              </div>
              <Switch
                  bind:checked={() => !$settings.isPaused, () => togglePause(settings)}
                  ariaLabelledby="timer-label"
              />
          </div>

          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="timeout-label">Idle Timeout</span>
                  <span class="dfg-body-3 dfg-text-muted">How long to wait without any input</span>
              </div>
              <div class="row-control">
                  <Slider
                      bind:value={$settings.timeoutMinutes}
                      min={1}
                      max={120}
                      ariaLabelledby="timeout-label"
                  />
                  <NumberInput
                      bind:value={$settings.timeoutMinutes}
                      min={1}
                      max={120}
                      suffix="min"
                      ariaLabelledby="timeout-label"
                  />
              </div>
          </div>

          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="action-label">Action on Timeout</span>
                  <span class="dfg-body-3 dfg-text-muted">What happens when the timer runs out</span>
              </div>
              <div class="row-control">
                  <Select
                      options={actionOptions}
                      bind:value={$settings.selectedAction}
                      ariaLabelledby="action-label"
                  />
              </div>
          </div>
      </div>
  </section>

  {#if $supportedInhibitors.fullscreen || $supportedInhibitors.wakeLocks}
  <section class="group">
      <h2 class="dfg-title-3">Hold Off While</h2>
      <div class="card">
          {#if $supportedInhibitors.fullscreen}
          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="fullscreen-label">Fullscreen App</span>
                  <span class="dfg-body-3 dfg-text-muted">Games, presentations, fullscreen video</span>
              </div>
              <Switch
                  bind:checked={() => $settings.inhibitors.fullscreen, () => toggleInhibitor(settings, "fullscreen")}
                  ariaLabelledby="fullscreen-label"
              />
          </div>
          {/if}

          {#if $supportedInhibitors.wakeLocks}
          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="wake-locks-label">App Keeping Screen On</span>
                  <span class="dfg-body-3 dfg-text-muted">Video playback, calls, media players</span>
              </div>
              <Switch
                  bind:checked={() => $settings.inhibitors.wakeLocks, () => toggleInhibitor(settings, "wakeLocks")}
                  ariaLabelledby="wake-locks-label"
              />
          </div>
          {/if}
      </div>
  </section>
  {/if}

  <section class="group">
      <h2 class="dfg-title-3">General</h2>
      <div class="card">
          <div class="row">
              <div class="row-label">
                  <span class="dfg-body-2" id="autostart-label">Launch on Boot</span>
                  <span class="dfg-body-3 dfg-text-muted">Start in the tray when you sign in</span>
              </div>
              <Switch
                  bind:checked={() => $settings.isAutostart, () => toggleAutoStart(settings)}
                  ariaLabelledby="autostart-label"
              />
          </div>
      </div>
  </section>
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
      flex-grow: 1;
  }

  .panel {
      display: flex;
      flex-direction: column;
      padding: var(--dfg-space-4) var(--dfg-space-5) var(--dfg-space-5);
      gap: var(--dfg-space-5);
  }

  .group {
      display: flex;
      flex-direction: column;
      gap: var(--dfg-space-2);
  }

  .action-grid {
      display: grid;
      grid-template-columns: repeat(5, 1fr);
      gap: var(--dfg-space-2);
  }

  .action-btn {
      padding: 10px 0;
  }

  .is-confirming {
      background: var(--dfg-danger);
      color: var(--dfg-on-danger);
  }

  .card {
      display: flex;
      flex-direction: column;
      border-radius: var(--dfg-radius-lg);
      background: var(--dfg-surface-sunken);
  }

  .row {
      display: flex;
      justify-content: space-between;
      align-items: center;
      gap: var(--dfg-space-5);
      min-height: 60px;
      padding: var(--dfg-space-3) var(--dfg-space-4);

      & + .row {
          border-top: 1px solid var(--dfg-border);
      }
  }

  .row-label {
      display: flex;
      flex-direction: column;
  }

  .row-control {
      display: flex;
      align-items: center;
      gap: var(--dfg-space-3);
      width: 280px;
      flex-shrink: 0;
  }
</style>
