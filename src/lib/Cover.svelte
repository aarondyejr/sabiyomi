<!-- A manga's cover. Fills whatever it's put in, so the parent sets the size. -->
<script lang="ts">
    import {Icon} from "sv5ui";
    import {getCover, type MangaSummary} from "./api.ts";

    interface CoverProps {
        manga: MangaSummary
    }

    const {manga}: CoverProps = $props()
</script>

{#snippet noCover()}
    <div class="flex size-full items-center justify-center text-on-surface-variant/50">
        <Icon name="lucide:book-open" size={40}/>
    </div>
{/snippet}

{#await getCover(manga)}
    <div class="size-full animate-pulse bg-surface-container-highest"></div>
{:then src}
    {#if src}
        <!-- group-hover only does something inside a parent with "group", like MangaCard. -->
        <img class="size-full object-cover transition-[filter] group-hover:brightness-110" {src} alt=""/>
    {:else}
        {@render noCover()}
    {/if}
{:catch}
    {@render noCover()}
{/await}
