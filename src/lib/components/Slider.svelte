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
