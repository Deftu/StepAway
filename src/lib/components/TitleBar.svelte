<script lang="ts">
    import { platform } from "$lib/platform";
    import UpdateButton from "$lib/components/UpdateButton.svelte";
    import WindowControls from "$lib/components/WindowControls.svelte";
</script>

<header class="title-bar {platform}" data-tauri-drag-region>
    <div class="leading" data-tauri-drag-region>
        {#if platform !== "macos"}
            <UpdateButton />
        {/if}
    </div>

    <h1 class="title">Step Away</h1>

    <div class="trailing" data-tauri-drag-region>
        {#if platform === "macos"}
            <UpdateButton />
        {:else}
            <WindowControls {platform} />
        {/if}
    </div>
</header>

<style lang="scss">
    .title-bar {
        position: sticky;
        top: 0;
        z-index: 10;
        display: flex;
        justify-content: space-between;
        align-items: stretch;
        flex-shrink: 0;
        height: 40px;
        background: var(--dfg-background-sunken);
        user-select: none;
    }

    .leading,
    .trailing {
        display: flex;
        align-items: center;
    }

    .leading {
        padding-left: 8px;
    }

    /* Centered on the window rather than between the side groups, which differ in width. */
    .title {
        position: absolute;
        left: 50%;
        top: 50%;
        transform: translate(-50%, -50%);
        font: 600 16px/24px var(--dfg-font-family-display);
        pointer-events: none;
    }

    /* The native traffic lights are drawn over this space. */
    .macos {
        .leading {
            width: 80px;
            padding-left: 0;
        }

        .trailing {
            padding-right: 8px;
        }
    }
</style>
