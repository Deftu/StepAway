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
        gap: 4px;
        padding: 6px 10px;
        border: 1px solid var(--dfg-border);
        border-radius: var(--dfg-radius-md);
        background: var(--dfg-background);
        cursor: text;
        transition: border-color var(--dfg-duration-base) var(--dfg-ease);

        &:focus-within {
            border-color: var(--dfg-primary);
        }
    }

    input {
        width: 3ch;
        border: none;
        outline: none;
        background: transparent;
        font: var(--dfg-font-title-3);
        text-align: right;
    }

    .suffix {
        color: var(--dfg-text-muted);
        font: var(--dfg-font-body-2);
    }
</style>
