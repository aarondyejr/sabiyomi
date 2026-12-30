<script lang="ts">
    import {page} from "$app/state";
    import {searchManga} from "../../lib/api";
    import MangaCard from "../../lib/MangaCard.svelte";

    const query = $derived(page.url.searchParams.get("q")?.trim() ?? "");
</script>

<div class="px-4 py-8 sm:px-6 lg:px-8">
    {#if query}
        <h1 class="mb-6 text-3xl font-black tracking-tight">Results for “{query}”</h1>

        {#await searchManga(query, {limit: 20})}
            <p class="text-on-surface-variant">Searching...</p>
        {:then results}
            <ul class="grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-x-5 gap-y-8">
                {#each results as manga (manga.id)}
                    <li>
                        <MangaCard {manga}/>
                    </li>
                {:else}
                    <li class="col-span-full text-on-surface-variant">No manga found.</li>
                {/each}
            </ul>
        {:catch error}
            <p class="text-error">{error}</p>
        {/await}
    {:else}
        <p class="text-on-surface-variant">Search for a manga to see results here.</p>
    {/if}
</div>