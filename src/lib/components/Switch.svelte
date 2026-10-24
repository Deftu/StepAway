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

<Switch.Root class="dfg-switch dfg-switch-lg" bind:checked aria-labelledby={ariaLabelledby}>
    <Switch.Thumb class="dfg-switch-thumb" />
</Switch.Root>
