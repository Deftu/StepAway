<script lang="ts" generics="T extends string">
    import { Select } from "bits-ui";

    interface Option {
        value: T;
        label: string;
    }

    let {
        options,
        value = $bindable(),
        ariaLabelledby = ""
    }: {
        options: Option[];
        value: T;
        ariaLabelledby?: string;
    } = $props();

    let currentLabel = $derived(options.find(opt => opt.value === value)?.label || "Select...");
</script>

<Select.Root
    type="single"
    items={options}
    {value}
    onValueChange={(v) => (value = v as T)}
>
    <Select.Trigger class="dfg-select-trigger" aria-labelledby={ariaLabelledby}>
        {currentLabel}
        <svg
            class="select-chevron"
            xmlns="http://www.w3.org/2000/svg"
            width="16" height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <polyline points="6 9 12 15 18 9"></polyline>
        </svg>
    </Select.Trigger>

    <Select.Portal>
        <Select.Content class="dfg-menu select-content" sideOffset={6} collisionPadding={8}>
            <Select.Viewport>
                {#each options as option (option.value)}
                    <Select.Item class="dfg-menu-item" value={option.value} label={option.label}>
                        {#snippet children({ selected })}
                            {option.label}
                            {#if selected}
                                <svg class="select-check" xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                                    <polyline points="20 6 9 17 4 12"></polyline>
                                </svg>
                            {/if}
                        {/snippet}
                    </Select.Item>
                {/each}
            </Select.Viewport>
        </Select.Content>
    </Select.Portal>
</Select.Root>

<!-- bits-ui renders these elements itself, so the styles cannot be component-scoped. -->
<style lang="scss">
    :global(.select-content) {
        width: var(--bits-floating-anchor-width);
        animation: select-open var(--dfg-duration-fast) var(--dfg-easing-standard);
        transform-origin: var(--bits-select-content-transform-origin, top center);
    }

    :global(.select-chevron) {
        color: var(--dfg-text-muted);
        transition: transform var(--dfg-duration-slow) var(--dfg-easing-standard);
    }

    :global(.dfg-select-trigger[data-state="open"] .select-chevron) {
        transform: rotate(180deg);
    }

    :global(.select-check) {
        color: var(--dfg-brand-text);
    }

    @keyframes -global-select-open {
        from {
            opacity: 0;
            transform: scaleY(0.95);
        }
        to {
            opacity: 1;
            transform: scaleY(1);
        }
    }
</style>
