<script lang="ts">
    import {Reader} from "./reader.svelte.ts";
    import type {ChapterSummary, MangaSummary} from "./api.ts";
    import {onDestroy} from "svelte";
    import {Button, Icon, useScrollLock} from "sv5ui";
    import {findNextChapter, findPreviousChapter} from "./next-chapter.ts";
    import {goto} from "$app/navigation";
    import Cover from "./Cover.svelte";
    import ErrorView from "./ErrorView.svelte";
    import ReaderTips from "./ReaderTips.svelte";
    import {markTipsSeen, tipsSeen} from "./reader-tips.ts";
    import {Zoom} from "./zoom.svelte.ts";

    interface ReaderProps {
        manga: MangaSummary,
        chapter: ChapterSummary
        chapters: ChapterSummary[]
        startFinished?: boolean
    }

    type ReadingDirection = 'ltr' | 'rtl'
    // CHANGED: the three parts of the screen, shared by clicking and hovering.
    type Zone = 'left' | 'middle' | 'right'

    const {manga, chapter, chapters, startFinished = false}: ReaderProps = $props();

    const reader = new Reader();
    const zoom = new Zoom();

    const progress = $derived(reader.isOpen ? ((reader.page + 1) / reader.total) * 100 : 0);

    const next = $derived(findNextChapter(chapters, chapter))
    const previous = $derived(findPreviousChapter(chapters, chapter));
    const previousVersion = $derived(previous?.sameGroup ?? previous?.others.find((c) => c.readable))

    let direction = $state<ReadingDirection>('rtl')
    let showOverlayUI = $state(false)

    /** Shown in place of a page: you read to the end, or skipped ahead and have to pick a group. */
    let endScreen = $state<'finished' | 'skipped' | null>(null)

    const pageShowing = $derived(reader.isOpen && !reader.loading && !reader.error && !endScreen)

    // CHANGED: the tips wait for the first page, and only ever show once.
    let tipsPending = $state(!tipsSeen())
    const showTips = $derived(tipsPending && pageShowing)

    // CHANGED: where the mouse is, or null if it's on a button or outside the page area.
    let hoveredZone = $state<Zone | null>(null)

    // CHANGED: false when a click wouldn't do anything, so there's no arrow then.
    const canGoForward = $derived(reader.isOpen && !reader.loading && (!endScreen || !!next?.sameGroup))
    const canGoBackward = $derived(reader.isOpen && (!!endScreen || !reader.isFirst || !!previousVersion))
    const canGoLeft = $derived(direction === 'rtl' ? canGoForward : canGoBackward)
    const canGoRight = $derived(direction === 'rtl' ? canGoBackward : canGoForward)

    const showLeftArrow = $derived(hoveredZone === 'left' && canGoLeft)
    const showRightArrow = $derived(hoveredZone === 'right' && canGoRight)

    // Where a drag last was, or null if the button isn't down.
    let dragFrom: { x: number, y: number } | null = null
    let dragging = $state(false)

    const downloadPercent = $derived(
        reader.downloaded ? (reader.downloaded.done / reader.downloaded.total) * 100 : 0
    );

    $effect(() => {
        reader.open(manga, chapter)
        endScreen = startFinished ? 'finished' : null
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
        const slider = event.target instanceof HTMLInputElement && event.target.type === "range";
        if (event.target instanceof HTMLInputElement && !slider) return;

        // Or the slider would move a page too.
        if (slider && event.key.startsWith("Arrow")) event.preventDefault();

        // CHANGED: with the tips open, these only close them.
        if (showTips) {
            if (event.key === "Escape" || event.key.startsWith("Arrow")) closeTips();
            return;
        }

        if (pageShowing && zoomKey(event)) {
            event.preventDefault();
            return;
        }

        if (event.key === "ArrowLeft") direction === 'rtl' ? forward() : backward();
        if (event.key === "ArrowRight") direction === 'rtl' ? backward() : forward();
        if (event.key === "Escape") {
            if (showOverlayUI) showOverlayUI = false
            else history.back()
        }
    }

    /** True if it was one of the zoom keys. With Ctrl, they zoom the whole app instead. */
    function zoomKey(event: KeyboardEvent): boolean {
        if (event.ctrlKey || event.metaKey || event.altKey) return false;

        if (event.key === "+" || event.key === "=") zoom.step(1);
        else if (event.key === "-" || event.key === "_") zoom.step(-1);
        else if (event.key === "0") zoom.reset();
        else if (event.key === "ArrowUp") zoom.pan(0, 120, true);
        else if (event.key === "ArrowDown") zoom.pan(0, -120, true);
        else return false;

        return true;
    }

    function handleWheel(event: WheelEvent) {
        // Or Ctrl would zoom the whole app too.
        if (event.ctrlKey) {
            event.preventDefault();
            event.stopPropagation();
        }
        if (!pageShowing || showTips) return;

        // Some mice count in lines instead of pixels.
        const unit = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 33 : 1;
        const y = event.deltaY * unit;
        // Nobody scrolls perfectly straight on a trackpad, and the page would drift sideways.
        const x = Math.abs(event.deltaX) * 2 < Math.abs(event.deltaY) ? 0 : event.deltaX * unit;
        // A mouse wheel moves in big steps, so those get smoothed out. Trackpads already are smooth.
        const big = Math.abs(x) + Math.abs(y) >= 50;

        if (event.ctrlKey) {
            const area = (event.currentTarget as HTMLElement).getBoundingClientRect();
            zoom.zoomBy(Math.exp(-y * (big ? 0.0018 : 0.01)), event.clientX - area.left, event.clientY - area.top, big);
        } else zoom.pan(-x, -y, big);
    }

    function startDrag(event: PointerEvent) {
        dragging = false;
        if (event.button !== 0 || !pageShowing || !zoom.canPan || !zoneAt(event)) return;
        dragFrom = {x: event.clientX, y: event.clientY};
    }

    function drag(event: PointerEvent) {
        if (!dragFrom) return;

        const x = event.clientX - dragFrom.x;
        const y = event.clientY - dragFrom.y;
        if (!dragging) {
            // Hands shake a little, and that should still be a click.
            if (Math.hypot(x, y) < 6) return;
            dragging = true;
            hoveredZone = null;
            (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
        }

        zoom.pan(x, y);
        dragFrom = {x: event.clientX, y: event.clientY};
    }

    function stopDrag() {
        dragFrom = null;
        // The click comes right after this, and needs to know it was a drag.
        setTimeout(() => dragging = false);
    }

    function forward() {
        // Don't run ahead of the download.
        if (!reader.isOpen || reader.loading) return;

        if (endScreen) {
            if (next?.sameGroup) openChapter(next.sameGroup.id);
        } else if (reader.isLast) endScreen = 'finished';
        else reader.next();

        showOverlayUI = false
    }

    function backward() {
        if (!reader.isOpen) return;

        if (endScreen) endScreen = null
        else if (!reader.isFirst) reader.previous()
        else if (previousVersion) openChapter(previousVersion.id)

        showOverlayUI = false
    }

    /** Counts from 0. Unlike `forward`, it leaves the overlay open. */
    function jumpTo(page: number) {
        endScreen = null;
        reader.goTo(page);
    }

    // CHANGED: remembers it right away, so they're gone for good.
    function closeTips() {
        tipsPending = false;
        markTipsSeen();
    }

    function switchDirection() {
        direction = direction === 'rtl' ? 'ltr' : 'rtl';
    }

    // If another group did the next chapter, shows the end screen to pick one.
    function skipForward() {
        if (next?.sameGroup) openChapter(next.sameGroup.id);
        else if (next && reader.isOpen) endScreen ??= reader.isLast ? 'finished' : 'skipped';
    }

    function openChapter(id: string) {
        goto(`?chapter=${id}`, {replace: true});
    }

    // CHANGED: this math was in handleReaderClick. Now hovering uses it too.
    function zoneAt(event: MouseEvent): Zone | null {
        const target = event.target as HTMLElement;

        if (target.closest('button, a, input, [data-no-page-turn]')) return null;

        const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();

        const clickX = event.clientX - rect.left;
        const ratio = clickX / rect.width;

        // Split screen into Left (35%), Center UI Toggle (30%), Right (35%)
        if (ratio < 0.35) return 'left';
        if (ratio > 0.65) return 'right';
        return 'middle';
    }

    function handleReaderClick(event: MouseEvent) {
        if (dragging) return;

        // CHANGED: asks zoneAt instead of doing the math here.
        const zone = zoneAt(event);

        if (zone === 'left') direction === 'rtl' ? forward() : backward();
        if (zone === 'right') direction === 'rtl' ? backward() : forward();
        if (zone === 'middle') showOverlayUI = !showOverlayUI;
    }
</script>

<svelte:window onkeydown={handleKey}/>

{#snippet otherVersions(versions: ChapterSummary[])}
    <div class="mt-4 flex flex-wrap justify-center gap-2">
        {#each versions as version (version.id)}
            {const groups = $derived(version.groups.join(', ') || "No group")}
            {#if !version.readable && version.externalUrl}
                <Button color="secondary" href={version.externalUrl} title="Opens in your browser"
                        trailingIcon="lucide:external-link" variant="soft">{groups}</Button>
            {:else}
                <Button onclick={() => openChapter(version.id)} variant="soft" color="secondary"
                        disabled={!version.readable}>{groups}</Button>
            {/if}
        {/each}
    </div>
{/snippet}

<div class="fixed inset-0 z-60 bg-surface-container-lowest">
    {#if showOverlayUI}
        <header class="absolute inset-x-0 top-0 z-1 grid h-14 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-3 border-b border-outline-variant bg-surface-container px-3">
            <div class="flex min-w-0 items-center gap-2">
                <Button aria-label="Back" color="secondary" leadingIcon="lucide:arrow-left"
                        onclick={() => history.back()}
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
    {/if}

    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <!-- CHANGED: keeps track of the mouse, and shows a pointer on a side that does something. -->
    <div class={["relative flex size-full items-center justify-center overflow-hidden", dragging ? "cursor-grabbing" : pageShowing && zoom.canPan ? "cursor-grab" : (showLeftArrow || showRightArrow) && "cursor-pointer"]}
         bind:clientHeight={zoom.viewHeight} bind:clientWidth={zoom.viewWidth}
         onclick={handleReaderClick} onmouseleave={() => hoveredZone = null}
         onmousemove={(event) => hoveredZone = dragging ? null : zoneAt(event)}
         onpointercancel={stopDrag} onpointerdown={startDrag} onpointermove={drag} onpointerup={stopDrag}
         onwheel={handleWheel}>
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
            <ErrorView error={reader.error} onretry={() => reader.open(manga, chapter)}>
                <Button color="secondary" label="Back" leadingIcon="lucide:arrow-left" onclick={() => history.back()}
                        size="lg" variant="soft"/>
            </ErrorView>
        {:else if endScreen === 'skipped' && next}
            <section class="flex max-w-md flex-col items-center px-6 text-center">
                <h2 class="text-3xl font-black tracking-tight text-balance">Choose a version of chapter {next.chapterNumber}</h2>
                <p class="mt-2 text-on-surface-variant">{chapter.groups.join(', ') || "This group"} didn't do this one</p>
                {@render otherVersions(next.others)}
                <Button class="mt-8" color="secondary" leadingIcon="lucide:arrow-left" onclick={backward}
                        variant="ghost">Back to page {reader.page + 1}</Button>
            </section>
        {:else if endScreen}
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
                    {@render otherVersions(next.others)}
                {/if}
            </section>
        {:else if reader.isOpen}
            <img alt={`Page ${reader.page + 1}`} draggable="false"
                 class={["pointer-events-none absolute max-w-none object-contain select-none", zoom.animate && "transition-[left,top,width,height] duration-150 ease-out motion-reduce:transition-none"]}
                 onload={(event) => zoom.showPage(event.currentTarget as HTMLImageElement, direction)}
                 src={reader.src}
                 style:height={`${zoom.height}px`} style:left={`${zoom.left}px`}
                 style:top={`${zoom.top}px`} style:width={`${zoom.width}px`}/>
        {/if}
    </div>

    <!-- CHANGED: the arrows. They're always there, so they can fade both ways, and clicks go through them. -->
    {#snippet arrow(icon: string, visible: boolean, side: string)}
        <div aria-hidden="true"
             class={["pointer-events-none absolute top-1/2 -translate-y-1/2 rounded-full bg-surface-container/80 p-3 text-on-surface transition-opacity duration-200 motion-reduce:transition-none", side, visible ? "opacity-100" : "opacity-0"]}>
            <Icon name={icon} size={28}/>
        </div>
    {/snippet}
    {@render arrow("lucide:chevron-left", showLeftArrow, "left-6")}
    {@render arrow("lucide:chevron-right", showRightArrow, "right-6")}

    <!-- svelte-ignore class_directive_deprecated -->
    <div class={`absolute inset-x-0 bottom-0 h-1 bg-surface-container-high`} dir={direction}>
        <div class="h-full bg-primary"
             style:width={`${progress}%`}></div>
    </div>

    {#if showOverlayUI}
        <footer class="absolute inset-x-0 bottom-0 flex h-16 items-center gap-4 border-t border-outline-variant bg-surface-container px-4">
            <!-- Flips the numbers along with the slider. -->
            <div class="flex min-w-0 flex-1 items-center gap-4" dir={direction}>
                <span class="w-8 text-end text-sm tabular-nums">{reader.page + 1}</span>
                <input type="range" class="min-w-0 flex-1 cursor-pointer accent-primary" aria-label="Page"
                       aria-valuetext={`Page ${reader.page + 1} of ${reader.total}`}
                       disabled={!reader.isOpen} min={0} max={Math.max(reader.total - 1, 0)} value={reader.page}
                       oninput={(event) => jumpTo(event.currentTarget.valueAsNumber)}/>
                <span class="w-8 text-sm text-on-surface-variant tabular-nums">{reader.total}</span>
            </div>
            <div class="flex shrink-0 items-center gap-1">
                <Button aria-label="Zoom out" color="secondary" disabled={!pageShowing || !zoom.canZoomOut}
                        leadingIcon="lucide:zoom-out" onclick={() => zoom.step(-1)} size="sm" title="Zoom out (-)"
                        variant="ghost"/>
                <Button class="w-14 justify-center tabular-nums" color="secondary" disabled={!pageShowing}
                        onclick={() => zoom.reset()} size="sm" title="Fit the whole page (0)"
                        variant="ghost">{Math.round(zoom.percent)}%</Button>
                <Button aria-label="Zoom in" color="secondary" disabled={!pageShowing || !zoom.canZoomIn}
                        leadingIcon="lucide:zoom-in" onclick={() => zoom.step(1)} size="sm" title="Zoom in (+)"
                        variant="ghost"/>
                <Button active={zoom.fitsWidth} activeVariant="soft" aria-pressed={zoom.fitsWidth} color="secondary"
                        disabled={!pageShowing} leadingIcon="lucide:move-horizontal"
                        onclick={() => zoom.toggleFitWidth(direction)} size="sm" variant="ghost">Fit width</Button>
            </div>
            <Button variant="soft" color="secondary" size="sm" onclick={switchDirection}
                    leadingIcon={direction === 'rtl' ? 'lucide:arrow-left' : 'lucide:arrow-right'}
                    title="Switch reading direction">{direction === 'rtl' ? 'Right to left' : 'Left to right'}</Button>
        </footer>
    {/if}

    <!-- CHANGED: last, so it sits on top of everything else. -->
    {#if showTips}
        <ReaderTips {direction} onclose={closeTips}/>
    {/if}
</div>
