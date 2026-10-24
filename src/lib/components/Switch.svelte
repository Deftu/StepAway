<script lang="ts">
    import { Switch } from "bits-ui";

    let {
        checked = $bindable(false),
        ariaLabelledby = ""
    }: {
        checked: boolean;
        ariaLabelledby?: string;
    } = $props();
</script>

<Switch.Root class="dfg-switch" bind:checked aria-labelledby={ariaLabelledby}>
    <Switch.Thumb class="dfg-switch-thumb" />
</Switch.Root>

<!-- bits-ui renders these elements itself, so the styles cannot be component-scoped. -->
<style lang="scss">
    :global(.dfg-switch) {
        position: relative;
        display: inline-flex;
        flex-shrink: 0;
        align-items: center;
        width: 44px;
        height: 24px;
        padding: 3px;
        border: none;
        border-radius: var(--dfg-radius-full);
        background: var(--dfg-border);
        cursor: pointer;
        transition: background var(--dfg-duration-base) var(--dfg-ease);

        &:focus-visible {
            outline: 2px solid var(--dfg-focus-ring);
            outline-offset: 2px;
        }
    }

    :global(.dfg-switch-thumb) {
        display: block;
        width: 18px;
        height: 18px;
        border-radius: var(--dfg-radius-full);
        background: var(--dfg-text-muted);
        transition:
            transform var(--dfg-duration-base) var(--dfg-ease),
            background var(--dfg-duration-base) var(--dfg-ease);
    }

    :global(.dfg-switch[data-state="checked"]) {
        background: var(--dfg-primary);
    }

    :global(.dfg-switch-thumb[data-state="checked"]) {
        background: var(--dfg-on-primary);
        transform: translateX(20px);
    }
</style>
