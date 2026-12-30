<script lang="ts">
    import {page} from "$app/state";
    import {
        type ChapterSummary,
        fetchChapters,
        getManga,
        listLibraryChapters,
        type MangaSummary
    } from "../../../lib/api.ts";
    import {Badge} from "sv5ui";
    import Cover from "../../../lib/Cover.svelte";
    import {goto} from "$app/navigation";
    import ReaderView from "../../../lib/ReaderView.svelte";


    // $derived, because Svelte reuses this page when only the address changes.
    const id = $derived(page.params.id ?? "");
    const openChapterId = $derived(page.url.searchParams.get('chapter') ?? "")

    function name(chapter: ChapterSummary) {
        if (chapter.title) return chapter.title;
        return chapter.chapterNumber ? `Chapter ${chapter.chapterNumber}` : "One-shot";
    }

    function details(chapter: ChapterSummary) {
        if (!chapter.readable) return "On another site";

        const pages = `${chapter.pageCount} ${chapter.pageCount === 1 ? "page" : "pages"}`;
        return chapter.volume ? `Vol. ${chapter.volume}, ${pages}` : pages;
    }
</script>

<!-- Used twice: for the chapters on MangaDex, and for the downloaded ones when offline. -->
{#snippet chapterList(manga: MangaSummary, chapters: ChapterSummary[])}

    {const openChapter = $derived(chapters.find((c) => c.id === openChapterId))}
    {#if openChapter}
        <ReaderView {manga} chapter={openChapter} chapters={chapters}/>
    {/if}

    <ul class="divide-y divide-outline-variant border-y border-outline-variant">
        {#each chapters as chapter (chapter.id)}
            <li>
                <button onclick={() => goto(`?chapter=${chapter.id}`) } disabled={!chapter.readable}
                        class="flex w-full cursor-pointer items-center gap-5 px-3 py-3.5 text-left hover:bg-surface-container focus-visible:bg-surface-container focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent">
                    <span class="w-14 shrink-0 text-2xl font-black tabular-nums">{chapter.chapterNumber}</span>
                    <span class="min-w-0 flex-1">
                        <span class="block truncate font-bold">{name(chapter)}</span>
                        <span class="block truncate text-sm text-on-surface-variant">{chapter.groups.join(', ') || "No group"}</span>
                    </span>
                    <span class="shrink-0 text-sm text-on-surface-variant tabular-nums">{details(chapter)}</span>
                </button>
            </li>
        {/each}
    </ul>
{/snippet}

<div class="mx-auto max-w-[120rem] px-4 py-8 sm:px-6 lg:px-8 lg:py-12">
    <div class="grid gap-12 xl:grid-cols-[20rem_minmax(0,1fr)] xl:gap-14 2xl:grid-cols-[26rem_minmax(0,1fr)] 2xl:gap-20">
        {#await getManga(id)}
            <p class="text-on-surface-variant">Loading...</p>
        {:then manga}
            <section class="flex gap-8 lg:gap-14 xl:flex-col xl:gap-8">
                <div class="aspect-5/7 w-56 shrink-0 self-start overflow-hidden rounded-sm bg-surface-container-high shadow-xl shadow-black/50 lg:w-80 xl:w-full">
                    <Cover {manga}/>
                </div>
                <div class="flex min-w-0 flex-col items-start">
                    <h1 class="text-4xl leading-tight font-black tracking-tight text-balance lg:text-5xl">{manga.title}</h1>
                    <p class="mt-2 text-on-surface-variant lg:mt-3 lg:text-xl">{manga.authors.join(', ')}</p>
                    <Badge variant="soft" color="secondary" class="mt-5 capitalize lg:mt-6" size="lg"
                           label={manga.status}/>
                    {#if manga.description}
                        <p class="mt-6 max-w-prose leading-relaxed whitespace-pre-line lg:mt-8 lg:text-lg">{manga.description}</p>
                    {/if}
                </div>
            </section>
            <section class="min-w-0">
                <h2 class="mb-4 text-2xl font-black">Chapters</h2>
                {#await fetchChapters(id)}
                    <p class="text-on-surface-variant">Loading...</p>
                {:then chapters}
                    {#if chapters.length > 0}
                        {@render chapterList(manga, chapters)}
                    {:else}
                        <p class="text-on-surface-variant">No English chapters yet.</p>
                    {/if}
                {:catch}
                    {#await listLibraryChapters(id) then downloaded}
                        {#if downloaded.length > 0}
                            <p class="mb-4 text-sm text-on-surface-variant">
                                Couldn't reach MangaDex. Showing your downloaded chapters.
                            </p>
                            {@render chapterList(manga, downloaded)}
                        {:else}
                            <p class="text-on-surface-variant">
                                Couldn't reach MangaDex, and you haven't downloaded any chapters of this manga.
                            </p>
                        {/if}
                    {:catch error}
                        <p class="text-error">{error}</p>
                    {/await}
                {/await}
            </section>
        {:catch error}
            <p class="text-error">{error}</p>
        {/await}
    </div>
</div>