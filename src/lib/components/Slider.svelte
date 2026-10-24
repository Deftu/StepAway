<script lang="ts">
    import { Slider } from "bits-ui";

    let {
        value = $bindable(0),
        min = 0,
        max = 100,
        step = 1,
        ariaLabelledby = ""
    }: {
        value: number;
        min?: number;
        max?: number;
        step?: number;
        ariaLabelledby?: string;
    } = $props();
</script>

<Slider.Root type="single" class="dfg-slider" bind:value {min} {max} {step}>
    <span class="dfg-slider-track">
        <Slider.Range class="dfg-slider-range" />
    </span>
    <Slider.Thumb class="dfg-slider-thumb" index={0} aria-labelledby={ariaLabelledby} />
</Slider.Root>

<!-- bits-ui renders these elements itself, so the styles cannot be component-scoped. -->
<style lang="scss">
    :global(.dfg-slider) {
        position: relative;
        display: flex;
        align-items: center;
        width: 100%;
        height: 16px;
        touch-action: none;
        user-select: none;
        cursor: pointer;
    }

    .dfg-slider-track {
        position: relative;
        flex-grow: 1;
        height: 4px;
        border-radius: var(--dfg-radius-full);
        background: var(--dfg-border);
        overflow: hidden;
    }

    :global(.dfg-slider-range) {
        position: absolute;
        height: 100%;
        background: var(--dfg-primary);
    }

    :global(.dfg-slider-thumb) {
        display: block;
        width: 16px;
        height: 16px;
        border-radius: var(--dfg-radius-full);
        background: var(--dfg-primary);
        transition: box-shadow var(--dfg-duration-fast) var(--dfg-ease);

        &:hover {
            box-shadow: 0 0 0 4px color-mix(in srgb, var(--dfg-primary) 30%, transparent);
        }

        &:focus-visible {
            outline: 2px solid var(--dfg-focus-ring);
            outline-offset: 2px;
        }
    }

    :global(.dfg-slider-thumb[data-active]) {
        box-shadow: 0 0 0 4px color-mix(in srgb, var(--dfg-primary) 30%, transparent);
    }
</style>
