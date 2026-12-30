<script lang="ts">
    import {page} from "$app/state";
    import {type MangaSummary, searchManga} from "../../lib/api";
    import {goto} from "$app/navigation";
    import Pages from "../../lib/Pages.svelte";
    import CardSkeletons from "../../lib/CardSkeletons.svelte";
    import ErrorView from "../../lib/ErrorView.svelte";
    import Message from "../../lib/Message.svelte";
    import MangaCard from "../../lib/MangaCard.svelte";

    const query = $derived(page.url.searchParams.get("q")?.trim() ?? "");
    const pageNumber = $derived(Math.max(1, Math.floor(Number(page.url.searchParams.get("page"))) || 1));

    const PER_PAGE = 30;
    // MangaDex doesn't go any further than this.
    const MAX_RESULTS = 9990;

    let shown = $state.raw<{ query: string; manga: MangaSummary[]; total: number }>();
    let loading = $state(true);
    let error = $state<unknown>(null);
    let attempt = $state(0);

    // Another page of the same search leaves the old one up until it's here.
    const results = $derived(shown?.query === query ? shown : undefined);
    const total = $derived(Math.min(results?.total ?? 0, MAX_RESULTS));

    $effect(() => {
        // Changing it is what tries again.
        void attempt;
        if (!query) return;

        let outdated = false;
        loading = true;
        error = null;

        searchManga(query, {limit: PER_PAGE, offset: (pageNumber - 1) * PER_PAGE})
            .then(({manga, total}) => {
                if (!outdated) shown = {query, manga, total};
            })
            .catch((e) => {
                if (!outdated) error = e;
            })
            .finally(() => {
                if (!outdated) loading = false;
            });

        return () => {
            outdated = true;
        };
    });

    function openPage(number: number) {
        goto(`?q=${encodeURIComponent(query)}&page=${number}`);
    }
</script>

<!-- Fills the window, so the page buttons stay put however few results there are. -->
<div class={["flex flex-col", total > PER_PAGE && "min-h-[calc(100dvh-var(--ui-header-height))]"]}>
    <div class="px-4 py-8 sm:px-6 lg:px-8">
        {#if query}
            <h1 class="mb-6 text-3xl font-black tracking-tight">Results for “{query}”</h1>

            {#if error}
                <ErrorView {error} onretry={() => attempt++}/>
            {:else if !results}
                <CardSkeletons count={PER_PAGE} label="Searching"/>
            {:else if results.manga.length === 0}
                <Message icon="lucide:search-x" text="Check the spelling, or try the title in another language."
                         title={`Nothing found for “${query}”`}/>
            {:else}
                <ul aria-busy={loading}
                    class={["grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-x-5 gap-y-8 transition-opacity", loading && "opacity-40 delay-150"]}>
                    {#each results.manga as manga (manga.id)}
                        <li>
                            <MangaCard {manga}/>
                        </li>
                    {/each}
                </ul>
            {/if}
        {:else}
            <Message icon="lucide:search" text="Type a title in the box at the top." title="Search MangaDex"/>
        {/if}
    </div>

    {#if total > PER_PAGE}
        <div class="sticky bottom-0 z-10 mt-auto border-t border-outline-variant bg-surface px-4 py-3 sm:px-6 lg:px-8">
            <Pages label="manga" onchange={openPage} page={pageNumber} perPage={PER_PAGE} {total}/>
        </div>
    {/if}
</div>
