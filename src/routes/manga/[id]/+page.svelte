<script lang="ts">
    import {page} from "$app/state";
    import {getManga} from "../../../lib/api.ts";
    import {ChapterFeed} from "../../../lib/chapter-feed.svelte.ts";
    import {parseDescription} from "../../../lib/description.ts";
    import {Badge} from "sv5ui";
    import ChapterList from "../../../lib/ChapterList.svelte";
    import Cover from "../../../lib/Cover.svelte";
    import ReaderView from "../../../lib/ReaderView.svelte";

    // $derived, because the page is reused between manga.
    const id = $derived(page.params.id ?? "");
    const openChapterId = $derived(page.url.searchParams.get('chapter') ?? "")
    // TODO: review changes (fix 2: chapters load at the same time as the details, not after)
    const feed = new ChapterFeed();

    $effect(() => {
        feed.load(id);
    });

    const openChapter = $derived(feed.chapters.find((chapter) => chapter.id === openChapterId));
    const startFinished = $derived(page.url.searchParams.has("finished"))
</script>

{#snippet heading()}
    <h2 class="mb-4 flex min-h-10 items-center text-2xl font-black">Chapters</h2>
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
                        <div class="mt-6 max-w-prose space-y-4 leading-relaxed wrap-anywhere whitespace-pre-line lg:mt-8 lg:text-lg">
                            {#each parseDescription(manga.description) as paragraph, i (i)}
                                <p>{#each paragraph as {text, href}, j (j)}{#if href}<a class="underline underline-offset-4 hover:text-primary" {href} rel="noreferrer" target="_blank">{text}</a>{:else}{text}{/if}{/each}</p>
                            {/each}
                        </div>
                    {/if}
                </div>
            </section>
            <section class="min-w-0">
                <!-- TODO: review changes (shows whatever has loaded so far) -->
                {#if feed.offline && feed.chapters.length > 0}
                    <p class="mb-4 text-sm text-on-surface-variant">
                        Couldn't reach MangaDex. Showing your downloaded chapters.
                    </p>
                {/if}

                {#if feed.chapters.length > 0}
                    <ChapterList {manga} chapters={feed.chapters} loading={feed.loading} offline={feed.offline}
                                 openChapterId={openChapter?.id ?? ""}/>
                    {#if feed.error}
                        <p class="mt-4 text-sm text-error">Couldn't load the rest of the chapters: {feed.error}</p>
                    {/if}
                {:else}
                    {@render heading()}
                    {#if feed.loading}
                        <div aria-label="Loading chapters" role="status">
                            {#each {length: 8}, i (i)}
                                <div class="h-18 animate-pulse border-t border-outline-variant bg-surface-container/50"></div>
                            {/each}
                        </div>
                    {:else if feed.error}
                        <p class="text-error">{feed.error}</p>
                    {:else if feed.offline}
                        <p class="text-on-surface-variant">
                            Couldn't reach MangaDex, and you haven't downloaded any chapters of this manga.
                        </p>
                    {:else}
                        <p class="text-on-surface-variant">No English chapters yet.</p>
                    {/if}
                {/if}

                <!-- The end screen needs the full list to know what's next. -->
                {#if openChapter && !(startFinished && feed.loading)}
                    <ReaderView {manga} chapter={openChapter} chapters={feed.chapters} {startFinished}/>
                {/if}
            </section>
        {:catch error}
            <p class="text-error">{error}</p>
        {/await}
    </div>
</div>