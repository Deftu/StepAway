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
