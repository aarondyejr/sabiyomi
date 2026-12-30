<script lang="ts">
    import {getCover, type MangaSummary} from "./api.ts";
    import {Icon} from "sv5ui";

    interface CardProps {
        manga: MangaSummary
    }

    let {manga}: CardProps = $props()
</script>

<a class="group block outline-none"
   href={`/manga/${manga.id}`}>
    <div class="relative aspect-5/7 overflow-hidden rounded-sm bg-surface-container-high shadow-lg shadow-black/40 group-focus-visible:outline-2 group-focus-visible:outline-offset-4 group-focus-visible:outline-primary">
        {#await getCover(manga)}
            <div class="size-full animate-pulse bg-surface-container-highest"></div>
        {:then src}
            {#if src}
                <img class="size-full object-cover transition-[filter] group-hover:brightness-110" src={src} alt=""/>

            {:else}
                <div class="flex size-full items-center justify-center text-on-surface-variant/50">
                    <Icon name="lucide:book-open" size={40}/>
                </div>
            {/if}

        {:catch}
            <div class="flex size-full items-center justify-center text-on-surface-variant/50">
                <Icon name="lucide:book-open" size={40}/>
            </div>
        {/await}
    </div>
    <span class="mt-3 line-clamp-2 leading-snug font-bold group-hover:text-primary">{manga.title}</span>
    <span class="mt-0.5 block truncate text-sm text-on-surface-variant">{manga.authors.join(', ')}</span>
</a>