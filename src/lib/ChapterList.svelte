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
    import Pages from "./Pages.svelte";
    import {groupChapters} from "./group-chapters.ts";
    import {goto} from "$app/navigation";
    import {SvelteSet} from "svelte/reactivity";

    interface ChapterListProps {
        manga: MangaSummary
        chapters: ChapterSummary[]
        /** Empty when the reader is closed. */
        openChapterId: string
        offline: boolean
        /** True while more are on their way. */
        loading: boolean
    }

    const {manga, chapters, openChapterId, offline, loading}: ChapterListProps = $props();

    const firstNumber = $derived(
        chapters.map((chapter) => chapter.chapterNumber).find((number) => number !== null)
    );
    // 2 or more, because some manga start at 0, or at 1.1.
    const missingStart = $derived(!offline && Number(firstNumber) >= 2);

    let progress = $state<Record<string, ReadProgress>>({});
    // Undefined until loaded.
    let upNext = $state<ContinueReading | null | undefined>();
    let started = $state(false);
    let caughtUp = $state(false);

    let favoriteGroups = $state<string[]>([]);
    const expanded = new SvelteSet<string>();

    const grouped = $derived(groupChapters(chapters, progress, favoriteGroups));
    const anyDoubles = $derived(grouped.some(({others}) => others.length > 0));
    const first = $derived(grouped.find(({main}) => main.readable)?.main);

    const PER_PAGE = 50;
    let page = $state(1);
    const onPage = $derived(grouped.slice((page - 1) * PER_PAGE, page * PER_PAGE));

    let list = $state<HTMLElement>();
    let lastOpened = "";
    let positioned = false;

    // Loads again when the reader closes.
    $effect(() => {
        if (openChapterId) lastOpened = openChapterId;
        else load(manga.id, chapters, loading);
    });

    /** False if the chapter isn't in the list, or not yet. */
    function showPageWith(chapterId: string): boolean {
        const index = grouped.findIndex(({main, others}) =>
            [main, ...others].some((chapter) => chapter.id === chapterId)
        );
        if (index < 0) return false;

        page = Math.floor(index / PER_PAGE) + 1;
        return true;
    }

    function changePage(number: number) {
        page = number;
        positioned = true;
        list?.scrollIntoView();
    }

    let request = 0;

    async function load(mangaId: string, chapters: ChapterSummary[], loading: boolean) {
        const current = ++request;

        try {
            const [all, lastRead] = await Promise.all([
                listProgress(chapters.map((chapter) => chapter.id)),
                listLastRead().then((list) => list.find((one) => one.mangaId === mangaId)),
            ]);
            const next = lastRead ? await findContinueReading(lastRead, chapters) : null;
            if (current !== request) return;

            const lastChapter = chapters.find((chapter) => chapter.id === lastRead?.chapterId);

            progress = all;
            started = lastRead !== undefined;
            favoriteGroups = lastChapter?.groups ?? [];
            caughtUp = !loading && !next && lastChapter !== undefined;
            // Your group's version, or anything at all, could still be on its way.
            if (!loading || !started || (next && !next.pickGroup)) upNext = next;

            if (lastOpened) {
                if (showPageWith(lastOpened) || !loading) lastOpened = "";
                positioned = true;
            } else if (!positioned && lastRead) {
                positioned = showPageWith(next?.chapterId ?? lastRead.chapterId);
            }
        } catch (e) {
            console.error("Couldn't load what you've read:", e);
        }
    }

    function name(chapter: ChapterSummary) {
        if (chapter.title) return chapter.title;
        return chapter.chapterNumber ? `Chapter ${chapter.chapterNumber}` : "One-shot";
    }

    function details(chapter: ChapterSummary) {
        if (!chapter.readable) return chapter.externalUrl ? "On another site" : "Not available";

        const pages = `${chapter.pageCount} ${chapter.pageCount === 1 ? "page" : "pages"}`;
        return chapter.volume ? `Vol. ${chapter.volume}, ${pages}` : pages;
    }

    function buttonLabel(next: ContinueReading) {
        const chapter = next.chapterNumber ? `chapter ${next.chapterNumber}` : "reading";
        return next.page === null ? `Read ${chapter}` : `Continue ${chapter}`;
    }
</script>

<div bind:this={list} class="mb-4 flex min-h-10 scroll-mt-24 items-center justify-between gap-4">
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
    {const style = $derived(["flex min-w-0 flex-1 cursor-pointer items-center gap-5 px-3 text-left hover:bg-surface-container focus-visible:bg-surface-container focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent", isOther ? "py-2.5" : "py-3.5"])}
    {#if !chapter.readable && chapter.externalUrl}
        <a class={style} href={chapter.externalUrl} rel="noreferrer" target="_blank">
            {@render rowContent(chapter, isOther)}
        </a>
    {:else}
        <button class={style} disabled={!chapter.readable} onclick={() => goto(`?chapter=${chapter.id}`)}>
            {@render rowContent(chapter, isOther)}
        </button>
    {/if}
{/snippet}

{#snippet rowContent(chapter: ChapterSummary, isOther: boolean)}
    {const read = $derived(progress[chapter.id])}
    {const finished = $derived(read && isFinished(read))}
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
            {#if !chapter.readable && chapter.externalUrl}
                <Icon name="lucide:external-link" size={16}/>
            {/if}
        {/if}
    </span>
{/snippet}

{#if missingStart}
    <p class="mb-4 max-w-prose text-sm text-on-surface-variant">
        MangaDex doesn't have anything before chapter {firstNumber} in English. The description may link
        to an official release.
    </p>
{/if}

<div class="not-empty:mb-4">
    <Pages label={loading ? "chapters so far" : "chapters"} onchange={changePage} {page} perPage={PER_PAGE} total={grouped.length}/>
</div>

<ul class="divide-y divide-outline-variant border-y border-outline-variant">
    {#each onPage as {main, others} (main.id)}
        <!-- main can change, so the key covers every version. -->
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
                    <!-- Keeps the page counts aligned. -->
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

<div class="mt-6">
    <Pages onchange={changePage} {page} perPage={PER_PAGE} total={grouped.length}/>
</div>
