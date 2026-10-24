<script lang="ts">
    import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
    import { mergeProps } from "bits-ui";
    import type { Platform } from "$lib/platform";
    import Tooltip from "$lib/components/Tooltip.svelte";

    let { platform }: { platform: Exclude<Platform, "macos"> } = $props();

    const appWindow = getCurrentWebviewWindow();

    function minimize() {
        appWindow.minimize();
    }

    function close() {
        appWindow.hide();
    }
</script>

{#snippet control(label: string, kind: "minimize" | "close", onclick: () => void)}
    <Tooltip text={label}>
        {#snippet children({ props })}
            <button
                {...mergeProps(props, { onclick })}
                class="control {kind}"
                aria-label={label}
            >
                {#if platform === "windows"}
                    <span class="glyph" aria-hidden="true">{kind === "minimize" ? "" : ""}</span>
                {:else if kind === "minimize"}
                    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                        <rect x="4" y="10" width="8" height="1.5" rx="0.75" fill="currentColor" />
                    </svg>
                {:else}
                    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                        <path d="M4.5 4.5l7 7M11.5 4.5l-7 7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
                    </svg>
                {/if}
            </button>
        {/snippet}
    </Tooltip>
{/snippet}

<div class="window-controls {platform}">
    {@render control("Minimize", "minimize", minimize)}
    {@render control("Close", "close", close)}
</div>

<style lang="scss">
    .window-controls {
        display: flex;
        align-items: stretch;
        height: 100%;
    }

    .control {
        display: flex;
        justify-content: center;
        align-items: center;
        border: none;
        background: transparent;
        color: var(--dfg-text-primary);
        cursor: default;

        &:focus-visible {
            outline: var(--dfg-size-focus-ring-width) solid var(--dfg-border-focus);
            outline-offset: -2px;
        }
    }

    /* Windows 11 caption buttons: full title bar height, flush to the corner, glyphs from the system icon font. */
    .windows {
        .control {
            width: 46px;
            transition: background-color var(--dfg-duration-fast) linear;

            &:hover {
                background: var(--dfg-state-hover);
            }

            &:active {
                background: var(--dfg-state-pressed);
            }

            &.close:hover {
                background: #c42b1c;
                color: #ffffff;
            }

            &.close:active {
                background: #b22a1b;
                color: #ffffff;
            }
        }

        .glyph {
            font-family: "Segoe Fluent Icons", "Segoe MDL2 Assets";
            font-size: 10px;
            line-height: 1;
        }
    }

    /* GNOME / libadwaita: small circular buttons with a resting background. */
    .linux {
        align-items: center;
        gap: 12px;
        padding: 0 10px;

        .control {
            width: 24px;
            height: 24px;
            border-radius: var(--dfg-radius-full);
            background: var(--dfg-state-hover);
            transition: background-color var(--dfg-duration-fast) linear;

            &:hover {
                background: var(--dfg-state-pressed);
            }

            &:active {
                background: color-mix(in srgb, var(--dfg-text-primary) 20%, transparent);
            }
        }
    }
</style>
