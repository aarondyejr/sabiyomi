<script lang="ts">
    import {listLibrary} from "../lib/api.ts";
    import MangaCard from "../lib/MangaCard.svelte";
</script>

<div class="px-4 py-8 sm:px-6 lg:px-8">
    <h1 class="mb-6 text-3xl font-black tracking-tight">Library</h1>

    {#await listLibrary()}
        <p class="text-on-surface-variant">Loading...</p>
    {:then results}
        <ul class="grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-x-5 gap-y-8">
            {#each results as manga (manga.id)}
                <li>
                    <MangaCard {manga}/>
                </li>
            {:else}
                <li class="col-span-full text-on-surface-variant">Nothing here yet...</li>
            {/each}
        </ul>
    {:catch error}
        <p class="text-error">{error}</p>
    {/await}
</div>