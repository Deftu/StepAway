<script lang="ts">
    let {
        value = $bindable(0),
        min = 0,
        max = 100,
        suffix = "",
        ariaLabelledby = ""
    }: {
        value: number;
        min?: number;
        max?: number;
        suffix?: string;
        ariaLabelledby?: string;
    } = $props();

    let draft = $state("");

    $effect(() => {
        draft = String(value);
    });

    /** Rounds and clamps whatever was typed; anything unparseable falls back to the current value. */
    function commit() {
        const parsed = Math.round(Number.parseFloat(draft));
        if (Number.isFinite(parsed)) {
            value = Math.min(max, Math.max(min, parsed));
        }

        draft = String(value);
    }

    function step(delta: number) {
        value = Math.min(max, Math.max(min, value + delta));
        draft = String(value);
    }

    function onkeydown(event: KeyboardEvent) {
        switch (event.key) {
            case "Enter":
                commit();
                break;
            case "Escape":
                draft = String(value);
                break;
            case "ArrowUp":
                event.preventDefault();
                step(1);
                break;
            case "ArrowDown":
                event.preventDefault();
                step(-1);
                break;
        }
    }
</script>

<label class="number-input">
    <input
        type="text"
        inputmode="numeric"
        bind:value={draft}
        onblur={commit}
        {onkeydown}
        aria-labelledby={ariaLabelledby}
        aria-valuemin={min}
        aria-valuemax={max}
        aria-valuenow={value}
        role="spinbutton"
    />
    {#if suffix}
        <span class="suffix">{suffix}</span>
    {/if}
</label>

<style lang="scss">
    .number-input {
        display: flex;
        align-items: baseline;
        gap: var(--dfg-space-1);
        padding: 4px 10px;
        border: var(--dfg-border-width-default) solid var(--dfg-border-default);
        border-radius: var(--dfg-radius-md);
        background: var(--dfg-background-sunken);
        cursor: text;
        transition:
            border-color var(--dfg-duration-fast) var(--dfg-easing-standard),
            box-shadow var(--dfg-duration-fast) var(--dfg-easing-standard);

        &:hover {
            border-color: var(--dfg-border-strong);
        }

        &:focus-within {
            border-color: var(--dfg-border-focus);
            box-shadow: 0 0 0 1px var(--dfg-border-focus);
        }
    }

    input {
        width: 3ch;
        border: none;
        outline: none;
        background: transparent;
        font: var(--dfg-font-label-lg);
        text-align: right;
    }

    .suffix {
        color: var(--dfg-text-muted);
        font: var(--dfg-font-body-base);
    }
</style>
