<script lang="ts">
    import {type LastRead, listLastRead, listLibrary} from "../lib/api.ts";
    import {Button, Icon} from "sv5ui";
    import MangaCard from "../lib/MangaCard.svelte";

    // The covers don't wait for this. The bands show up once it's ready.
    let lastRead = $state<Record<string, LastRead>>({});

    listLastRead()
        .then((all) => (lastRead = Object.fromEntries(all.map((one) => [one.mangaId, one]))))
        .catch((e) => console.error("Couldn't load what you were reading:", e));

    // The search box is in the header, which belongs to the layout.
    function focusSearch() {
        document.querySelector<HTMLInputElement>('input[name="search"]')?.focus();
    }
</script>

<div class="px-4 py-8 sm:px-6 lg:px-8">
    <h1 class="mb-6 text-3xl font-black tracking-tight">Library</h1>

    {#await listLibrary()}
        <p class="text-on-surface-variant">Loading...</p>
    {:then results}
        {#if results.length > 0}
            <ul class="grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-x-5 gap-y-8">
                {#each results as manga (manga.id)}
                    <li>
                        <MangaCard {manga} lastRead={lastRead[manga.id]}/>
                    </li>
                {/each}
            </ul>
        {:else}
            <section class="mx-auto flex max-w-md flex-col items-center py-24 text-center">
                <Icon class="text-on-surface-variant/50" name="lucide:book-open" size={56}/>
                <h2 class="mt-6 text-2xl font-black tracking-tight">Find something to read</h2>
                <p class="mt-2 leading-relaxed text-pretty text-on-surface-variant">
                    Every manga you open a chapter of is kept here, so you can pick up where you left off, even
                    offline.
                </p>
                <Button class="mt-6" label="Search for a manga" leadingIcon="lucide:search"
                        onclick={focusSearch} size="lg"/>
            </section>
        {/if}
    {:catch error}
        <p class="text-error">{error}</p>
    {/await}
</div>