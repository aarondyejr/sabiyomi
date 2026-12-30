<script lang="ts">
    import {type LastRead, listLastRead, listLibrary} from "../lib/api.ts";
    import {Button} from "sv5ui";
    import CardSkeletons from "../lib/CardSkeletons.svelte";
    import ErrorView from "../lib/ErrorView.svelte";
    import Message from "../lib/Message.svelte";
    import MangaCard from "../lib/MangaCard.svelte";

    let library = $state.raw(listLibrary());
    let lastRead = $state<Record<string, LastRead>>({});

    listLastRead()
        .then((all) => (lastRead = Object.fromEntries(all.map((one) => [one.mangaId, one]))))
        .catch((e) => console.error("Couldn't load what you were reading:", e));

    // The search box is in +layout.svelte.
    function focusSearch() {
        document.querySelector<HTMLInputElement>('input[name="search"]')?.focus();
    }
</script>

<div class="px-4 py-8 sm:px-6 lg:px-8">
    <h1 class="mb-6 text-3xl font-black tracking-tight">Library</h1>

    {#await library}
        <CardSkeletons count={12} label="Loading your library"/>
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
            <Message icon="lucide:book-open"
                     text="Every manga you open a chapter of is kept here, so you can pick up where you left off, even offline."
                     title="Find something to read">
                <Button class="mt-6" label="Search for a manga" leadingIcon="lucide:search"
                        onclick={focusSearch} size="lg"/>
            </Message>
        {/if}
    {:catch error}
        <ErrorView {error} onretry={() => library = listLibrary()}/>
    {/await}
</div>