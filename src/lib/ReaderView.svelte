<script lang="ts">
    import {Reader} from "./reader.svelte.ts";
    import type {ChapterSummary, MangaSummary} from "./api.ts";
    import {onDestroy} from "svelte";
    import {Button, useScrollLock} from "sv5ui";
    import {findNextChapter, findPreviousChapter} from "./next-chapter.ts";
    import {goto} from "$app/navigation";
    import Cover from "./Cover.svelte";

    interface ReaderProps {
        manga: MangaSummary,
        chapter: ChapterSummary
        chapters: ChapterSummary[]
        /** Start on the end screen, to pick a group for the next chapter. */
        startFinished?: boolean
    }

    const {manga, chapter, chapters, startFinished = false}: ReaderProps = $props();

    const reader = new Reader();

    const progress = $derived(reader.isOpen ? ((reader.page + 1) / reader.total) * 100 : 0);

    const next = $derived(findNextChapter(chapters, chapter))
    const previous = $derived(findPreviousChapter(chapters, chapter));
    const previousVersion = $derived(previous?.sameGroup ?? previous?.others.find((c) => c.readable))

    // How much of the chapter has been downloaded, while it's loading.
    const downloadPercent = $derived(
        reader.downloaded ? (reader.downloaded.done / reader.downloaded.total) * 100 : 0
    );

    let finished = $state(false)

    $effect(() => {
        reader.open(manga, chapter)
        finished = startFinished
    })

    $effect(() => {
        const nearEnd = reader.isOpen && reader.page >= reader.total - 3;
        if (nearEnd && manga && next?.sameGroup) reader.preload(manga, next.sameGroup);
    });

    onDestroy(() => {
        reader.close()
    })

    useScrollLock(true)

    function name(chapter: ChapterSummary) {
        if (chapter.title) return chapter.title;
        return chapter.chapterNumber ? `Chapter ${chapter.chapterNumber}` : "One-shot";
    }

    function handleKey(event: KeyboardEvent) {
        if (event.target instanceof HTMLInputElement) return;

        if (event.key === "ArrowLeft") backward();
        if (event.key === "ArrowRight") forward();
        if (event.key === "Escape") history.back();
    }

    function forward() {
        // Don't run ahead of the download.
        if (!reader.isOpen || reader.loading) return;

        if (!reader.isLast) reader.next();
        else if (!finished) finished = true;
        else if (next?.sameGroup) openChapter(next.sameGroup.id);
    }

    function backward() {
        if (!reader.isOpen) return;

        if (finished) finished = false
        else if (!reader.isFirst) reader.previous()
        else if (previousVersion) openChapter(previousVersion.id)
    }

    // For the button in the top bar. If another group did the next chapter, the
    // end screen is where you pick one.
    function skipForward() {
        if (next?.sameGroup) openChapter(next.sameGroup.id);
        else if (next && reader.isOpen) finished = true;
    }

    function openChapter(id: string) {
        goto(`?chapter=${id}`, {replace: true});
    }
</script>

<svelte:window onkeydown={handleKey}/>

<div class="fixed inset-0 z-60 flex flex-col bg-surface-container-lowest">
    <!-- Equal columns on both sides keep the chapter in the middle, however long the title is. -->
    <header class="grid h-14 shrink-0 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-3 px-3">
        <div class="flex min-w-0 items-center gap-2">
            <Button aria-label="Back" color="secondary" leadingIcon="lucide:arrow-left" onclick={() => history.back()}
                    variant="ghost"/>
            <p class="truncate text-sm font-bold">{manga.title}</p>
        </div>
        <div class="flex min-w-0 items-center gap-1">
            <Button aria-label="Previous chapter" color="secondary" disabled={!previousVersion}
                    leadingIcon="lucide:skip-back"
                    onclick={() => previousVersion && openChapter(previousVersion.id)}
                    size="sm" title="Previous chapter" variant="ghost"/>
            <p class="max-w-[30vw] min-w-24 truncate text-center text-sm">{name(chapter)}</p>
            <Button aria-label="Next chapter" color="secondary" disabled={!next}
                    leadingIcon="lucide:skip-forward" onclick={skipForward}
                    size="sm" title="Next chapter" variant="ghost"/>
        </div>
        {#if reader.isOpen}
            <p class="pr-3 text-right text-sm text-on-surface-variant tabular-nums">
                {reader.page + 1} of {reader.total}
            </p>
        {/if}
    </header>
    <div class="flex min-h-0 flex-1 items-center justify-center">
        {#if reader.loading}
            <div class="relative aspect-5/7 w-64 animate-[fade-in_200ms_200ms_both] overflow-hidden rounded-sm bg-surface-container-high shadow-xl shadow-black/50">
                <Cover {manga}/>
                <div class="absolute inset-x-0 bottom-0 bg-primary px-4 pt-3 pb-4 text-on-primary">
                    <p class="truncate text-lg leading-tight font-black">{name(chapter)}</p>
                    <p class="mt-0.5 text-sm font-medium tabular-nums">
                        {#if reader.downloaded}
                            {reader.downloaded.done} of {reader.downloaded.total} pages
                        {:else}
                            Loading...
                        {/if}
                    </p>
                    <div class="absolute bottom-0 left-0 h-1.5 bg-on-primary transition-[width] duration-200"
                         style:width={`${downloadPercent}%`}></div>
                </div>
            </div>
        {:else if reader.error}
            <p class="px-6 text-center text-error">{reader.error}</p>
        {:else if finished}
            <section class="flex max-w-md flex-col items-center px-6 text-center">
                <h2 class="text-3xl font-black tracking-tight text-balance">Finished {name(chapter)}</h2>
                <p class="mt-2 text-on-surface-variant">Translated
                    by {chapter.groups.join(', ') || "an unknown group"}</p>
                {#if !next}
                    <p class="mt-8">That's the last chapter</p>
                    <Button class="mt-4" variant="soft" color="secondary" onclick={() => history.back()}>Back</Button>
                {:else if next.sameGroup}
                    <Button onclick={() => forward()} class="mt-8" size="lg"
                            trailingIcon="lucide:arrow-right">{name(next.sameGroup)}</Button>
                {:else}
                    <p class="mt-8">This group didn't do chapter {next.chapterNumber}. Read it by:</p>
                    <div class="mt-4 flex flex-wrap justify-center gap-2">
                        {#each next.others as other (other.id)}
                            <Button onclick={() => openChapter(other.id)} variant="soft" color="secondary"
                                    disabled={!other.readable}>{other.groups.join(', ') || "No group"}</Button>
                        {/each}
                    </div>
                {/if}
            </section>
        {:else if reader.isOpen}
            <img alt={`Page ${reader.page + 1}`} class="size-full object-contain" src={reader.src}/>
        {/if}
    </div>
    <div class="mt-2 h-1 shrink-0 bg-surface-container-high">
        <div class="h-full bg-primary"
             style:width={`${progress}%`}></div>
    </div>
</div>