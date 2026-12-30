<script lang="ts">
    import {Icon} from "sv5ui";
    import type {Snippet} from "svelte";

    interface MessageProps {
        icon: string
        title: string
        text?: string
        /** For part of a page, instead of the whole thing. */
        compact?: boolean
        /** Buttons, or anything else that goes below the text. */
        children?: Snippet
    }

    const {icon, title, text, compact = false, children}: MessageProps = $props();
</script>

<section class={["mx-auto flex w-full max-w-md flex-col items-center text-center", compact ? "py-12" : "py-24"]}>
    <Icon class="text-on-surface-variant/50" name={icon} size={compact ? 40 : 56}/>
    <h2 class={["font-black tracking-tight text-balance", compact ? "mt-4 text-xl" : "mt-6 text-2xl"]}>{title}</h2>
    {#if text}
        <p class="mt-2 leading-relaxed text-pretty text-on-surface-variant">{text}</p>
    {/if}
    {@render children?.()}
</section>
