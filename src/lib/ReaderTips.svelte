<script lang="ts">
    import {Button, Icon} from "sv5ui";
    import {onMount} from "svelte";

    interface ReaderTipsProps {
        direction: "ltr" | "rtl"
        onclose: () => void
    }

    const {direction, onclose}: ReaderTipsProps = $props();

    const [left, right] = $derived(
        direction === "rtl" ? ["Next page", "Previous page"] : ["Previous page", "Next page"]
    );

    let dialog = $state<HTMLElement>();

    // So Enter closes it, and screen readers start here.
    onMount(() => dialog?.querySelector("button")?.focus());
</script>

{#snippet zone(icon: string, title: string, text: string)}
    <div class="flex flex-col items-center justify-center px-6 text-center">
        <Icon class="text-primary" name={icon} size={44}/>
        <p class="mt-4 text-2xl font-black tracking-tight text-balance">{title}</p>
        <p class="mt-1 text-pretty text-on-surface-variant">{text}</p>
    </div>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div aria-label="How to use the reader" aria-modal="true"
     class="absolute inset-0 z-2 flex animate-[fade-in_200ms_both] cursor-pointer flex-col bg-surface-container-lowest/90 motion-reduce:animate-none"
     bind:this={dialog} onclick={onclose} role="dialog" tabindex="-1">
    <!-- The same widths as the click zones in ReaderView. -->
    <div class="grid min-h-0 flex-1 grid-cols-[35%_30%_35%] divide-x divide-dashed divide-outline">
        {@render zone("lucide:chevron-left", left, "Click this side")}
        {@render zone("lucide:panel-top", "Show the controls", "Click the middle for chapters, the page slider and the reading direction")}
        {@render zone("lucide:chevron-right", right, "Click this side")}
    </div>
    <div class="flex shrink-0 flex-col items-center gap-4 border-t border-dashed border-outline px-6 py-8 text-center">
        <p class="text-sm text-on-surface-variant">The left and right arrow keys turn pages too. Hold Ctrl and scroll to zoom in. Escape leaves the reader.</p>
        <Button label="Start reading" size="lg"/>
    </div>
</div>
