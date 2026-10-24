<script>
    import "@fontsource-variable/inter";
    import "@fontsource-variable/outfit";

    import "../app.css";
    import "../theme.css";

    import { onMount } from "svelte";
    import { Tooltip } from "bits-ui";

    onMount(() => {
        // Disable context menu
        window.addEventListener("contextmenu", (e) => {
            e.preventDefault();
        });
    });
</script>

<Tooltip.Provider delayDuration={400}>
    <slot />
</Tooltip.Provider>
