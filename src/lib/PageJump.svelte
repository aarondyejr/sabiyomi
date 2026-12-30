<script lang="ts">
    import {Icon} from "sv5ui";
    import {tick} from "svelte";

    interface PageJumpProps {
        lastPage: number
        onchange: (page: number) => void
    }

    const {lastPage, onchange}: PageJumpProps = $props();

    let typing = $state(false);
    let value = $state("");
    let input = $state<HTMLInputElement>();
    let button = $state<HTMLButtonElement>();

    async function open() {
        value = "";
        typing = true;
        await tick();
        input?.focus();
    }

    /** Too high goes to the last page, and anything that isn't a number just closes it. */
    function jump(event: SubmitEvent) {
        event.preventDefault();
        typing = false;

        const number = parseInt(value, 10);
        if (!isNaN(number)) onchange(Math.min(Math.max(number, 1), lastPage));
    }

    async function cancel(event: KeyboardEvent) {
        if (event.key !== "Escape") return;

        typing = false;
        await tick();
        button?.focus();
    }
</script>

{#if typing}
    <form onsubmit={jump}>
        <input bind:this={input} bind:value aria-label={`Page number, 1 to ${lastPage}`} autocomplete="off"
               class="h-9 w-14 rounded-md border-0 bg-surface-container-high p-0 text-center text-sm text-on-surface tabular-nums placeholder:text-on-surface-variant focus:ring-0 focus:outline-2 focus:outline-secondary"
               inputmode="numeric" onblur={() => typing = false} onkeydown={cancel} placeholder="Page"/>
    </form>
{:else}
    <button bind:this={button} aria-label="Go to a page"
            class="flex size-9 cursor-pointer items-center justify-center rounded-md hover:bg-surface-container-high hover:text-on-surface focus-visible:outline-2 focus-visible:outline-secondary"
            onclick={open} title="Go to a page" type="button">
        <Icon name="lucide:ellipsis" size={16}/>
    </button>
{/if}
