<!-- A manga's chapters, with what you've read and a button to carry on. -->
<script lang="ts">
    import {Button, Icon} from "sv5ui";
    import {
        type ChapterSummary,
        listLastRead,
        listProgress,
        type MangaSummary,
        type ReadProgress,
    } from "./api.ts";
    import {type ContinueReading, findContinueReading, isFinished} from "./continue-reading.ts";
    import {groupChapters} from "./group-chapters.ts";
    import {goto} from "$app/navigation";
    import {SvelteSet} from "svelte/reactivity";

    interface ChapterListProps {
        manga: MangaSummary
        chapters: ChapterSummary[]
        /** True while the reader is on top of this. */
        reading: boolean
        /** True if there could be more chapters than these. */
        offline: boolean
    }

    const {manga, chapters, reading, offline}: ChapterListProps = $props();

    let progress = $state<Record<string, ReadProgress>>({});
    // Undefined until it's known, so the button doesn't change under the mouse.
    let upNext = $state<ContinueReading | null | undefined>();
    let started = $state(false);
    let caughtUp = $state(false);

    // Whoever translated what you read last.
    let favoriteGroups = $state<string[]>([]);
    // The chapters whose other versions are showing.
    const expanded = new SvelteSet<string>();

    const grouped = $derived(groupChapters(chapters, progress, favoriteGroups));
    const anyDoubles = $derived(grouped.some(({others}) => others.length > 0));
    const first = $derived(grouped.find(({main}) => main.readable)?.main);

    // This stays on the page behind the reader, so look again once that closes.
    $effect(() => {
        if (!reading) load(manga.id, chapters);
    });

    async function load(mangaId: string, chapters: ChapterSummary[]) {
        try {
            const [all, lastRead] = await Promise.all([
                listProgress(chapters.map((chapter) => chapter.id)),
                listLastRead().then((list) => list.find((one) => one.mangaId === mangaId)),
            ]);
            const next = lastRead ? await findContinueReading(lastRead, chapters) : null;

            progress = all;
            started = lastRead !== undefined;
            favoriteGroups = chapters.find((chapter) => chapter.id === lastRead?.chapterId)?.groups ?? [];
            // Not if that chapter is gone, because then there's no telling.
            caughtUp = !next && chapters.some((chapter) => chapter.id === lastRead?.chapterId);
            upNext = next;
        } catch (e) {
            // The list still works without it.
            console.error("Couldn't load what you've read:", e);
        }
    }

    function name(chapter: ChapterSummary) {
        if (chapter.title) return chapter.title;
        return chapter.chapterNumber ? `Chapter ${chapter.chapterNumber}` : "One-shot";
    }

    function details(chapter: ChapterSummary) {
        if (!chapter.readable) return "On another site";

        const pages = `${chapter.pageCount} ${chapter.pageCount === 1 ? "page" : "pages"}`;
        return chapter.volume ? `Vol. ${chapter.volume}, ${pages}` : pages;
    }

    function buttonLabel(next: ContinueReading) {
        const chapter = next.chapterNumber ? `chapter ${next.chapterNumber}` : "reading";
        return next.page === null ? `Read ${chapter}` : `Continue ${chapter}`;
    }
</script>

<div class="mb-4 flex min-h-10 items-center justify-between gap-4">
    <h2 class="text-2xl font-black">Chapters</h2>

    {#if upNext}
        <Button href={upNext.href} label={buttonLabel(upNext)} leadingIcon="lucide:book-open" size="lg"/>
    {:else if upNext === null && !started && first}
        <Button href={`?chapter=${first.id}`} label="Start reading" leadingIcon="lucide:book-open" size="lg"/>
    {:else if caughtUp && !offline}
        <p class="flex items-center gap-1.5 text-sm text-on-surface-variant">
            <Icon class="text-success" name="lucide:check" size={16}/>
            All caught up
        </p>
    {/if}
</div>

{#snippet row(chapter: ChapterSummary, isOther: boolean)}
    {const read = $derived(progress[chapter.id])}
    {const finished = $derived(read && isFinished(read))}
    <button onclick={() => goto(`?chapter=${chapter.id}`)} disabled={!chapter.readable}
            class={["flex min-w-0 flex-1 cursor-pointer items-center gap-5 px-3 text-left hover:bg-surface-container focus-visible:bg-surface-container focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent", isOther ? "py-2.5" : "py-3.5"]}>
        <span class={["w-14 shrink-0 text-2xl font-black tabular-nums", finished && "text-on-surface-variant", read && !finished && "text-primary"]}>{isOther ? "" : chapter.chapterNumber}</span>
        <span class="min-w-0 flex-1">
            {#if !isOther}
                <span class={["block truncate font-bold", finished && "text-on-surface-variant"]}>{name(chapter)}</span>
            {/if}
            <span class="block truncate text-sm text-on-surface-variant">{chapter.groups.join(', ') || "No group"}</span>
        </span>
        <span class="flex shrink-0 items-center gap-1.5 text-sm text-on-surface-variant tabular-nums">
            {#if finished}
                <Icon class="text-success" name="lucide:check" size={16}/>
                Read
            {:else if read}
                Page {read.page + 1} of {read.total}
            {:else}
                {details(chapter)}
            {/if}
        </span>
    </button>
{/snippet}

<ul class="divide-y divide-outline-variant border-y border-outline-variant">
    {#each grouped as {main, others} (main.id)}
        <!-- The main version can change, so remember the chapter by all of them. -->
        {const key = $derived([main, ...others].map((chapter) => chapter.id).sort()[0])}
        {const isExpanded = $derived(expanded.has(key))}
        <li>
            <div class="flex items-stretch">
                {@render row(main, false)}

                {#if others.length > 0}
                    <button aria-expanded={isExpanded}
                            class="flex w-28 shrink-0 cursor-pointer items-center justify-end gap-1.5 px-3 text-sm text-on-surface-variant hover:bg-surface-container hover:text-on-surface focus-visible:bg-surface-container focus-visible:outline-none"
                            onclick={() => isExpanded ? expanded.delete(key) : expanded.add(key)}>
                        {others.length + 1} versions
                        <Icon class={["transition-transform motion-reduce:transition-none", isExpanded && "rotate-180"].filter(Boolean).join(" ")}
                              name="lucide:chevron-down" size={16}/>
                    </button>
                {:else if anyDoubles}
                    <!-- Keeps the page counts in one column. -->
                    <div class="w-28 shrink-0"></div>
                {/if}
            </div>

            {#if isExpanded}
                <ul class="pb-2">
                    {#each others as other (other.id)}
                        <li class="flex pr-28">{@render row(other, true)}</li>
                    {/each}
                </ul>
            {/if}
        </li>
    {/each}
</ul>
