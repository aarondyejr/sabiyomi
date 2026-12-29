<!-- Test page: search, pick a manga, pick a chapter, read. Replace it freely. -->
<script lang="ts">
    import {type ChapterSummary, fetchChapters, type MangaSummary, searchManga} from "../lib/api";
    import {Reader} from "../lib/reader.svelte";

    const reader = new Reader();

    let title = $state("");
    let results = $state<MangaSummary[]>([]);
    let manga = $state<MangaSummary | null>(null);
    let chapters = $state<ChapterSummary[]>([]);
    let error = $state("");

    async function search(event: SubmitEvent) {
        event.preventDefault();
        error = "";
        manga = null;

        try {
            results = await searchManga(title, {limit: 20});
        } catch (e) {
            error = String(e);
        }
    }

    async function pick(picked: MangaSummary) {
        error = "";
        manga = picked;
        chapters = [];

        try {
            chapters = await fetchChapters(picked.id);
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

<main class="p-4">
    {#if reader.isOpen || reader.loading || reader.error}
        <button class="underline" onclick={() => reader.close()}>Back</button>

        {#if reader.loading}<p>Downloading...</p>{/if}
        {#if reader.error}<p class="text-red-400">{reader.error}</p>{/if}

        {#if reader.isOpen}
            <span>{reader.page + 1} / {reader.total}</span>
            <img alt={`Page ${reader.page + 1}`} class="max-h-[85vh]" src={reader.src}/>
        {/if}
    {:else}
        <form onsubmit={search}>
            <input aria-label="Title" bind:value={title} class="bg-zinc-800 text-zinc-100"/>
            <button class="underline" type="submit">Search</button>
        </form>

        {#if error}<p class="text-red-400">{error}</p>{/if}

        {#if manga}
            {@const picked = manga}
            <button class="underline" onclick={() => (manga = null)}>Results</button>
            <h2>{picked.title}: {chapters.length} chapters</h2>
            <p>{picked.authors.join(", ") || "Unknown author"} ({picked.status})</p>
            <p>{picked.description ?? "No description"}</p>
            <ul>
                {#each chapters as chapter (chapter.id)}
                    <li>
                        <button
                                class="underline disabled:no-underline disabled:opacity-50"
                                disabled={!chapter.readable}
                                onclick={() => reader.open(picked, chapter)}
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
                    <li>
                        <button class="underline" onclick={() => pick(result)}>{result.title}</button>
                    </li>
                {/each}
            </ul>
        {/if}
    {/if}
</main>