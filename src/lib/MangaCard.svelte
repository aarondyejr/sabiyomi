<script lang="ts">
    import type {LastRead, MangaSummary} from "./api.ts";
    import {findContinueReading} from "./continue-reading.ts";
    import Cover from "./Cover.svelte";

    interface CardProps {
        manga: MangaSummary
        /** Adds a band with where you left off. */
        lastRead?: LastRead
    }

    const {manga, lastRead}: CardProps = $props()
</script>

<!-- The band is a link of its own, and links can't go inside each other. So the
     title is the card's real link, and the cover is a second way to click it. -->
<div class="group">
    <div class="relative aspect-5/7 overflow-hidden rounded-sm bg-surface-container-high shadow-lg shadow-black/40 group-has-[.title:focus-visible]:outline-2 group-has-[.title:focus-visible]:outline-offset-4 group-has-[.title:focus-visible]:outline-primary">
        <a aria-hidden="true" class="block size-full" href={`/manga/${manga.id}`} tabindex="-1">
            <Cover {manga}/>
        </a>

        {#if lastRead}
            {#await findContinueReading(lastRead) then reading}
                {#if reading}
                    <a class="absolute inset-x-0 bottom-0 animate-[fade-in_150ms_both] bg-primary px-3 pt-2 pb-3 text-on-primary transition-[filter] hover:brightness-110 focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-on-primary"
                       href={reading.href}>
                        <span class="block truncate text-lg leading-tight font-black">
                            {reading.chapterNumber ? `Chapter ${reading.chapterNumber}` : "One-shot"}
                        </span>
                        <span class="block truncate text-xs font-medium tabular-nums">
                            {#if reading.page !== null && reading.total !== null}
                                Page {reading.page + 1} of {reading.total}
                            {:else if reading.pickGroup}
                                Pick a group
                            {:else}
                                Not started
                            {/if}
                        </span>
                        {#if reading.page !== null && reading.total !== null}
                            <span class="absolute bottom-0 left-0 h-1 bg-on-primary"
                                  style:width={`${((reading.page + 1) / reading.total) * 100}%`}></span>
                        {/if}
                    </a>
                {/if}
            {:catch}
                <!-- The card works fine without its band. -->
            {/await}
        {/if}
    </div>

    <a class="title block outline-none" href={`/manga/${manga.id}`}>
        <span class="mt-3 line-clamp-2 leading-snug font-bold group-hover:text-primary">{manga.title}</span>
        <span class="mt-0.5 block truncate text-sm text-on-surface-variant">{manga.authors.join(', ')}</span>
    </a>
</div>
