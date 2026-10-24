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
            class="dfg-select-chevron"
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
        <Select.Content class="dfg-select-content" sideOffset={6} collisionPadding={8}>
            <Select.Viewport>
                {#each options as option (option.value)}
                    <Select.Item class="dfg-select-item" value={option.value} label={option.label}>
                        {#snippet children({ selected })}
                            {option.label}
                            {#if selected}
                                <svg class="dfg-select-check" xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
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
    :global(.dfg-select-trigger) {
        display: flex;
        justify-content: space-between;
        align-items: center;
        width: 100%;
        color: var(--dfg-text);
        background: var(--dfg-background);
        border: 1px solid var(--dfg-border);
        border-radius: var(--dfg-radius-md);
        padding: 8px 12px;
        font: var(--dfg-font-body-2);
        cursor: pointer;
        transition:
            border-color var(--dfg-duration-base) var(--dfg-ease),
            box-shadow var(--dfg-duration-fast) var(--dfg-ease);

        &:hover {
            box-shadow: inset 0 0 0 100vmax var(--dfg-state-hover);
        }

        &:focus-visible {
            outline: 2px solid var(--dfg-focus-ring);
            outline-offset: 2px;
        }
    }

    :global(.dfg-select-trigger[data-state="open"]) {
        border-color: var(--dfg-primary);
    }

    :global(.dfg-select-trigger[data-state="open"] .dfg-select-chevron) {
        transform: rotate(180deg);
    }

    :global(.dfg-select-chevron) {
        color: var(--dfg-text-muted);
        transition: transform var(--dfg-duration-slow) var(--dfg-ease);
    }

    :global(.dfg-select-content) {
        width: var(--bits-floating-anchor-width);
        padding: var(--dfg-space-1);
        background: var(--dfg-surface-raised);
        border: 1px solid var(--dfg-border);
        border-radius: var(--dfg-radius-md);
        z-index: 100;
        box-shadow: var(--dfg-shadow-1);
        animation: dfg-select-open var(--dfg-duration-fast) var(--dfg-ease);
        transform-origin: var(--bits-select-content-transform-origin, top center);
    }

    :global(.dfg-select-item) {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 6px 10px;
        border-radius: var(--dfg-radius-sm);
        color: var(--dfg-text-muted);
        font: var(--dfg-font-body-2);
        cursor: pointer;
        outline: none;
        transition:
            background var(--dfg-duration-fast) var(--dfg-ease),
            color var(--dfg-duration-fast) var(--dfg-ease);
    }

    :global(.dfg-select-item[data-highlighted]) {
        background: var(--dfg-state-hover);
        color: var(--dfg-text);
    }

    :global(.dfg-select-item[data-selected]) {
        color: var(--dfg-text);
        font: var(--dfg-font-title-3);
    }

    :global(.dfg-select-check) {
        color: var(--dfg-primary-text);
    }

    @keyframes -global-dfg-select-open {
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
