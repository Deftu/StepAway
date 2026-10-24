<script lang="ts">
    import { Tooltip } from "bits-ui";
    import type { Snippet } from "svelte";

    let {
        text,
        children
    }: {
        text: string;
        /** Receives the trigger props, which must be spread onto the element being described. */
        children: Snippet<[{ props: Record<string, unknown> }]>;
    } = $props();
</script>

<Tooltip.Root>
    <Tooltip.Trigger>
        {#snippet child({ props })}
            {@render children({ props })}
        {/snippet}
    </Tooltip.Trigger>

    <Tooltip.Portal>
        <Tooltip.Content class="dfg-tooltip" sideOffset={6} collisionPadding={8}>
            {text}
        </Tooltip.Content>
    </Tooltip.Portal>
</Tooltip.Root>

<!-- bits-ui renders these elements itself, so the styles cannot be component-scoped. -->
<style lang="scss">
    :global(.dfg-tooltip) {
        z-index: 100;
        padding: 6px 10px;
        border: 1px solid var(--dfg-border);
        border-radius: var(--dfg-radius-sm);
        background: var(--dfg-surface-raised);
        color: var(--dfg-text);
        font: var(--dfg-font-caption-1);
        letter-spacing: var(--dfg-tracking-caption);
        box-shadow: var(--dfg-shadow-1);
        animation: dfg-tooltip-open var(--dfg-duration-fast) var(--dfg-ease);
    }

    @keyframes -global-dfg-tooltip-open {
        from {
            opacity: 0;
        }
        to {
            opacity: 1;
        }
    }
</style>
