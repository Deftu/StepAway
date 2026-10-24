<script lang="ts">
    import { onDestroy, onMount } from 'svelte';
    import { listen } from '@tauri-apps/api/event';
    import { fade } from 'svelte/transition';
    import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
    import { warningVerbs, type Action } from '$lib/actions';

    let remaining = $state(15);
    let action = $state<Action>('sleep');
    let active = $state(false);

    let listenTickCallback: () => void;
    let listenHideCallback: () => void;

    const window = getCurrentWebviewWindow();

    onMount(async () => {
        listenTickCallback = await listen<{ remaining: number; action: Action }>('warning-tick', (event) => {
            remaining = event.payload.remaining;
            action = event.payload.action;
            active = true;
        });

        listenHideCallback = await listen('warning-hide', () => {
            active = false;
        });
    });

    onDestroy(() => {
        if (listenTickCallback) listenTickCallback();
        if (listenHideCallback) listenHideCallback();
    });

    async function onFadeComplete() {
        if (!active) {
            await window.hide();
        }
    }
</script>

{#if active}
    <main class="overlay" transition:fade={{ duration: 300 }} onoutroend={onFadeComplete}>
        <div class="toast">
            <span class="alert-text">{warningVerbs[action]} in {remaining}s</span>
            <span class="sub-text">Wiggle mouse to cancel</span>
        </div>
    </main>
{/if}

<style lang="scss">
    :global(html),
    :global(body),
    :global(.svelte-body) {
        background: transparent !important;
        overflow: hidden;
    }

    .overlay {
        display: flex;
        justify-content: center;
        align-items: center;
        width: 100vw;
        height: 100vh;
    }

    .toast {
        background: color-mix(in srgb, var(--dfg-background-elevated) 92%, transparent);
        backdrop-filter: blur(8px);
        border: var(--dfg-border-width-default) solid var(--dfg-border-default);
        border-radius: var(--dfg-radius-lg);
        padding: var(--dfg-space-3) var(--dfg-space-6);
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: var(--dfg-space-1);
        box-shadow: var(--dfg-shadow-lg);
    }

    .alert-text {
        font: var(--dfg-font-heading-4);
        color: var(--dfg-status-error-text);
    }

    .sub-text {
        font: var(--dfg-font-label-base);
        letter-spacing: var(--dfg-tracking-label-base);
        color: var(--dfg-text-muted);
    }
</style>