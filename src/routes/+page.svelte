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
      <h2 class="dfg-overline dfg-text-secondary group-title">Quick Actions</h2>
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
      <h2 class="dfg-overline dfg-text-secondary group-title">Timer</h2>
      <div class="dfg-card dfg-list">
          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">Auto Timer</span>
                  <span class="dfg-list-row-description">Run an action once you've been idle</span>
              </div>
              <Switch
                  bind:checked={() => !$settings.isPaused, () => togglePause(settings)}
                  ariaLabelledby="timer-label"
              />
          </div>

          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">Idle Timeout</span>
                  <span class="dfg-list-row-description">How long to wait without any input</span>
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

          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">Action on Timeout</span>
                  <span class="dfg-list-row-description">What happens when the timer runs out</span>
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
      <h2 class="dfg-overline dfg-text-secondary group-title">Hold Off While</h2>
      <div class="dfg-card dfg-list">
          {#if $supportedInhibitors.fullscreen}
          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">Fullscreen App</span>
                  <span class="dfg-list-row-description">Games, presentations, fullscreen video</span>
              </div>
              <Switch
                  bind:checked={() => $settings.inhibitors.fullscreen, () => toggleInhibitor(settings, "fullscreen")}
                  ariaLabelledby="fullscreen-label"
              />
          </div>
          {/if}

          {#if $supportedInhibitors.wakeLocks}
          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">App Keeping Screen On</span>
                  <span class="dfg-list-row-description">Video playback, calls, media players</span>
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
      <h2 class="dfg-overline dfg-text-secondary group-title">General</h2>
      <div class="dfg-card dfg-list">
          <div class="dfg-list-row">
              <div class="dfg-list-row-text">
                  <span class="dfg-list-row-title" id="">Launch on Boot</span>
                  <span class="dfg-list-row-description">Start in the tray when you sign in</span>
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
      <span class="dfg-body-base dfg-text-muted">Loading settings...</span>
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
      padding: var(--dfg-space-4) var(--dfg-space-6) var(--dfg-space-6);
      gap: var(--dfg-space-6);
  }

  .group {
      display: flex;
      flex-direction: column;
      gap: var(--dfg-space-2);
  }

  .group-title {
      padding-left: var(--dfg-space-1);
  }

  .action-grid {
      display: grid;
      grid-template-columns: repeat(5, 1fr);
      gap: var(--dfg-space-2);
  }

  .action-btn {
      height: var(--dfg-size-control-lg);
  }

  .is-confirming {
      --_bg: var(--dfg-status-error-solid);
      --_fg: var(--dfg-status-error-on-solid);

      box-shadow: none;
  }

  .row-control {
      display: flex;
      align-items: center;
      gap: var(--dfg-space-3);
      width: 280px;
      flex-shrink: 0;
  }
</style>
