<!-- Test page: search or open the library, pick a manga, pick a chapter, read.
     Replace it freely. -->
<script lang="ts">
    import {
        type ChapterSummary,
        fetchChapters,
        getCover,
        listLibrary,
        listLibraryChapters,
        type MangaSummary,
        searchManga,
    } from "../../lib/api";
    import {findNextChapter} from "../../lib/next-chapter";
    import {Reader} from "../../lib/reader.svelte.js";

    const reader = new Reader();

    let title = $state("");
    let results = $state<MangaSummary[]>([]);
    // Cover addresses by manga ID. Missing or null means there's nothing to show.
    let covers = $state<Record<string, string | null>>({});
    let searching = $state(false);
    let manga = $state<MangaSummary | null>(null);
    let chapters = $state<ChapterSummary[]>([]);
    let error = $state("");
    // Where the results came from, and so where to get their chapters.
    let offline = $state(false);

    let next = $derived(reader.chapter && findNextChapter(chapters, reader.chapter));

    // Get the next chapter ready with three pages to go. If it's by another
    // group, wait until they choose.
    $effect(() => {
        const nearEnd = reader.isOpen && reader.page >= reader.total - 3;
        if (nearEnd && manga && next?.sameGroup) reader.preload(manga, next.sameGroup);
    });

    async function search(event: SubmitEvent) {
        event.preventDefault();
        error = "";
        manga = null;

        await showResults(() => searchManga(title, {limit: 20}), false);
    }

    // Keeps the skeleton up until the covers are ready too. One that fails
    // is left out, instead of spoiling the rest.
    async function showResults(load: () => Promise<MangaSummary[]>, fromLibrary: boolean) {
        searching = true;

        try {
            const found = await load();
            const entries = await Promise.all(
                found.map(async (item) => [item.id, await getCover(item).catch(() => null)] as const),
            );

            covers = Object.fromEntries(entries);
            results = found;
            offline = fromLibrary;
        } catch (e) {
            error = String(e);
        } finally {
            searching = false;
        }
    }

    async function openLibrary() {
        error = "";
        manga = null;

        await showResults(listLibrary, true);
    }

    async function pick(picked: MangaSummary) {
        error = "";
        manga = picked;
        chapters = [];

        try {
            chapters = await (offline ? listLibraryChapters(picked.id) : fetchChapters(picked.id));
        } catch (e) {
            error = String(e);
        }
    }

    function label(chapter: ChapterSummary) {
        const parts = [];
        if (chapter.volume) parts.push(`Vol. ${chapter.volume}`);
        if (chapter.chapterNumber) parts.push(`Ch. ${chapter.chapterNumber}`);
        if (chapter.title) parts.push(chapter.title);

        return parts.join(" - ") || "One-shot";
    }

    function handleKey(event: KeyboardEvent) {
        if (event.target instanceof HTMLInputElement) return;

        if (event.key === "ArrowLeft") reader.previous();
        if (event.key === "ArrowRight") reader.next();
        if (event.key === "Escape") reader.close();
    }
</script>

<svelte:window onkeydown={handleKey}/>

{#snippet open(chapter: ChapterSummary, text: string)}
    <button
            class="mr-4 underline disabled:no-underline disabled:opacity-50"
            disabled={!chapter.readable}
            onclick={() => manga && reader.open(manga, chapter)}
    >
        {text}
    </button>
{/snippet}

<main class="p-4">
    {#if reader.isOpen || reader.loading || reader.error}
        <button class="underline" onclick={() => reader.close()}>Back</button>

        {#if reader.loading}<p>Downloading...</p>{/if}
        {#if reader.error}<p class="text-red-400">{reader.error}</p>{/if}

        {#if reader.isOpen}
            <span>{reader.page + 1} / {reader.total}</span>
            <img alt={`Page ${reader.page + 1}`} class="max-h-[85vh]" src={reader.src}/>

            {#if reader.isLast}
                {#if !next}
                    <p>That's the last chapter.</p>
                {:else if next.sameGroup}
                    {@render open(next.sameGroup, `Next: ch. ${next.chapterNumber}`)}
                {:else}
                    <p>This group didn't do chapter {next.chapterNumber}. Read it by:</p>
                    {#each next.others as other (other.id)}
                        {@render open(other, other.groups.join(", ") || "No group")}
                    {/each}
                {/if}
            {/if}
        {/if}
    {:else}
        <form onsubmit={search}>
            <input aria-label="Title" bind:value={title} class="bg-zinc-800 text-zinc-100"/>
            <button class="underline" type="submit">Search</button>
            <button class="underline" onclick={openLibrary} type="button">Library</button>
        </form>

        {#if error}<p class="text-red-400">{error}</p>{/if}

        {#if searching}
            <ul>
                {#each {length: 6}, i (i)}
                    <li class="my-2 h-24 w-64 animate-pulse bg-zinc-800"></li>
                {/each}
            </ul>
        {:else if manga}
            <button class="underline" onclick={() => (manga = null)}>Results</button>
            <h2>{manga.title}: {chapters.length} chapters</h2>
            <p>{manga.authors.join(", ") || "Unknown author"} ({manga.status})</p>
            <p>{manga.description ?? "No description"}</p>
            <ul>
                {#each chapters as chapter (chapter.id)}
                    <li>
                        <button
                                class="underline disabled:no-underline disabled:opacity-50"
                                disabled={!chapter.readable}
                                onclick={() => manga && reader.open(manga, chapter)}
                        >
                            {label(chapter)} ({chapter.pageCount} pages)
                        </button>
                        {chapter.groups.join(", ") || "No group"}
                        {#if chapter.externalUrl}{chapter.externalUrl}{/if}
                    </li>
                {/each}
            </ul>
        {:else}
            <ul>
                {#each results as result (result.id)}
                    <li class="my-2 flex items-center gap-2">
                        {#if covers[result.id]}
                            <img alt="" class="h-24" src={covers[result.id]}/>
                        {/if}
                        <button class="underline" onclick={() => pick(result)}>{result.title}</button>
                    </li>
                {/each}
            </ul>
        {/if}
    {/if}
</main>