<script lang="ts">
    import {page} from "$app/state";
    import {getManga} from "../../../lib/api.ts";
    import {ChapterFeed} from "../../../lib/chapter-feed.svelte.ts";
    import {parseDescription} from "../../../lib/description.ts";
    import {Badge, Button} from "sv5ui";
    import ChapterList from "../../../lib/ChapterList.svelte";
    import ChapterSkeletons from "../../../lib/ChapterSkeletons.svelte";
    import Cover from "../../../lib/Cover.svelte";
    import ErrorNotice from "../../../lib/ErrorNotice.svelte";
    import ErrorView from "../../../lib/ErrorView.svelte";
    import MangaSkeleton from "../../../lib/MangaSkeleton.svelte";
    import Message from "../../../lib/Message.svelte";
    import ReaderView from "../../../lib/ReaderView.svelte";

    // $derived, because the page is reused between manga.
    const id = $derived(page.params.id ?? "");
    let details = $derived(getManga(id));
    const openChapterId = $derived(page.url.searchParams.get('chapter') ?? "")
    // TODO: review changes (fix 2: chapters load at the same time as the details, not after)
    const feed = new ChapterFeed();

    $effect(() => {
        feed.load(id);
    });

    function retry() {
        details = getManga(id);
        feed.load(id);
    }

    const openChapter = $derived(feed.chapters.find((chapter) => chapter.id === openChapterId));
    const startFinished = $derived(page.url.searchParams.has("finished"))
</script>

<div class="mx-auto max-w-[120rem] px-4 py-8 sm:px-6 lg:px-8 lg:py-12">
    {#await details}
        <div class="grid gap-12 xl:grid-cols-[20rem_minmax(0,1fr)] xl:gap-14 2xl:grid-cols-[26rem_minmax(0,1fr)] 2xl:gap-20">
            <MangaSkeleton/>
        </div>
    {:then manga}
        <div class="grid gap-12 xl:grid-cols-[20rem_minmax(0,1fr)] xl:gap-14 2xl:grid-cols-[26rem_minmax(0,1fr)] 2xl:gap-20">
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
                {#if feed.chapters.length > 0}
                    {#if feed.error}
                        <div class="mb-6">
                            <ErrorNotice error={feed.error} onretry={() => feed.load(id)}
                                         text={feed.offline ? "Showing the chapters you've downloaded." : "Some chapters are missing from this list."}/>
                        </div>
                    {/if}
                    <ChapterList {manga} chapters={feed.chapters} loading={feed.loading} offline={feed.offline}
                                 openChapterId={openChapter?.id ?? ""}/>
                {:else}
                    <h2 class="mb-4 flex min-h-10 items-center text-2xl font-black">Chapters</h2>
                    {#if feed.loading}
                        <ChapterSkeletons/>
                    {:else if feed.error}
                        <ErrorView compact error={feed.error} onretry={() => feed.load(id)}/>
                    {:else}
                        <Message compact icon="lucide:book-x" text="Nobody has uploaded this one in English so far."
                                 title="No English chapters yet"/>
                    {/if}
                {/if}

                <!-- The end screen needs the full list to know what's next. -->
                {#if openChapter && !(startFinished && feed.loading)}
                    <ReaderView {manga} chapter={openChapter} chapters={feed.chapters} {startFinished}/>
                {/if}
            </section>
        </div>
    {:catch error}
        <ErrorView {error} onretry={retry}>
            <Button color="secondary" href="/" label="Back to library" leadingIcon="lucide:library" size="lg"
                    variant="soft"/>
        </ErrorView>
    {/await}
</div>
