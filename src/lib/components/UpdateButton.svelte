<script lang="ts">
    import { onMount } from "svelte";
    import { writable } from "svelte/store";
    import { mergeProps } from "bits-ui";
    import type { Update } from "@tauri-apps/plugin-updater";
    import { checkForUpdates, performUpdate } from "$lib/updater";
    import { appVersion } from "$lib/utils";
    import Tooltip from "$lib/components/Tooltip.svelte";

    let isChecking = $state(false);
    let isUpdating = $state(false);
    let availableUpdate = $state<Update | null>(null);
    const downloadProgress = writable(0);

    let label = $derived(
        isUpdating
            ? $downloadProgress < 0 ? "Downloading" : `${$downloadProgress}%`
            : availableUpdate
              ? `Update to v${availableUpdate.version}`
              : `v${$appVersion}`
    );

    let tooltipText = $derived(
        isUpdating
            ? "Downloading update..."
            : availableUpdate
              ? `Install v${availableUpdate.version} and restart`
              : isChecking
                ? "Checking for updates..."
                : "Check for updates"
    );

    onMount(() => {
        checkForUpdates()
            .then((update) => {
                if (!isUpdating) availableUpdate = update;
            })
            .catch((error) => console.error("Update check failed:", error));
    });

    async function handleClick() {
        if (isUpdating || isChecking) return;

        if (availableUpdate) {
            isUpdating = true;
            try {
                await performUpdate(availableUpdate, downloadProgress);
            } catch (error) {
                console.error("Update failed:", error);
                isUpdating = false;
            }
        } else {
            isChecking = true;
            try {
                availableUpdate = await checkForUpdates();
            } catch (error) {
                console.error("Update check failed:", error);
            } finally {
                isChecking = false;
            }
        }
    }
</script>

{#if $appVersion}
    <Tooltip text={tooltipText}>
        {#snippet children({ props })}
            <button
                {...mergeProps(props, { onclick: handleClick })}
                class="dfg-button dfg-button-ghost update-chip"
                class:has-update={availableUpdate && !isUpdating}
                class:busy={isChecking || isUpdating}
                aria-label={tooltipText}
            >
                {#if availableUpdate && !isUpdating}
                    <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                        <polyline points="7 10 12 15 17 10"></polyline>
                        <line x1="12" y1="15" x2="12" y2="3"></line>
                    </svg>
                {:else}
                    <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                        <path d="M21 2v6h-6"></path>
                        <path d="M3 12a9 9 0 0 1 15-6.7L21 8"></path>
                        <path d="M3 22v-6h6"></path>
                        <path d="M21 12a9 9 0 0 1-15 6.7L3 16"></path>
                    </svg>
                {/if}
                {label}
            </button>
        {/snippet}
    </Tooltip>
{/if}

<style lang="scss">
    .update-chip {
        gap: 6px;
        padding: 4px 10px;
        border-radius: var(--dfg-radius-full);
        color: var(--dfg-text-muted);
        font: var(--dfg-font-caption-1);
        letter-spacing: var(--dfg-tracking-caption);

        &:hover {
            color: var(--dfg-text);
        }

        &.has-update {
            background: color-mix(in srgb, var(--dfg-primary) 16%, transparent);
            color: var(--dfg-primary-text);
        }

        &.busy svg {
            animation: spin 1.2s var(--dfg-ease) infinite;
        }
    }

    @keyframes spin {
        from {
            transform: rotate(0deg);
        }
        to {
            transform: rotate(360deg);
        }
    }
</style>
